# nxrs

Safe Rust wrappers over [libnx](https://github.com/switchbrew/libnx) for Nintendo Switch homebrew.

Part of the [nxrs](https://github.com/Cristiandis/nxrs) project.

## Highlights

- Safe, idiomatic wrappers around libnx services (fs, socket, hid, audio, ...).
- Services, sessions and events close themselves when they are dropped.
- Every public item is documented. Many descriptions of rarely used system
  services come from the libnx headers.
- Works with the `cargo-nxrs` subcommand to build `.nro` files.

## Usage

Add to your `Cargo.toml`:

```toml
[dependencies]
nxrs = "2.0"
```

Then build with:

```sh
cargo nxrs build
```

A program looks like this:

```rust
#![no_std]
#![no_main]

use core::fmt::Write;
use nxrs::applet;
use nxrs::console::Console;
use nxrs::pad::{Buttons, Pad};

nxrs::entry!(main);

fn main() {
    let mut console = Console::new();
    let mut pad = Pad::new_default();
    let _ = writeln!(console, "Press + to exit");
    while applet::main_loop() {
        pad.update();
        if pad.pressed_down(Buttons::PLUS) {
            break;
        }
        console.update();
    }
}
```

See the [repository](https://github.com/Cristiandis/nxrs) for examples and setup.

## License

MIT
