//! Framebuffer text console.
//!
//! This module wraps the libnx console API from `switch/runtime/devices/console.h`.
//! libnx provides one default console that draws text to the Switch screen.
//! [`Console`] initializes that console when you create it, writes UTF-8 text
//! into its buffer, and renders the buffer when you call [`Console::update`].
//! When the value is dropped, the console is closed.
//!
//! # Examples
//!
//! ```rust,ignore
//! use core::fmt::Write;
//! use nxrs::console::Console;
//! use nxrs::applet;
//!
//! let mut console = Console::new();
//! let _ = writeln!(console, "Hello from nxrs!");
//! console.update();
//!
//! while applet::main_loop() {
//!     console.update();
//! }
//! ```
//!
//! # Behavior and limits
//!
//! - Only one [`Console`] can be active at a time in a process. The console
//!   state is global in libnx.
//! - Writes go through newlib `stdout`. Call [`Console::update`] regularly so
//!   the screen shows new output.
//! - The console is not a full terminal. Control sequences follow the libnx
//!   console implementation, for example `\x1b[2J` to clear the screen.
//! - This API returns no libnx result codes, so its methods do not return
//!   `Result`. [`core::fmt::Write`] methods always return
//!   `Ok(())`.

use crate::display::DefaultWindow;
use core::fmt;
use core::ptr;
use nxrs_sys as sys;

/// Tracks whether a [`Console`] value exists, because libnx has one default
/// console.
/// Handle to the libnx framebuffer text console.
///
/// Creating a `Console` calls `consoleInit(NULL)`, which selects the default
/// libnx console, loads the default font, and sets up the display. Dropping
/// the value calls `consoleExit(NULL)`.
///
/// Write text with [`write_str`](Console::write_str) or the
/// [`core::fmt::Write`] implementation (for example with `writeln!`), then
/// call [`update`](Console::update) to render a frame on the screen.
///
/// # Panics
///
/// [`Console::new`] panics if another `Console`, a framebuffer or a GUI
/// already owns the screen.
/// libnx cannot keep two default consoles initialized at the same time.
///
/// # Examples
///
/// ```rust,ignore
/// use core::fmt::Write;
/// use nxrs::console::Console;
///
/// let mut console = Console::new();
/// let _ = writeln!(console, "Press + to exit");
/// console.update();
/// drop(console);
/// ```
pub struct Console {
    // Dropped after `Drop` has closed the console.
    _window: DefaultWindow,
}

impl Console {
    /// Initializes the default libnx console.
    ///
    /// Calls `consoleInit(NULL)`. It clears the screen, loads the default
    /// font, and makes the console the current libnx console. The returned
    /// value must stay alive while you use the console.
    ///
    /// # Panics
    ///
    /// Panics if another [`Console`] is alive in the process. Create one
    /// `Console` at the start of `main` and let it drop before you create
    /// another one.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// use nxrs::console::Console;
    ///
    /// let mut console = Console::new();
    /// console.write_str("Hello\n");
    /// console.update();
    /// ```
    pub fn new() -> Self {
        let window = DefaultWindow::claim()
            .expect("something else is drawing to the screen, such as another Console");

        // SAFETY: `window` guarantees this is the only active Console.
        // A null pointer tells libnx to initialize its default console.
        unsafe {
            sys::consoleInit(ptr::null_mut());
        }

        Console { _window: window }
    }

    /// Appends UTF-8 text to the console output buffer.
    ///
    /// The text is written through newlib `stdout` in the same way as
    /// `printf` or `fwrite`. The screen changes only after you call
    /// [`update`](Console::update). Text is buffered and wraps at the console
    /// window width. Newline characters move the cursor to the next line.
    ///
    /// Non-ASCII bytes are passed to libnx unchanged. libnx converts UTF-8 to
    /// code points with `utf8_to_utf32` while rendering the console buffer.
    ///
    /// This method cannot fail from the Rust side. If the underlying write
    /// fails, the bytes are dropped.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// use nxrs::console::Console;
    ///
    /// let mut console = Console::new();
    /// console.write_str("Hello, Switch!\n");
    /// console.update();
    /// ```
    pub fn write_str(&mut self, text: &str) {
        // SAFETY: `text` is a valid UTF-8 slice and its pointer is valid for
        // `text.len()` bytes. The wrapper forwards the bytes to newlib
        // `stdout`, which is attached to the initialized libnx console.
        unsafe {
            sys::nxrs_console_write(text.as_ptr().cast(), text.len());
        }
    }

