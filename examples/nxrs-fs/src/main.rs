#![no_std]
#![no_main]

use core::fmt::Write;

use nxrs::applet;
use nxrs::console::Console;
use nxrs::fs;
use nxrs::pad::{Buttons, Pad};

#[unsafe(no_mangle)]
pub extern "C" fn main(_argc: i32, _argv: *const *const u8) -> i32 {
    let mut console = Console::new();
    let mut pad = Pad::new_default();

    let _ = writeln!(console, "nxrs fs example");
    let _ = writeln!(console, "Press + to exit.");
    console.update();

    match fs::FileSystem::open_sd_card() {
        Ok(mut fs) => {
            let _ = writeln!(console, "opened sd card");
            if let Ok(mut file) = fs.open_file(
                core::ffi::CStr::from_bytes_with_nul(b"/switch/hello.txt\0").unwrap(),
                fs::OpenMode::READ,
            ) {
                let mut buf = [0u8; 64];
                if let Ok(n) = file.read(0, &mut buf) {
                    let _ = writeln!(console, "read {n} bytes");
                }
            } else {
                let _ = writeln!(console, "hello.txt not found (expected)");
            }
        }
        Err(_) => {
            let _ = writeln!(console, "no sd card");
        }
    }
    console.update();

    while applet::main_loop() {
        pad.update();
        if pad.pressed_down(Buttons::PLUS) {
            break;
        }
        console.update();
    }

    0
}
