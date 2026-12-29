# nxrs-gui

A Rust port of [borealis](https://github.com/natinusala/borealis), the Horizon-style UI library, for Nintendo Switch homebrew.

Part of the [nxrs](https://github.com/Cristiandis/nxrs) project. Depends on [`nxrs`](https://crates.io/crates/nxrs) and [`nxrs-deko3d`](https://crates.io/crates/nxrs-deko3d).

## Pictures

`Item::Picture` is a detail cell with a picture on the left, and `DrawTarget::image` draws one anywhere. Decode files yourself and pass the RGBA pixels to `Image::new`. Keep the `Image` and clone it when rebuilding items: each call to `Image::new` is cached separately by the GPU renderer.

## License

MIT
