//! The demo window, kept apart from the entry point.

use alloc::{string::ToString, vec, vec::Vec};
use nxrs_gui::{InputKind, Item, Style, Tab, Ui};

pub fn ui() -> Ui {
    let s = |v: &str| v.to_string();
    let options: Vec<_> = ["Automatic", "English", "Italiano", "Français"].map(s).into();
    let components = vec![
        Item::Header(s("Buttons")),
        Item::Button { id: 1, text: s("Primary button"), style: Style::Primary },
        Item::Button { id: 2, text: s("Default button"), style: Style::Default },
        Item::Button { id: 3, text: s("Bordered button"), style: Style::Bordered },
        Item::Header(s("Cells")),
        Item::Detail { id: 4, title: s("Detail cell"), detail: s("Open") },
        Item::Bool { id: 5, title: s("Boolean cell"), on: true },
        Item::Selector { id: 6, title: s("Language"), options, selected: 0 },
        Item::Radio { id: 7, group: 0, title: s("First choice"), selected: true },
        Item::Radio { id: 8, group: 0, title: s("Second choice"), selected: false },
        Item::Slider { id: 9, title: s("Volume"), value: 40 },
        Item::Progress { title: s("Download"), value: 65 },
        Item::Progress { title: s("Mirror"), value: 40 },
        Item::Spinner,
        Item::Header(s("Input")),
        Item::Input { id: 10, title: s("Name"), value: s(""), placeholder: s("Enter your name"), max_len: 32, kind: InputKind::Text },
        Item::Input { id: 11, title: s("Password"), value: s(""), placeholder: s("Not set"), max_len: 64, kind: InputKind::Password },
        Item::Input { id: 12, title: s("Port"), value: s("8080"), placeholder: s("0"), max_len: 5, kind: InputKind::Number },
    ];
    let about = vec![
        Item::Header(s("About")),
        Item::Label(s("A Rust port of borealis.\nPress + to exit.")),
    ];
    Ui::new(
        "nxrs-gui demo",
        vec![
            Tab { title: s("Components"), items: components, separated: false },
            Tab { title: s("About"), items: about, separated: true },
        ],
    )
}

/// Copies the slider value into the demo's mirror progress cell.
pub fn set_mirror(ui: &mut Ui, value: u8) {
    for item in &mut ui.tabs[0].items {
        if let Item::Progress { title, value: v } = item {
            if title == "Mirror" {
                *v = value;
            }
        }
    }
}
