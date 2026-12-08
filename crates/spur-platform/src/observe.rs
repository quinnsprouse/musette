use block2::RcBlock;
use dispatch2::MainThreadBound;
use objc2::{MainThreadMarker, rc::Retained, runtime::ProtocolObject};
use objc2_foundation::{
    NSNotification, NSNotificationCenter, NSNotificationName, NSObjectProtocol, NSOperationQueue,
};
use std::{ptr::NonNull, rc::Rc};

type Handler = Rc<dyn Fn(&NSNotification)>;
type Token = (
    Retained<NSNotificationCenter>,
    Retained<ProtocolObject<dyn NSObjectProtocol>>,
);

// why: each watch here listens for at most two notifications.
const MAX_OBSERVERS: usize = 2;

pub(crate) struct Observers {
    tokens: Vec<Token>,
}

impl Observers {
    pub(crate) fn new() -> Self {
        Self {
            tokens: Vec::with_capacity(MAX_OBSERVERS),
        }
    }

    pub(crate) fn add(
        &mut self,
        center: Retained<NSNotificationCenter>,
        name: &NSNotificationName,
        handler: Handler,
        mtm: MainThreadMarker,
    ) {
        if self.tokens.len() >= MAX_OBSERVERS {
            return;
        }
        let handler = MainThreadBound::new(handler, mtm);
        let block = RcBlock::new(move |note: NonNull<NSNotification>| {
            let Some(mtm) = MainThreadMarker::new() else {
                return;
            };
            // SAFETY: the center passes a live notification for the length of this call.
            let note = unsafe { note.as_ref() };
            handler.get(mtm)(note);
        });
        let queue = NSOperationQueue::mainQueue();
        // SAFETY: the name is a notification name, no sender filter is given, and the main queue runs the block only on the main thread; its captures sit in a MainThreadBound, so the block is Send as the center requires.
        let token = unsafe {
            center.addObserverForName_object_queue_usingBlock(
                Some(name),
                None,
                Some(&queue),
                &block,
            )
        };
        self.tokens.push((center, token));
    }
}

impl Drop for Observers {
    fn drop(&mut self) {
        for (center, token) in self.tokens.drain(..) {
            // SAFETY: the token is the observer this center returned for it.
            unsafe { center.removeObserver(token.as_ref()) };
        }
    }
}
