# nxrs

Safe Rust wrappers over [libnx](https://github.com/switchbrew/libnx) for Nintendo Switch homebrew.

Part of the [nxrs](https://github.com/Cristiandis/nxrs) project.

## Highlights

- Safe, idiomatic wrappers around libnx services (fs, socket, hid, audio, ...).
- `#![warn(missing_docs)]`-clean public API with hand-written docs.
- Works with the `cargo-nxrs` subcommand to build `.nro` files.

## Usage

Add to your `Cargo.toml`:

```toml
[dependencies]
nxrs = "1.0"
```

Then build with:

```sh
cargo nxrs build
```

See the [repository](https://github.com/Cristiandis/nxrs) for examples and setup.

## License

MIT
