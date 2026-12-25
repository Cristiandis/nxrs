//! A minimal gui example.

use alloc::{string::ToString, vec};
use nxrs_gui::{Item, Tab, Ui};

pub fn ui() -> Ui {
    let s = |v: &str| v.to_string();
    let items = vec![
        Item::Header(s("Minimal")),
        Item::Label(s("Hello from nxrs-gui.\nPress + to exit.")),
    ];
    Ui::new(
        "nxrs-gui minimal",
        vec![Tab { title: s("Main"), items, separated: true }],
    )
}

