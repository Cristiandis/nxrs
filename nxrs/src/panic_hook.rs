//! Shows Rust panics on the screen in programs that use `std`.

use crate::error::ApplicationErrorConfig;
use nxrs_sys as sys;
use std::ffi::CString;
use std::format;
use std::panic::PanicHookInfo;
use std::string::{String, ToString};

// `std` knows `horizon` as the 3DS. Without the definitions that `cargo nxrs`
// puts in place, file and network calls compile and then corrupt memory.
const _: () = assert!(
    option_env!("NXRS_WRAPPER_DIR").is_some(),
    "programs with `std` must be built with `cargo nxrs build --std`"
);

/// libnx calls the functions in this section just before `main`.
#[used]
#[unsafe(link_section = ".init_array")]
static INSTALL: extern "C" fn() = install;

extern "C" fn install() {
    let default = std::panic::take_hook();
    std::panic::set_hook(std::boxed::Box::new(move |info| {
        // This prints to an open console, or to nxlink.
        default(info);
        let text = describe(info);
        let _ = crate::svc::debug_output(&text);
        show(&text);
        // Error 2345-0999, the same as without `std`. Returning would end in
        // `abort`, which may jump to the homebrew menu on the wrong thread.
        // SAFETY: this has no preconditions and never returns.
        unsafe { sys::diagAbortWithResult(345 | (999 << 9)) }
    }));
}

fn describe(info: &PanicHookInfo<'_>) -> String {
    let message = info.payload_as_str().unwrap_or("unknown panic");
    let thread = std::thread::current();
    let name = thread.name().unwrap_or("<unnamed>");
    let place = info.location().map(ToString::to_string);
    let place = place.as_deref().unwrap_or("an unknown place");
    format!("{message}\n\nThread '{name}' panicked at {place}")
}

fn show(text: &str) {
    // The dialog holds 2048 bytes with the end mark, and C text stops at a
    // zero byte.
    let text = text.replace('\0', " ");
    let text = &text[..text.floor_char_boundary(2047)];
    if let Ok(text) = CString::new(text)
        && let Ok(mut dialog) = ApplicationErrorConfig::new(&text, None)
    {
        dialog.set_number(999);
        let _ = dialog.show();
    }
}
