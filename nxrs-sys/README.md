# nxrs-sys

Raw FFI bindings to **libnx 4.12.0** for Nintendo Switch homebrew, generated with bindgen.

This crate is the low-level foundation of the [nxrs](https://github.com/Cristiandis/nxrs) project. Most users should use the safe wrappers in [`nxrs`](https://crates.io/crates/nxrs) instead.

## Features

- `default` enables the `alloc` feature.
- `alloc` enables libnx features that require an allocator.

## Building

Requires the devkitPro toolchain (`aarch64-none-elf-gcc`) and clang for bindgen. See the [repository](https://github.com/Cristiandis/nxrs) for setup instructions.

## License

MIT
