use crate::{OffMainThread, follow::LOG_FILE};
use block2::RcBlock;
use dispatch2::{
    _dispatch_source_type_vnode, DispatchObject, DispatchQueue, DispatchRetained, DispatchSource,
    MainThreadBound, dispatch_source_vnode_flags_t as Vnode,
};
use objc2::MainThreadMarker;
use std::{
    cell::{Cell, RefCell},
    fs::{File, OpenOptions},
    io,
    os::{
        fd::AsRawFd,
        unix::fs::{MetadataExt, OpenOptionsExt},
    },
    path::{Path, PathBuf},
    rc::{Rc, Weak},
};

#[derive(Debug)]
pub enum WatchError {
    OffMainThread,
    Folder(io::ErrorKind),
}

impl From<OffMainThread> for WatchError {
    fn from(_: OffMainThread) -> Self {
        Self::OffMainThread
    }
}

// why: a folder changes when an entry in it is made, renamed or removed, and Zwift renames the old log and makes a new one at launch.
const FOLDER_EVENTS: Vnode = Vnode(
    Vnode::DISPATCH_VNODE_WRITE.0 | Vnode::DISPATCH_VNODE_DELETE.0 | Vnode::DISPATCH_VNODE_RENAME.0,
);
// why: a truncation is reported as a change of attributes, not as a write.
const FILE_EVENTS: Vnode = Vnode(
    Vnode::DISPATCH_VNODE_WRITE.0
        | Vnode::DISPATCH_VNODE_EXTEND.0
        | Vnode::DISPATCH_VNODE_DELETE.0
        | Vnode::DISPATCH_VNODE_RENAME.0
        | Vnode::DISPATCH_VNODE_ATTRIB.0
        | Vnode::DISPATCH_VNODE_REVOKE.0,
);

type Shared = MainThreadBound<Weak<RefCell<Inner>>>;

pub struct Watch {
    _inner: Rc<RefCell<Inner>>,
}

struct Inner {
    me: Weak<RefCell<Inner>>,
    path: PathBuf,
    _folder: Option<Source>,
    file: Option<(Identity, Source)>,
    notify: Rc<dyn Fn() -> bool>,
}

type Identity = (u64, u64);

struct Source(DispatchRetained<DispatchSource>);

impl Drop for Source {
    fn drop(&mut self) {
        self.0.cancel();
    }
}

impl Watch {
    // why: `notify` returns whether more is waiting, and the watch then calls it again on a later turn of the main queue, so a long backlog never holds the main thread in one go. It is also called once soon after the watch starts, for what is already there.
    pub fn new(folder: &Path, notify: impl Fn() -> bool + 'static) -> Result<Self, WatchError> {
        let mtm = MainThreadMarker::new().ok_or(OffMainThread)?;
        let folder_file =
            open_events_only(folder).map_err(|error| WatchError::Folder(error.kind()))?;
        let notify: Rc<dyn Fn() -> bool> = Rc::new(notify);
        let inner = Rc::new_cyclic(|me: &Weak<RefCell<Inner>>| {
            RefCell::new(Inner {
                me: me.clone(),
                path: folder.join(LOG_FILE),
                _folder: Source::new(folder_file, FOLDER_EVENTS, me.clone(), mtm),
                file: None,
                notify,
            })
        });
        inner.borrow_mut().refresh(mtm);
        soon(&inner, mtm);
        Ok(Self { _inner: inner })
    }
}

impl Inner {
    // why: rebuilds the file's source whenever the name points at a different file, so the watch follows today's log and not the renamed one.
    fn refresh(&mut self, mtm: MainThreadMarker) {
        let now = std::fs::metadata(&self.path)
            .ok()
            .map(|meta| (meta.dev(), meta.ino()));
        if now.is_some() && self.file.as_ref().map(|(identity, _)| *identity) == now {
            return;
        }
        self.file = None;
        let Ok(file) = open_events_only(&self.path) else {
            return;
        };
        let Ok(meta) = file.metadata() else {
            return;
        };
        let identity = (meta.dev(), meta.ino());
        self.file =
            Source::new(file, FILE_EVENTS, self.me.clone(), mtm).map(|source| (identity, source));
    }
}

impl Source {
    fn new(
        file: File,
        events: Vnode,
        inner: Weak<RefCell<Inner>>,
        mtm: MainThreadMarker,
    ) -> Option<Self> {
        let handle = usize::try_from(file.as_raw_fd()).ok()?;
        let mask = usize::try_from(events.0).ok()?;
        // SAFETY: the type is libdispatch's vnode type, the handle is an open descriptor that the cancel handler below keeps open until cancellation ends, the mask holds only vnode flags, and the queue is the main queue.
        let source = unsafe {
            DispatchSource::new(
                (&raw const _dispatch_source_type_vnode).cast_mut(),
                handle,
                mask,
                Some(DispatchQueue::main()),
            )
        };
        let shared: Shared = MainThreadBound::new(inner, mtm);
        let event = RcBlock::new(move || changed(&shared));
        // SAFETY: libdispatch copies the block, which takes no arguments and returns nothing; its captures are Send, so a release off the main thread is sound, and it runs only on the main queue.
        unsafe { source.set_event_handler_with_block(RcBlock::as_ptr(&event)) };
        let held = Cell::new(Some(file));
        // why: libdispatch says to close a source's descriptor only once its cancel handler runs.
        let cancel = RcBlock::new(move || drop(held.take()));
        // SAFETY: as above; the block only closes the descriptor it owns.
        unsafe { source.set_cancel_handler_with_block(RcBlock::as_ptr(&cancel)) };
        source.activate();
        Some(Self(source))
    }
}

fn changed(shared: &Shared) {
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let Some(inner) = shared.get(mtm).upgrade() else {
        return;
    };
    let notify = {
        let Ok(mut inner) = inner.try_borrow_mut() else {
            return;
        };
        inner.refresh(mtm);
        inner.notify.clone()
    };
    if notify() {
        soon(&inner, mtm);
    }
}

fn soon(inner: &Rc<RefCell<Inner>>, mtm: MainThreadMarker) {
    let shared: Shared = MainThreadBound::new(Rc::downgrade(inner), mtm);
    DispatchQueue::main().exec_async(move || changed(&shared));
}

// why: O_EVTONLY asks only for change events, so the watch never keeps a volume from unmounting.
fn open_events_only(path: &Path) -> io::Result<File> {
    OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_EVTONLY)
        .open(path)
}
