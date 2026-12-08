use crate::{tokens::Palette, ui};
use rune::{El, PopupMenu, Story, Tx};

const FOLDER: &str = "folder";

pub struct State {
    folders: Vec<String>,
    folder: String,
}

fn choose(s: &mut State, tx: &mut Tx) {
    let options = s
        .folders
        .iter()
        .map(|folder| (folder.clone(), folder.clone()));
    // why: anchored to the control's key with the current item selected, the menu opens with that item over the control.
    tx.popup_menu(
        PopupMenu::picker(options, &s.folder),
        FOLDER,
        |s: &mut State, picked, _| {
            if let Some(folder) = picked.filter(|picked| s.folders.iter().any(|f| f == picked)) {
                s.folder = folder.to_owned();
            }
        },
    );
}

fn view(s: &State, p: Palette) -> El {
    let folder = ui::popup_button(FOLDER, "Save to", &s.folder, ui::press_tx(choose), p);
    let row = ui::form_row("Save to", Some("New files go here."), folder, p);
    super::stage(p).center().child(ui::form_group([row], p))
}

pub fn story(name: &'static str) -> Story<State> {
    let init = || State {
        folders: ["Documents", "Desktop", "Downloads"]
            .map(String::from)
            .to_vec(),
        folder: "Documents".into(),
    };
    Story::new(name, init, |s, cx| view(s, super::palette(cx))).trigger(
        'a',
        "Add a folder",
        |s, _| {
            s.folders
                .push(format!("Folder {}", s.folders.len().saturating_add(1)))
        },
    )
}
