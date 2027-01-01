//! Horizon-style UI for Nintendo Switch homebrew.
//!
//! A [`Ui`] is a list of [`Tab`]s, and each tab is a list of [`Item`]s such as
//! buttons, toggles and sliders. You describe the window, and the library
//! draws it, handles the controller and touch screen, and tells you what the
//! user did with an [`Event`].
//!
//! ```rust,no_run
//! use nxrs_gui::{Dialog, Error, Event, Item, Tab, Ui};
//!
//! // Every item that does something has a number, so that you can tell which
//! // one was used.
//! const GREET: u32 = 1;
//! const VOLUME: u32 = 2;
//!
//! fn run() -> Result<(), Error> {
//!     let mut ui = Ui::new(
//!         "My app",
//!         vec![Tab::new(
//!             "Main",
//!             vec![
//!                 Item::header("Hello"),
//!                 Item::primary_button(GREET, "Press me"),
//!                 Item::slider(VOLUME, "Volume", 50),
//!             ],
//!         )],
//!     );
//!     nxrs_gui::run(&mut ui, |ui, event| match event {
//!         Event::Click(GREET) => ui.show_dialog(Dialog::message(0, "Hi there!")),
//!         Event::Slide(VOLUME, value) => { /* set the volume */ }
//!         _ => {}
//!     })
//! }
//! ```
//!
//! # More
//!
//! - Change the UI at any time: find an item with [`Ui::item_mut`], or use
//!   [`Ui::set_text`] and [`Ui::set_value`]. You can also edit [`Ui::tabs`].
//! - To do something every frame, implement [`App`] and call [`run_app`].
//! - To change colors, set [`Ui::theme`]. To translate the built-in words, set
//!   [`Ui::labels`].
//! - To draw your own items, implement [`Widget`].
//! - To leave the UI from code, call [`Ui::quit`].
//!
//! # Choosing a renderer
//!
//! [`run`] draws with the CPU and `run_deko3d` with the GPU. The screen has
//! one owner at a time, so drop a [`Console`](nxrs::console::Console) before
//! you start the UI.
#![no_std]
#![warn(missing_docs)]

extern crate alloc;

pub mod app;
pub mod canvas;
#[cfg(feature = "deko3d")]
pub mod deko;
pub mod frame;
pub mod image;
mod layout;
#[cfg(feature = "vulkan")]
pub mod mesh;
pub mod theme;
pub mod views;
#[cfg(feature = "vulkan")]
pub mod vk;

#[cfg(feature = "deko3d")]
pub use app::run_deko3d;
pub use app::{App, Backend, Error, run, run_app, system_theme};
pub use canvas::{Canvas, DrawTarget, Rect, Text};
#[cfg(feature = "deko3d")]
pub use deko::DekoRenderer;
pub use frame::{Dialog, Key, Labels, Tab, Ui};
pub use image::Image;
#[cfg(feature = "vulkan")]
pub use mesh::Mesh;
pub use theme::{DARK, LIGHT, Theme};
pub use views::{Event, InputKind, Item, Style, Widget};
#[cfg(feature = "vulkan")]
pub use vk::{VkRenderer, VkTarget};
