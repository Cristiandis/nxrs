//! Raw bindings to [deko3d] 0.5.0 for Nintendo Switch homebrew.
//!
//! [deko3d]: https://github.com/devkitPro/deko3d
//!
//! `build.rs` runs bindgen over `$DEVKITPRO/libnx/include/deko3d.h` and keeps
//! the deko3d header comments as Rust docs. Static inline helpers get C
//! wrappers generated during the build, named `deko3d_inline_<name>`, for
//! example `deko3d_inline_dkDeviceMakerDefaults`.
//!
//! With `DOCS_RS` set, the build copies `pregen/bindings.rs` instead of running
//! bindgen and linking, so docs.rs builds do not need devkitPro.
//!
//! The crate is `#![no_std]` and links against `libdeko3d` from the devkitPro
//! Switch toolchain.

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
    clippy::all
)]

include!(concat!(env!("OUT_DIR"), "/bindings.rs"));
