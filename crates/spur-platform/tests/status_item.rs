use spur_platform::status_item::{
    KeyHint, MAX_KEY_CHARS, MAX_MENU_ROWS, MenuEntry, MenuError, MenuItem, Modifier, SubEntry,
    check_menu, count_rows,
};

fn ride_menu() -> Vec<MenuEntry> {
    vec![
        MenuEntry::Header("Sweet spot 3×12".into()),
        MenuEntry::Header("Block 4 of 5 · ends 7:42 pm".into()),
        MenuEntry::Separator,
        MenuEntry::Item(
            MenuItem::new("pause", "Pause").key("p", &[Modifier::Command, Modifier::Option]),
        ),
        MenuEntry::Item(MenuItem::new("next", "Next block").enabled(false)),
        MenuEntry::Submenu {
            title: "Position".into(),
            entries: vec![
                SubEntry::Item(MenuItem::new("top", "Top").checked(true)),
                SubEntry::Item(MenuItem::new("bottom", "Bottom")),
            ],
        },
        MenuEntry::Separator,
        MenuEntry::Item(MenuItem::new("quit", "Quit Musette").key("q", &[Modifier::Command])),
    ]
}

#[test]
fn a_menu_counts_every_line_including_its_submenu() {
    let menu = ride_menu();
    assert_eq!(count_rows(&menu), 10);
    assert_eq!(check_menu(&menu), Ok(10));
}

#[test]
fn a_menu_over_the_limit_is_refused() {
    let at_limit: Vec<MenuEntry> = (0..MAX_MENU_ROWS).map(|_| MenuEntry::Separator).collect();
    assert_eq!(check_menu(&at_limit), Ok(MAX_MENU_ROWS));
    let over = vec![MenuEntry::Submenu {
        title: "Position".into(),
        entries: (0..MAX_MENU_ROWS).map(|_| SubEntry::Separator).collect(),
    }];
    assert_eq!(check_menu(&over), Err(MenuError::TooManyRows));
}

#[test]
fn the_builder_sets_each_field() {
    let item = MenuItem::new("pause", "Pause")
        .key("p", &[Modifier::Command])
        .enabled(false)
        .checked(true);
    assert_eq!(item.id, "pause");
    assert_eq!(item.title, "Pause");
    assert!(!item.enabled);
    assert!(item.checked);
    assert_eq!(
        item.key,
        Some(KeyHint {
            key: "p".into(),
            modifiers: vec![Modifier::Command],
        })
    );
    let plain = MenuItem::new("x", "X");
    assert!(plain.enabled && !plain.checked && plain.key.is_none());
}

#[test]
fn a_key_hint_is_bounded() {
    let item = MenuItem::new("x", "X").key(&"k".repeat(MAX_KEY_CHARS.saturating_mul(2)), &[]);
    let length = item.key.map(|hint| hint.key.chars().count());
    assert_eq!(length, Some(MAX_KEY_CHARS));
}
