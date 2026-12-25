#![no_std]
#![no_main]

use core::fmt::Write;

use nxrs::applet;
use nxrs::console::Console;
use nxrs::pad::{Buttons, Pad};
use nxrs::time;

#[unsafe(no_mangle)]
pub extern "C" fn main(_argc: i32, _argv: *const *const u8) -> i32 {
    let mut console = Console::new();
    let mut pad = Pad::new_default();

    let _ = writeln!(console, "nxrs time example");
    let _ = writeln!(console, "Press + to exit.");
    console.update();

    while applet::main_loop() {
        pad.update();
        if pad.pressed_down(Buttons::PLUS) {
            break;
        }

        let now = time::current_time(time::Clock::UserSystemClock).unwrap_or(0);
        let _ = writeln!(console, "user system clock: {now}");
        console.update();
    }

    0
}
