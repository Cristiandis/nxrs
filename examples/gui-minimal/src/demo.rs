//! A minimal gui example.

use alloc::vec;
use nxrs_gui::{Item, Tab, Ui};

pub fn ui() -> Ui {
    let items = vec![
        Item::header("Minimal"),
        Item::label("Hello from nxrs-gui.\nPress + to exit."),
    ];
    Ui::new("nxrs-gui minimal", vec![Tab::new("Main", items)])
}
