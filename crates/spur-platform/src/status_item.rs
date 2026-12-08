use crate::OffMainThread;
use objc2::{AnyThread, MainThreadMarker, rc::Retained};
use objc2_app_kit::{NSImage, NSMenu, NSStatusBar, NSStatusItem, NSVariableStatusItemLength};
use objc2_foundation::{NSData, NSSize, NSString};
use std::{cell::RefCell, rc::Rc};

mod target;
use target::Target;

// why: a ride menu is a few actions, a position submenu and two status lines; more than this would not fit under the menu bar.
pub const MAX_MENU_ROWS: usize = 40;
// why: the menu bar's own icon height; AppKit tints a template image of this size to match the bar.
pub const IMAGE_POINTS: f64 = 18.0;
// why: a key hint is one character, or a short name such as "space".
pub const MAX_KEY_CHARS: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuError {
    OffMainThread,
    TooManyRows,
}

impl From<OffMainThread> for MenuError {
    fn from(_: OffMainThread) -> Self {
        Self::OffMainThread
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Modifier {
    Command,
    Option,
    Control,
    Shift,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyHint {
    // why: lower case, as AppKit reads an upper-case key equivalent as one that also needs Shift.
    pub key: String,
    pub modifiers: Vec<Modifier>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuItem {
    pub id: String,
    pub title: String,
    pub key: Option<KeyHint>,
    pub enabled: bool,
    pub checked: bool,
}

impl MenuItem {
    pub fn new(id: &str, title: &str) -> Self {
        Self {
            id: id.to_owned(),
            title: title.to_owned(),
            key: None,
            enabled: true,
            checked: false,
        }
    }

    #[must_use]
    pub fn key(mut self, key: &str, modifiers: &[Modifier]) -> Self {
        self.key = Some(KeyHint {
            key: key.chars().take(MAX_KEY_CHARS).collect(),
            modifiers: modifiers.to_vec(),
        });
        self
    }

    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    #[must_use]
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }
}

// why: a submenu holds only these, so the menu is never more than one level deep.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SubEntry {
    Item(MenuItem),
    Header(String),
    Separator,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MenuEntry {
    Item(MenuItem),
    // why: a greyed line of status, such as a workout's name or "Block 4 of 5 · ends 7:42 pm".
    Header(String),
    Separator,
    Submenu {
        title: String,
        entries: Vec<SubEntry>,
    },
}

// why: every line counts against the limit, a submenu's title and each line inside it.
pub fn count_rows(entries: &[MenuEntry]) -> usize {
    entries
        .iter()
        .map(|entry| match entry {
            MenuEntry::Item(_) | MenuEntry::Header(_) | MenuEntry::Separator => 1,
            MenuEntry::Submenu { entries, .. } => entries.len().saturating_add(1),
        })
        .fold(0, usize::saturating_add)
}

pub fn check_menu(entries: &[MenuEntry]) -> Result<usize, MenuError> {
    let rows = count_rows(entries);
    if rows > MAX_MENU_ROWS {
        return Err(MenuError::TooManyRows);
    }
    Ok(rows)
}

// why: Rune has no menu-bar item at this pin. The item stays while this value lives and is removed when it drops.
pub struct StatusItem {
    item: Retained<NSStatusItem>,
    menu: Retained<NSMenu>,
    target: Retained<Target>,
    shown: RefCell<Vec<MenuEntry>>,
}

impl StatusItem {
    // why: `image` is PNG or PDF bytes, drawn as a template so macOS tints it for the bar; without one, or when it does not decode, `title` shows instead.
    pub fn new(
        image: Option<&[u8]>,
        title: &str,
        chosen: impl Fn(&str) + 'static,
    ) -> Result<Self, OffMainThread> {
        let mtm = MainThreadMarker::new().ok_or(OffMainThread)?;
        let item = NSStatusBar::systemStatusBar().statusItemWithLength(NSVariableStatusItemLength);
        if let Some(button) = item.button(mtm) {
            match image.and_then(template_image) {
                Some(image) => button.setImage(Some(&image)),
                None => button.setTitle(&NSString::from_str(title)),
            }
            button.setToolTip(Some(&NSString::from_str(title)));
        }
        let menu = NSMenu::new(mtm);
        // why: each row's enabled flag comes from the app, not from AppKit asking the target.
        menu.setAutoenablesItems(false);
        item.setMenu(Some(&menu));
        Ok(Self {
            item,
            menu,
            target: Target::new(Rc::new(chosen), mtm),
            shown: RefCell::new(Vec::new()),
        })
    }

    // why: the status lines change during a ride, so an unchanged menu costs one comparison and a changed one is rebuilt in place.
    pub fn set_menu(&self, entries: &[MenuEntry]) -> Result<(), MenuError> {
        let mtm = MainThreadMarker::new().ok_or(OffMainThread)?;
        check_menu(entries)?;
        let Ok(mut shown) = self.shown.try_borrow_mut() else {
            return Ok(());
        };
        if shown.as_slice() == entries {
            return Ok(());
        }
        self.target.fill(&self.menu, entries, mtm);
        *shown = entries.to_vec();
        Ok(())
    }

    // why: runs a row's action through AppKit exactly as a click would, so a test can prove the wiring without opening the menu.
    pub fn perform(&self, id: &str) -> bool {
        MainThreadMarker::new().is_some() && self.target.perform(&self.menu, id)
    }
}

impl Drop for StatusItem {
    fn drop(&mut self) {
        NSStatusBar::systemStatusBar().removeStatusItem(&self.item);
    }
}

fn template_image(bytes: &[u8]) -> Option<Retained<NSImage>> {
    let image = NSImage::initWithData(NSImage::alloc(), &NSData::with_bytes(bytes))?;
    let size = image.size();
    if !(size.width > 0.0 && size.height > 0.0) {
        return None;
    }
    let width = size.width * IMAGE_POINTS / size.height;
    image.setSize(NSSize::new(width, IMAGE_POINTS));
    image.setTemplate(true);
    Some(image)
}
