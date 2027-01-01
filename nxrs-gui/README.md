# nxrs-gui

A Rust port of [borealis](https://github.com/natinusala/borealis), the Horizon-style UI library, for Nintendo Switch homebrew.

Part of the [nxrs](https://github.com/Cristiandis/nxrs) project. Depends on [`nxrs`](https://crates.io/crates/nxrs) and [`nxrs-deko3d`](https://crates.io/crates/nxrs-deko3d).

## Usage

```rust
#![no_std]
#![no_main]

extern crate alloc;

use alloc::vec;
use nxrs_gui::{Dialog, Error, Event, Item, Tab, Ui};

// Items that do something have a number, so you can tell which one was used.
const GREET: u32 = 1;
const VOLUME: u32 = 2;

nxrs::entry!(main);

fn main() -> Result<(), Error> {
    let mut ui = Ui::new(
        "My app",
        vec![Tab::new(
            "Main",
            vec![
                Item::header("Hello"),
                Item::primary_button(GREET, "Press me"),
                Item::slider(VOLUME, "Volume", 50),
            ],
        )],
    );
    nxrs_gui::run_deko3d(&mut ui, |ui, event| match event {
        Event::Click(GREET) => ui.show_dialog(Dialog::message(0, "Hi there!")),
        Event::Slide(VOLUME, _value) => { /* set the volume */ }
        _ => {}
    })
}
```

The library draws the window and handles the controller and touch screen. `+`
closes the app unless you set `ui.exit_on_plus = false`.

- Change items at any time with `ui.item_mut`, `ui.set_text` and `ui.set_value`.
- Run code every frame by implementing `App` and calling `run_app`.
- Draw your own items by implementing `Widget` and using `Item::Custom`.
- Change colors with `ui.theme`, and translate built-in words with `ui.labels`.

## Renderers

| Function | Draws with | Needs |
| --- | --- | --- |
| `run` | the CPU | nothing else |
| `run_deko3d` | the GPU, through deko3d | the `deko3d` feature (on by default) |
| module `vk` | the GPU, through Vulkan | the `vulkan` feature and switch-mesa's NVK library, with `NVK_SDK` set to its stage directory |

`vk` gives you the renderer only; `examples/gui-vk-demo` shows the window and
input loop around it.

## Pictures

`Item::Picture` is a detail cell with a picture on the left, and `DrawTarget::image` draws one anywhere. Decode files yourself and pass the RGBA pixels to `Image::new`. Keep the `Image` and clone it when rebuilding items: each call to `Image::new` is cached separately by the GPU renderer.

## License

MIT
