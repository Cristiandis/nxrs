//! The program entry point. See [`entry!`](crate::entry).

use crate::console::Console;
use crate::pad::{Buttons, Pad};
use core::fmt::{Display, Write};

/// What the function passed to [`entry!`](crate::entry) may return.
pub trait Termination {
    /// Reports the outcome and returns the exit code.
    fn report(self) -> i32;
}

impl Termination for () {
    fn report(self) -> i32 {
        0
    }
}

impl<E: Display> Termination for core::result::Result<(), E> {
    /// Shows an error on the screen until + is pressed.
    fn report(self) -> i32 {
        let Err(error) = self else { return 0 };
        let mut console = Console::new();
        let mut pad = Pad::new_default();
        let _ = writeln!(console, "Error: {error}\n\nPress + to exit.");
        while crate::applet::main_loop() {
            pad.update();
            if pad.pressed_down(Buttons::PLUS) {
                break;
            }
            console.update();
        }
        1
    }
}

/// Makes a function the start of the program.
///
/// The function takes no arguments. It returns nothing, or a `Result<(), E>`
/// whose error can be displayed. An error is shown on the screen until the
/// user presses +.
///
/// ```rust,ignore
/// #![no_std]
/// #![no_main]
///
/// nxrs::entry!(main);
///
/// fn main() -> nxrs::Result<()> {
///     Ok(())
/// }
/// ```
#[macro_export]
macro_rules! entry {
    ($main:path) => {
        #[unsafe(export_name = "main")]
        extern "C" fn __nxrs_main(
            _argc: ::core::ffi::c_int,
            _argv: *const *const ::core::ffi::c_char,
        ) -> ::core::ffi::c_int {
            $crate::entry::Termination::report($main())
        }
    };
}
