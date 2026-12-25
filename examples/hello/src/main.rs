#![no_std]
#![no_main]

use core::fmt::Write;

use nxrs::applet::{self, OperationMode};
use nxrs::console::Console;
use nxrs::pad::{Buttons, Pad, StickIndex};

#[unsafe(no_mangle)]
pub extern "C" fn main(_argc: i32, _argv: *const *const u8) -> i32 {
    let mut console = Console::new();
    let mut pad = Pad::new_default();

    let mode = match applet::operation_mode() {
        OperationMode::Handheld => "handheld",
        OperationMode::Console => "console",
    };

    let _ = writeln!(console, "nxrs hello example");
    let _ = writeln!(console, "Mode: {mode}");
    let _ = writeln!(console, "Press A or B to print, + to exit.");
    console.update();

    let mut stick_active = false;

    while applet::main_loop() {
        pad.update();

        if pad.pressed_down(Buttons::PLUS) {
            break;
        }

        if pad.pressed_down(Buttons::A) {
            let _ = writeln!(console, "A pressed");
        }
        if pad.pressed_down(Buttons::B) {
            let _ = writeln!(console, "B pressed");
        }

        let left = pad.stick(StickIndex::Left);
        let active = left.x.abs() > 5000 || left.y.abs() > 5000;
        if active != stick_active {
            if active {
                let _ = writeln!(console, "Left stick: ({}, {})", left.x, left.y);
            } else {
                let _ = writeln!(console, "Left stick centered");
            }
            stick_active = active;
        }

        console.update();
    }

    let _ = writeln!(console, "Exiting.");
    console.update();
    0
}

