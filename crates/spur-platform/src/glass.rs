use objc2::rc::Retained;
use objc2::runtime::{AnyClass, NSObjectProtocol};
use objc2::{MainThreadMarker, msg_send, sel};
use objc2_app_kit::{NSApplication, NSView, NSWorkspace};
use std::cell::Cell;

// why: which of the system's own glasses a panel wears. AppKit publishes two styles and numbers the rest without publishing them, so a number is asked for only of a glass view that answers to it, and anywhere else the panel keeps the standard glass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Glass(pub isize);

impl Glass {
    pub const STANDARD: Glass = Glass(0);
}

// why: a person who asked the system for less transparency or more contrast keeps the standard glass, which the system itself makes solid for them.
pub fn solid_asked() -> bool {
    let workspace = NSWorkspace::sharedWorkspace();
    workspace.accessibilityDisplayShouldReduceTransparency()
        || workspace.accessibilityDisplayShouldIncreaseContrast()
}

// why: Rune puts its glass views in a host view inside the panel's content view, so the search stops two levels down.
const DEPTH: u8 = 2;

thread_local! {
    static PANEL: Cell<Option<isize>> = const { Cell::new(None) };
}

// why: Rune hands out the panel's window number once, in `on_created`, before any glass view exists; `keep` looks in that window from then on.
pub fn adopt(window_number: u32) {
    PANEL.with(|panel| panel.set(isize::try_from(window_number).ok()));
}

// why: Rune makes a glass view the first time the pill is drawn and another when two pills are on screen at once, and each starts as the standard glass; calling this on every poll dresses a new one before its second frame. It returns how many views wear the glass.
pub fn keep(glass: Glass) -> usize {
    let Some(number) = PANEL.with(Cell::get) else {
        return 0;
    };
    let Some(mtm) = MainThreadMarker::new() else {
        return 0;
    };
    let content = NSApplication::sharedApplication(mtm)
        .windowWithWindowNumber(number)
        .and_then(|window| window.contentView());
    let glass = if solid_asked() {
        Glass::STANDARD
    } else {
        glass
    };
    content.map_or(0, |content| wear(&content, glass))
}

// why: the same dressing for a view the caller already holds, which is how a test reaches it without a panel.
pub fn wear(root: &NSView, glass: Glass) -> usize {
    AnyClass::get(c"NSGlassEffectView").map_or(0, |class| within(root, class, glass, DEPTH))
}

fn within(view: &NSView, class: &AnyClass, glass: Glass, depth: u8) -> usize {
    if view.isKindOfClass(class) {
        return usize::from(put_on(view, glass));
    }
    let Some(deeper) = depth.checked_sub(1) else {
        return 0;
    };
    view.subviews()
        .iter()
        .map(|child: Retained<NSView>| within(&child, class, glass, deeper))
        .sum()
}

fn put_on(view: &NSView, glass: Glass) -> bool {
    if !view.respondsToSelector(sel!(_variant)) || !view.respondsToSelector(sel!(set_variant:)) {
        return false;
    }
    // SAFETY: the view answers to this selector, which the class declares as a getter of one NSInteger.
    let worn: isize = unsafe { msg_send![view, _variant] };
    if worn != glass.0 {
        // SAFETY: the view answers to this selector, which the class declares as a setter of one NSInteger.
        let _: () = unsafe { msg_send![view, set_variant: glass.0] };
    }
    true
}

// why: what a glass view wears now, for a test; None for a view that is not glass or does not say.
pub fn worn(view: &NSView) -> Option<Glass> {
    if !view.respondsToSelector(sel!(_variant)) {
        return None;
    }
    // SAFETY: the view answers to this selector, which the class declares as a getter of one NSInteger.
    let worn: isize = unsafe { msg_send![view, _variant] };
    Some(Glass(worn))
}
