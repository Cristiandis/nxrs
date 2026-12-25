#![no_std]
#![no_main]

extern crate alloc;

mod api_tour;
mod gfx;
mod shaders;

use core::fmt::Write;
use nxrs::applet;
use nxrs::console::Console;
use nxrs::pad::{Buttons, Pad};

#[unsafe(no_mangle)]
pub extern "C" fn main(_argc: i32, _argv: *const *const u8) -> i32 {
    if let Err(err) = gfx::run() {
        let mut console = Console::new();
        let mut pad = Pad::new_default();
        let _ = writeln!(console, "deko3d demo failed: {err}\nPress + to exit");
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
