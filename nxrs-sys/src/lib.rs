//! Raw bindings to [libnx] 4.12.0 for Nintendo Switch homebrew.
//!
//! [libnx]: https://github.com/switchbrew/libnx
//!
//! `build.rs` runs bindgen over `$DEVKITPRO/libnx/include` and writes the
//! result to `OUT_DIR/bindings.rs`. It includes every header that libnx ships,
//! not just the ones `<switch.h>` pulls in, so socket and service headers
//! left out by `<switch.h>` are covered too. libnx header comments come
//! through as Rust docs.
//!
//! libnx defines many static inline helpers in its headers, and those cannot
//! be linked directly. The build scans the headers and generates a C wrapper
//! for each one. Wrapper names use the `nxrs_inline_` prefix, for example
//! `nxrs_inline_armGetSystemTick` or `nxrs_inline_mutexLock`. The pad helpers
//! used by `nxrs` have hand-written wrappers in `wrappers.c`.
//!
//! When `DOCS_RS` is set, the build copies `pregen/bindings.rs` instead and
//! skips bindgen, the C wrappers, and link flags. This keeps docs.rs builds
//! working without devkitPro.
//!
//! The crate is `#![no_std]` and links against `libnx`, `libsysbase`, `libc`,
//! and `libm` from the devkitPro Switch toolchain.

#![no_std]
#![allow(
    rustdoc::bare_urls,
    rustdoc::broken_intra_doc_links,
    rustdoc::invalid_html_tags,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    dead_code,
    improper_ctypes,
    unused_imports,
    unsafe_op_in_unsafe_fn,
    unnecessary_transmutes
)]

include!(concat!(env!("OUT_DIR"), "/bindings.rs"));
