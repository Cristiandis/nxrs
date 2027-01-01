//! The demo window, kept apart from the entry point.

use alloc::vec;
use nxrs_gui::{Item, Tab, Ui};

pub const VOLUME: u32 = 9;
pub const DOWNLOAD: u32 = 13;
pub const MIRROR: u32 = 14;

pub fn ui() -> Ui {
    let languages = ["Automatic", "English", "Italiano", "Français"];
    let components = vec![
        Item::header("Buttons"),
        Item::primary_button(1, "Primary button"),
        Item::button(2, "Default button"),
        Item::bordered_button(3, "Bordered button"),
        Item::header("Cells"),
        Item::detail(4, "Detail cell", "Open"),
        Item::toggle(5, "Toggle cell", true),
        Item::selector(6, "Language", languages, 0),
        Item::radio(7, 0, "First choice", true),
        Item::radio(8, 0, "Second choice", false),
        Item::slider(VOLUME, "Volume", 40),
        Item::progress(DOWNLOAD, "Download", 0),
        Item::progress(MIRROR, "Mirrors the volume", 40),
        Item::Spinner,
        Item::header("Input"),
        Item::text_input(10, "Name", "")
            .with_placeholder("Enter your name")
            .with_max_len(32),
        Item::password_input(11, "Password", "")
            .with_placeholder("Not set")
            .with_max_len(64),
        Item::number_input(12, "Port", "8080")
            .with_placeholder("0")
            .with_max_len(5),
    ];
    let about = vec![
        Item::header("About"),
        Item::label(
            "A Rust port of borealis. Long lines like this one are wrapped to the width of the \
             column.\nPress + to exit.",
        ),
    ];
    Ui::new(
        "nxrs-gui demo",
        vec![
            Tab::new("Components", components),
            Tab::new("About", about).with_separator(),
        ],
    )
}
