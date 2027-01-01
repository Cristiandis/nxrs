//! Safe wrappers for [libnx] 4.12.0 on Nintendo Switch homebrew.
//!
//! `nxrs` builds on the raw bindings in `nxrs-sys` and adds Rust types,
//! `Result` errors, and cleanup on `Drop`. Most libnx services have a module
//! with an exclusive guard type, such as [`console::Console`], [`applet`],
//! [`pad::Pad`], [`fs`], [`display`], [`crypto`], and [`sync`]. Services
//! without a safe module can still be called through `nxrs_sys`.
//!
//! [libnx]: https://github.com/switchbrew/libnx
//!
//! # Building
//!
//! A Switch build needs devkitPro with libnx 4.12.0, Rust stable, the
//! `aarch64-unknown-none` target, and `rust-src`. The workspace includes
//! `cargo nxrs`, which applies the target, `-Zbuild-std=core,alloc`, and
//! NRO packaging:
//!
//! ```text
//! cargo nxrs build hello
//! ```
//!
//! The output is `target/nro/hello.nro`.
//!
//! # Example
//!
//! ```rust,ignore
//! #![no_std]
//! #![no_main]
//!
//! use core::fmt::Write;
//! use nxrs::applet;
//! use nxrs::console::Console;
//! use nxrs::pad::{Buttons, Pad};
//!
//! nxrs::entry!(main);
//!
//! fn main() {
//!     let mut console = Console::new();
//!     let mut pad = Pad::new_default();
//!     let _ = writeln!(console, "Press + to exit");
//!     console.update();
//!     while applet::main_loop() {
//!         pad.update();
//!         if pad.pressed_down(Buttons::PLUS) {
//!             break;
//!         }
//!         console.update();
//!     }
//! }
//! ```
//!
//! # Safety conventions
//!
//! - A service guard, such as [`hid::HidSys`] or [`set::SetSys`], opens its
//!   service and closes it when dropped. Methods are on the guard, so they
//!   cannot run while the service is closed.
//! - Sessions, events and storages are owned values that close themselves.
//! - Functions that libnx cannot make safe, such as loading raw handles or
//!   registering callbacks, are `unsafe` and say what you must guarantee.
//! - Some functions return plain data from `nxrs_sys`, such as
//!   `sys::SetSysFirmwareVersion`, and a few return raw pointers to service
//!   sessions or shared memory. Using such a pointer needs your own `unsafe`.
//!
//! # Features
//!
//! - `alloc`: enables the `alloc` crate and a global allocator backed by the
//!   newlib heap that libnx sets up.
//! - `panic-handler`: installs a panic handler on AArch64 that shows error
//!   2345-0999 instead of hanging. The `std` feature replaces it.
//! - `std`: for programs that use the Rust standard library. Build them with
//!   `cargo nxrs build --std`. A panic shows its message on the screen, and
//!   then error 2345-0999. Needs `cargo-nxrs`, because plain Cargo would use C
//!   definitions that are wrong for the Switch.
//!
//! # Errors and panics
//!
//! libnx calls that return a result code become `Result<T, Error>`. Service
//! guards return `Ok(None)` when the service is already open. A few methods
//! panic on input that breaks a libnx rule, for example
//! [`console::Console::new`] when a console is already alive, or a buffer
//! that is not aligned as libnx requires. Each method lists its own panic
//! conditions.
//!
//! # docs.rs builds
//!
//! `nxrs-sys` uses `pregen/bindings.rs` instead of running bindgen when the
//! `DOCS_RS` variable is set.

#![no_std]
#![warn(missing_docs)]

#[cfg(feature = "alloc")]
pub extern crate alloc;

#[cfg(feature = "alloc")]
pub mod allocator;

#[cfg(feature = "std")]
extern crate std;

#[cfg(all(feature = "std", target_os = "horizon"))]
mod panic_hook;

#[cfg(all(
    feature = "panic-handler",
    not(feature = "std"),
    target_arch = "aarch64"
))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    // Show an error screen (2345-0999) instead of hanging silently.
    // 345 is the libnx module; 999 marks a Rust panic.
    // SAFETY: `diagAbortWithResult` has no preconditions and never returns.
    unsafe { nxrs_sys::diagAbortWithResult(345 | (999 << 9)) }
}

pub mod account;
pub mod album_la;
pub mod apm;
pub mod applet;
pub mod arm;
pub mod aud;
pub mod audctl;
pub mod auddev;
pub mod audin;
pub mod audio;
#[cfg(feature = "alloc")]
pub mod audio_queue;
pub mod audout;
pub mod audrec;
pub mod audren;
pub mod audrv;
pub mod avm;
pub mod bluetooth;
pub mod bpc;
pub mod bsd;
pub mod btdev;
pub mod btdrv;
pub mod btmsys;
pub mod btmu;
pub mod capmtp;
pub mod caps;
pub mod clkrst;
#[cfg(feature = "alloc")]
pub mod code_memory;
pub mod console;
pub mod crypto;
pub mod csrng;
pub mod display;
pub mod ectxr;
pub mod entry;
pub mod env;
pub mod error;
pub mod fan;
pub mod fatal;
pub mod friends;
pub mod friends_la;
pub mod fs;
pub mod fsdev;
pub mod fsldr;
pub mod fspr;
pub mod futex;
pub mod gpio;
pub mod grc;
mod guard;
pub mod hid;
pub mod hid_la;
pub mod hidbus;
pub mod hiddbg;
pub mod hosversion;
pub mod htcs;
#[cfg(feature = "alloc")]
pub mod hwopus;
pub mod i2c;
pub mod ins;
pub mod irs;
pub mod jit;
pub mod lbl;
pub mod ldn;
pub mod ldr;
pub mod libapplet;
pub mod lp2p;
pub mod lr;
pub mod mii;
pub mod mii_la;
pub mod mmu;
pub mod nacp;
pub mod ncm;
pub mod news;
pub mod nfc;
pub mod nfp;
pub mod nfp_la;
pub mod nifm;
pub mod nim;
pub mod notif;
pub mod ns;
pub mod nv;
pub mod nxlink;
pub mod pad;
pub mod pages;
pub mod pctl;
pub mod pctlauth;
pub mod pcv;
pub mod pdm;
pub mod pgl;
pub mod pl;
pub mod pm;
pub mod psc;
pub mod psel;
pub mod psm;
pub mod random;
pub mod resolver;
pub mod result;
pub mod ringcon;
pub mod ro;
pub mod romfs;
pub mod set;
pub mod sfdnsres;
pub mod shmem;
pub mod sm;
pub mod smm;
pub mod socket;
pub mod spl;
pub mod spsm;
pub mod ssl;
pub mod svc;
pub mod swkbd;
pub mod sync;
pub mod tc;
pub mod thread;
pub mod time;
pub mod tmem;
pub mod ts;
pub mod uart;
pub mod usb;
pub mod usbds;
pub mod usbhs;
pub mod vi;
pub mod virtmem;
pub mod web;
pub mod wlaninf;

pub use result::{Error, Result};

/// Converts a slice length to the `s32` count that libnx expects.
///
/// Longer slices are clamped, which only makes libnx use fewer entries.
pub(crate) fn slice_len<T>(slice: &[T]) -> i32 {
    slice.len().min(i32::MAX as usize) as i32
}
