#![no_std]
#![no_main]

extern crate alloc;

mod demo;

use core::fmt::Write;
use nxrs::applet;
use nxrs::console::Console;
use nxrs::pad::{Buttons, Pad};

#[unsafe(no_mangle)]
pub extern "C" fn main(_argc: i32, _argv: *const *const u8) -> i32 {
    let mut ui = demo::ui();
    let result = nxrs_gui::run_deko3d(&mut ui, |_ui, _event| {});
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
