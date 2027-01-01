# cargo-nxrs

A Cargo subcommand to build Nintendo Switch homebrew with [nxrs](https://github.com/Cristiandis/nxrs).

## Installation

```sh
cargo install cargo-nxrs
```

## Usage

```sh
cargo nxrs build
```

Add `--std` to `build`, `check` or `run` for an app that uses the Rust standard
library. It also needs the `std` feature of `nxrs`.

See the [repository](https://github.com/Cristiandis/nxrs) for full documentation.

## License

MIT
