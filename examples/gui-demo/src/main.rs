#![no_std]
#![no_main]

extern crate alloc;

mod demo;

use alloc::format;
use nxrs_gui::{App, Backend, Dialog, Error, Event, Ui};

nxrs::entry!(main);

fn main() -> Result<(), Error> {
    nxrs_gui::run_app(&mut demo::ui(), &mut Demo { frames: 0 }, Backend::Deko3d)
}

struct Demo {
    frames: u32,
}

impl App for Demo {
    fn event(&mut self, ui: &mut Ui, event: Event) {
        let message = match event {
            Event::Click(id) => format!("Clicked item {id}."),
            Event::Toggle(id, true) => format!("Item {id} is now on."),
            Event::Toggle(id, false) => format!("Item {id} is now off."),
            Event::Select(id, option) => format!("Item {id} selected option {option}."),
            Event::Slide(demo::VOLUME, value) => {
                ui.set_value(demo::MIRROR, value);
                return;
            }
            // Input cells already show the new text.
            _ => return,
        };
        ui.show_dialog(Dialog::message(0, message));
    }

    fn frame(&mut self, ui: &mut Ui) {
        self.frames += 1;
        ui.set_value(demo::DOWNLOAD, (self.frames / 6 % 101) as u8);
    }
}
