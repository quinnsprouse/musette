use super::{MAX_MENU_ROWS, MenuEntry, MenuItem, Modifier, SubEntry};
use objc2::{
    DefinedClass, MainThreadMarker, MainThreadOnly, Message, define_class, msg_send,
    rc::Retained,
    runtime::{NSObject, NSObjectProtocol},
    sel,
};
use objc2_app_kit::{
    NSControlStateValueOff, NSControlStateValueOn, NSEventModifierFlags, NSMenu, NSMenuItem,
};
use objc2_foundation::NSString;
use std::{cell::RefCell, rc::Rc};

pub(super) struct Ivars {
    chosen: Rc<dyn Fn(&str)>,
    // why: a row's tag is its place in this list plus one, because headers and separators carry AppKit's default tag of zero.
    ids: RefCell<Vec<String>>,
}

define_class!(
    // SAFETY: NSObject has no subclassing requirements, and the class does not implement Drop.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "SpurStatusMenuTarget"]
    #[ivars = Ivars]
    pub(super) struct Target;

    // SAFETY: NSObjectProtocol asks nothing of a subclass of NSObject.
    unsafe impl NSObjectProtocol for Target {}

    impl Target {
        // SAFETY: an action method takes the sender and returns nothing, as NSMenuItem sends it.
        #[unsafe(method(choose:))]
        fn choose(&self, sender: Option<&NSMenuItem>) {
            let _alive = self.retain();
            let Some(index) = sender
                .and_then(|row| usize::try_from(row.tag()).ok())
                .and_then(|tag| tag.checked_sub(1))
            else {
                return;
            };
            let id = self
                .ivars()
                .ids
                .try_borrow()
                .ok()
                .and_then(|ids| ids.get(index).cloned());
            // why: the callback may replace the menu, so it runs with no borrow of the ids held.
            if let Some(id) = id {
                let chosen = self.ivars().chosen.clone();
                chosen(&id);
            }
        }
    }
);

impl Target {
    pub(super) fn new(chosen: Rc<dyn Fn(&str)>, mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(Ivars {
            chosen,
            ids: RefCell::new(Vec::with_capacity(MAX_MENU_ROWS)),
        });
        // SAFETY: NSObject's init takes no arguments and returns the initialised object.
        unsafe { msg_send![super(this), init] }
    }

    pub(super) fn fill(&self, menu: &NSMenu, entries: &[MenuEntry], mtm: MainThreadMarker) {
        menu.removeAllItems();
        let mut ids = Vec::with_capacity(MAX_MENU_ROWS);
        for entry in entries {
            let row = match entry {
                MenuEntry::Item(item) => self.row(item, &mut ids, mtm),
                MenuEntry::Header(text) => header(text, mtm),
                MenuEntry::Separator => NSMenuItem::separatorItem(mtm),
                MenuEntry::Submenu { title, entries } => {
                    let submenu = NSMenu::initWithTitle(mtm.alloc(), &NSString::from_str(title));
                    submenu.setAutoenablesItems(false);
                    for entry in entries {
                        let row = match entry {
                            SubEntry::Item(item) => self.row(item, &mut ids, mtm),
                            SubEntry::Header(text) => header(text, mtm),
                            SubEntry::Separator => NSMenuItem::separatorItem(mtm),
                        };
                        submenu.addItem(&row);
                    }
                    let parent = NSMenuItem::new(mtm);
                    parent.setTitle(&NSString::from_str(title));
                    parent.setSubmenu(Some(&submenu));
                    parent
                }
            };
            menu.addItem(&row);
        }
        if let Ok(mut known) = self.ivars().ids.try_borrow_mut() {
            *known = ids;
        }
    }

    fn row(
        &self,
        item: &MenuItem,
        ids: &mut Vec<String>,
        mtm: MainThreadMarker,
    ) -> Retained<NSMenuItem> {
        ids.push(item.id.clone());
        let tag = isize::try_from(ids.len()).unwrap_or(isize::MAX);
        let key = item.key.as_ref().map_or("", |hint| hint.key.as_str());
        // SAFETY: the action is a selector this class implements, and the key is plain text.
        let row = unsafe {
            NSMenuItem::initWithTitle_action_keyEquivalent(
                mtm.alloc(),
                &NSString::from_str(&item.title),
                Some(sel!(choose:)),
                &NSString::from_str(key),
            )
        };
        if let Some(hint) = &item.key {
            row.setKeyEquivalentModifierMask(mask(&hint.modifiers));
        }
        // SAFETY: the menu holds its target weakly, and `StatusItem` keeps this target alive for as long as the menu.
        unsafe { row.setTarget(Some(self)) };
        row.setTag(tag);
        row.setEnabled(item.enabled);
        row.setState(if item.checked {
            NSControlStateValueOn
        } else {
            NSControlStateValueOff
        });
        row
    }

    pub(super) fn perform(&self, menu: &NSMenu, id: &str) -> bool {
        let Some(tag) = self
            .ivars()
            .ids
            .try_borrow()
            .ok()
            .and_then(|ids| ids.iter().position(|known| known == id))
            .and_then(|index| index.checked_add(1))
            .and_then(|tag| isize::try_from(tag).ok())
        else {
            return false;
        };
        let rows = menu.itemArray();
        let menus =
            std::iter::once(menu.retain()).chain(rows.iter().filter_map(|row| row.submenu()));
        for menu in menus {
            let index = menu.indexOfItemWithTag(tag);
            if index >= 0 {
                menu.performActionForItemAtIndex(index);
                return true;
            }
        }
        false
    }
}

fn header(text: &str, mtm: MainThreadMarker) -> Retained<NSMenuItem> {
    let row = NSMenuItem::new(mtm);
    row.setTitle(&NSString::from_str(text));
    row.setEnabled(false);
    row
}

fn mask(modifiers: &[Modifier]) -> NSEventModifierFlags {
    modifiers
        .iter()
        .fold(NSEventModifierFlags::empty(), |mask, modifier| {
            mask | match modifier {
                Modifier::Command => NSEventModifierFlags::Command,
                Modifier::Option => NSEventModifierFlags::Option,
                Modifier::Control => NSEventModifierFlags::Control,
                Modifier::Shift => NSEventModifierFlags::Shift,
            }
        })
}
