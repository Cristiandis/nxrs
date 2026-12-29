//! Horizon-style UI for Nintendo Switch homebrew.
//!
//! The UI is a list of tabs in a sidebar. Each tab holds a vertical list of
//! [`Item`] cells such as buttons, toggles, sliders, selectors, and text
//! inputs. [`Ui`] handles focus, scrolling, touch input, dropdowns, and
//! dialogs, can show pictures ([`Image`]), and sends change events to the callback passed to [`run`] or
//! [`run_deko3d`].
//!
//! [`run`] draws through a CPU framebuffer. [`run_deko3d`] draws with the GPU
//! and is the better choice for apps that already use deko3d. Neither can
//! share the screen with [`nxrs::console::Console`], because both use the
//! default window.
//!
//! ```rust,ignore
//! use nxrs_gui::{Event, Item, Style, Tab, Ui};
//!
//! let mut ui = Ui::new(
//!     "My App",
//!     vec![Tab {
//!         title: "Main".into(),
//!         separated: false,
//!         items: vec![Item::Button {
//!             id: 1,
//!             text: "Press me".into(),
//!             style: Style::Primary,
//!         }],
//!     }],
//! );
//!
//! nxrs_gui::run_deko3d(&mut ui, |_ui, event| {
//!     if let Event::Click(id) = event {
//!         // Handle the click.
//!     }
//! })?;
//! ```
#![no_std]

extern crate alloc;

pub mod app;
pub mod canvas;
#[cfg(feature = "deko3d")]
pub mod deko;
pub mod frame;
pub mod image;
#[cfg(feature = "vulkan")]
pub mod mesh;
#[cfg(feature = "vulkan")]
pub mod vk;
mod layout;
pub mod theme;
pub mod views;

pub use app::{Error, run};
#[cfg(feature = "deko3d")]
pub use app::run_deko3d;
pub use canvas::{Canvas, DrawTarget, Rect, Text};
#[cfg(feature = "deko3d")]
pub use deko::DekoRenderer;
pub use frame::{Dialog, Key, Tab, Ui};
pub use image::Image;
#[cfg(feature = "vulkan")]
pub use mesh::Mesh;
#[cfg(feature = "vulkan")]
pub use vk::{VkRenderer, VkTarget};
pub use views::{Event, InputKind, Item, Style};
