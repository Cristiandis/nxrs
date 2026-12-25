#![no_std]
#![no_main]

extern crate alloc;

mod demo;

use alloc::format;
use core::fmt::Write;
use nxrs::applet;
use nxrs::console::Console;
use nxrs::pad::{Buttons, Pad};
use nxrs_gui::{Dialog, Event, Ui};

fn show_message(ui: &mut Ui, message: alloc::string::String) {
    ui.show_dialog(Dialog {
        id: 0,
        message,
        buttons: alloc::vec!["OK".into()],
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn main(_argc: i32, _argv: *const *const u8) -> i32 {
    let mut ui = demo::ui();
    let result = nxrs_gui::run_deko3d(&mut ui, |ui, event| match event {
        Event::Click(id) => {
            let message = format!("Clicked item {id}.");
            show_message(ui, message);
        }
        Event::Toggle(id, on) => {
            let state = if on { "on" } else { "off" };
            let message = format!("Item {id} is now {state}.");
            show_message(ui, message);
        }
        Event::Select(id, idx) if id != 0 => {
            let message = format!("Item {id} selected option {idx}.");
            show_message(ui, message);
        }
        Event::Select(_, _) => {}
        // The cell already shows the new value.
        Event::Input(_) => {}
        Event::Slide(_, value) => demo::set_mirror(ui, value),
    });
    if let Err(err) = result {
        let mut console = Console::new();
        let mut pad = Pad::new_default();
        let _ = writeln!(console, "GUI failed: {err:?}\nPress + to exit");
        while applet::main_loop() {
            pad.update();
            if pad.pressed_down(Buttons::PLUS) {
                break;
            }
            console.update();
        }
        return 1;
    }
    0
}
