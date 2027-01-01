# nxrs

Rust wrappers and build tools for Nintendo Switch homebrew. The workspace
targets libnx 4.12.0 and deko3d 0.5.0 from devkitPro, and builds with the
bare-metal `aarch64-unknown-none` target.

## Crates

- `nxrs-sys`: raw libnx bindings generated with bindgen from the devkitPro
  headers. Static inline functions get C wrappers named
  `nxrs_inline_<name>`.
- `nxrs`: safe wrappers for the console, applet loop, controller input,
  files, time, crypto, threads, and many libnx services. Services without a
  safe module remain available through `nxrs-sys`.
- `deko3d-sys`: raw deko3d bindings, built the same way as `nxrs-sys`.
- `nxrs-deko3d`: safe wrappers for deko3d devices, memory, images, shaders,
  samplers, queues, swapchains, and command buffers.
- `nxrs-gui`: Horizon-style widgets for `#![no_std]` apps, drawn on the CPU
  framebuffer or with deko3d.
- `tools/cargo-nxrs`: the `cargo nxrs` subcommand.

## Requirements

- devkitPro with `devkitA64`, `libnx`, and `switch-tools`. On Arch Linux:
  `sudo pacman -S devkitA64 switch-dev`
- `DEVKITPRO` set to the devkitPro prefix (default is `/opt/devkitpro`).
- Rust stable with edition 2024 support.
- The Switch target and standard library source:

  ```sh
  rustup target add aarch64-unknown-none
  rustup component add rust-src
  ```

The build uses `-Zbuild-std=core,alloc` with `RUSTC_BOOTSTRAP=1`, because
`core` and `alloc` must be rebuilt as position independent code.
`rust-toolchain.toml` selects the target.

## Building

Install the cargo subcommand once:

```sh
cargo install --path tools/cargo-nxrs
```

Then run these from the workspace:

```sh
cargo nxrs doctor          # check devkitPro and the Rust toolchain
cargo nxrs build           # build every binary, NACP, and NRO
cargo nxrs build hello     # build one package
cargo nxrs check hello     # type check for the Switch target
cargo nxrs run hello       # build and upload with nxlink
cargo nxrs clean           # run cargo clean
cargo nxrs new my-app      # create a new workspace from the template
```

`build` writes `target/nro/<name>.nro`. It uses the release profile unless
you pass `--debug`.

NRO metadata comes from the package manifest: `description` becomes the
title (or the package name when it is empty), the first entry in `authors`
is the author (or `nxrs` when there is none), and `version` is used as is.
Use `--title`, `--author`, `--version`, and `--title-id` to override these.
`--icon`, `--romfs-dir`, and `--romfs` set the icon and RomFS data, and
anything after `--` goes to `cargo build`.

`run` builds one package and sends it with `nxlink -s`, so console output
comes back to the terminal. Pass `--no-server` to skip the log server or
`--address <IP>` to choose a console.

`new` creates a workspace in `<name>/` under the current directory. It has a
root `Cargo.toml`, `.cargo/config.toml`, `scripts/nx-linker.sh`, and an app
crate in `<name>/`. The app depends on `nxrs` from crates.io.

The underlying `cargo build` command, if you want to run it by hand:

```sh
RUSTC_BOOTSTRAP=1 cargo build --release -p hello --target aarch64-unknown-none \
    -Zbuild-std=core,alloc
```

`cargo nxrs build` then calls `nacptool` and `elf2nro` from `$DEVKITPRO/tools/bin`
to create the NACP and NRO.

## Using the standard library

Apps are `#![no_std]` by default. To use `std`, turn on the `std` feature of
`nxrs` and build with `--std`:

```toml
[dependencies]
nxrs = { version = "2.2", features = ["std"] }
```

```rust
use nxrs::console::Console;

fn main() {
    let mut console = Console::new();
    println!("{:?}", std::fs::read_to_string("sdmc:/hello.txt"));
    console.update();
    std::thread::sleep(std::time::Duration::from_secs(5));
}
```

```sh
cargo nxrs build --std
```

Files, folders, threads, locks, thread-locals, `HashMap`, clocks and
`std::net` work. `println!` needs an open `Console`, and `std::net` needs an
open `nxrs::socket::Socket`. A panic shows its message on the screen, and then
error 2345-0999.

These do not work, because Horizon or libnx has nothing for them: child
processes, `std::env::args`, `available_parallelism`, changing file
permissions or times, Unix sockets, and unwinding (`catch_unwind`).

Things to know:

- Plain `cargo build` does not work for this. Rust describes `horizon` as the
  Nintendo 3DS, and `cargo nxrs` replaces those C definitions while it builds.
- The app must use `nxrs` somewhere, because `nxrs-sys` has the C functions
  that `std` needs. `use nxrs as _;` is enough.
- The target is `aarch64-nintendo-switch`. It is built into `cargo nxrs`.
- Some crates do not know this target. `getrandom`, which `rand` uses, needs a
  [custom backend](https://docs.rs/getrandom/latest/getrandom/#custom-backend).

## Linker

`scripts/nx-linker.sh` drives the devkitA64 GCC linker with
`libnx/switch.specs`, the ARMv8 flags, and the libnx and newlib libraries.
`.cargo/config.toml` uses it as the linker for `aarch64-unknown-none`.
The script reads `DEVKITPRO` and falls back to `/opt/devkitpro`.

## Running

Copy the `.nro` to `sdmc:/switch/` on the SD card and start it from the
Homebrew Menu. To send it over the network:

```sh
$DEVKITPRO/tools/bin/nxlink -s target/nro/hello.nro
```

The GUI and deko3d examples are `gui-demo` and `deko3d-demo`.

## Examples

Look at the `examples/` directory to understand how the library works. Each
example is a small, complete Switch application that builds to an NRO:

- `examples/hello`: console output, pad input, and the applet loop.
- `examples/gui-demo`: Horizon-style widgets with the CPU framebuffer.
- `examples/gui-minimal`: a minimal GUI app.
- `examples/deko3d-demo`: deko3d rendering and command buffers.
- `examples/deko3d-clear`: a minimal deko3d clear.
- `examples/gui-vk-demo`: the same widgets drawn with Vulkan. Needs `NVK_SDK`.
- `examples/nxrs-time`: reading system clocks.
- `examples/nxrs-fs`: file system access.

Build one with `cargo nxrs build <name>`.

## Docs without devkitPro

`nxrs-sys` and `deko3d-sys` include a pregenerated `pregen/bindings.rs`.
When `DOCS_RS` is set, their build scripts copy that file and skip bindgen,
wrapper compilation, and linking. To refresh a snapshot:

```sh
cd nxrs-sys
NXRS_SAVE_PREGEN=1 cargo build --target aarch64-unknown-none

cd ../deko3d-sys
DEKO3D_SAVE_PREGEN=1 cargo build --target aarch64-unknown-none
```

To check the docs without devkitPro:

```sh
env -u DEVKITPRO DOCS_RS=1 cargo doc --no-deps -p nxrs -p nxrs-sys
```

## Tests

These run on the computer, without devkitPro or a Switch:

```sh
DOCS_RS=1 cargo test --doc -p nxrs   # examples in the docs
DOCS_RS=1 cargo test -p nxrs-deko3d  # shader checks
DOCS_RS=1 cargo test -p nxrs-gui     # layout, input and drawing
```

Most `nxrs` doc examples are marked `ignore` because they need a Switch.