    /// Submits a new frame to the display and flushes buffered output.
    ///
    /// Call this after writes and at least once per main loop iteration.
    /// Without calls to `update`, the screen does not change. Calls
    /// `consoleUpdate(NULL)`, which also flushes newlib `stdout`.
    ///
    /// This method returns no error. libnx reports display errors through
    /// fatal errors, not through return codes.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// use nxrs::console::Console;
    ///
    /// let mut console = Console::new();
    /// console.write_str("Visible after update\n");
    /// console.update();
    /// ```
    pub fn update(&mut self) {
        // SAFETY: `self` keeps the default console initialized, and a null
        // pointer selects that current console.
        unsafe {
            sys::consoleUpdate(ptr::null_mut());
        }
    }

    /// Clears the screen.
    ///
    /// This wraps `consoleClear`, which writes the ANSI clear sequence
    /// `\x1b[2J` to the current console. Call [`update`](Console::update)
    /// afterwards to show the cleared screen.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// use nxrs::console::Console;
    ///
    /// let mut console = Console::new();
    /// console.write_str("Temporary text\n");
    /// console.update();
    /// console.clear();
    /// console.update();
    /// ```
    pub fn clear(&mut self) {
        // SAFETY: `self` keeps the default console initialized. `consoleClear`
        // operates on the current libnx console.
        unsafe {
            sys::consoleClear();
        }
    }

    /// Makes the default libnx console the current console again.
    ///
    /// Calls `consoleGetDefault` and then `consoleSelect`.
    pub fn select(&mut self) {
        // SAFETY: `self` owns the default console, so the pointer from
        // `consoleGetDefault` is valid for the call.
        unsafe {
            let default = sys::consoleGetDefault();
            if !default.is_null() {
                sys::consoleSelect(default);
            }
        }
    }

    /// Sets the text window to `x`, `y` with `width` by `height` characters.
    ///
    /// Calls `consoleSetWindow` on the current console.
    ///
    /// # Panics
    ///
    /// Panics if any argument is negative.
    pub fn set_window(&mut self, x: i32, y: i32, width: i32, height: i32) {
        assert!(
            x >= 0 && y >= 0 && width >= 0 && height >= 0,
            "console window values must not be negative"
        );
        // SAFETY: the values are non-negative and `self` keeps the default
        // console initialized. A null pointer selects the current console.
        unsafe {
            sys::consoleSetWindow(
                ptr::null_mut(),
                x as core::ffi::c_int,
                y as core::ffi::c_int,
                width as core::ffi::c_int,
                height as core::ffi::c_int,
            );
        }
    }
}

impl fmt::Write for Console {
    /// Writes text to the console buffer through [`Console::write_str`].
    ///
    /// This always returns `Ok(())`, because writes are buffered and errors
    /// are not reported by the libnx console API.
    fn write_str(&mut self, s: &str) -> fmt::Result {
        Console::write_str(self, s);
        Ok(())
    }
}

impl Drop for Console {
    /// Closes the console and releases the process-wide console slot.
    fn drop(&mut self) {
        // SAFETY: `self` owns the active default console and no other Console
        // can exist at the same time.
        unsafe {
            sys::consoleExit(ptr::null_mut());
        }
    }
}

/// The target for debug output written to `stderr`.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum DebugDevice {
    /// Discards output.
    #[default]
    Null,
    /// Sends output through `svcOutputDebugString`.
    Svc,
    /// Sends output to the Switch console window.
    Console,
}

impl DebugDevice {
    fn raw(self) -> sys::debugDevice {
        match self {
            DebugDevice::Null => sys::debugDevice_debugDevice_NULL,
            DebugDevice::Svc => sys::debugDevice_debugDevice_SVC,
            DebugDevice::Console => sys::debugDevice_debugDevice_CONSOLE,
        }
    }
}

/// Sets the device that receives `stderr` debug output.
///
/// Calls `consoleDebugInit`. It does not initialize the framebuffer
/// console; use [`Console::new`] for that.
pub fn debug_init(device: DebugDevice) {
    // SAFETY: `device` is mapped to a valid `debugDevice` value.
    unsafe { sys::consoleDebugInit(device.raw()) }
}
