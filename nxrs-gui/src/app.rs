//! Runs a [`Ui`] on the console.

use crate::canvas::{Canvas, Text};
#[cfg(feature = "deko3d")]
use crate::deko::DekoRenderer;
use crate::frame::{Key, Ui};
use crate::theme::{DARK, LIGHT, Theme};
use crate::views::{Event, InputKind, Item};
use alloc::{string::String, vec, vec::Vec};
use core::ffi::CStr;
use nxrs::hid::TouchScreen;
use nxrs::pad::{Buttons, Pad};
use nxrs::pl::{Pl, SharedFontType};
use nxrs::set::{ColorSet, SetSys};
use nxrs::swkbd::{Swkbd, SwkbdType};

/// Why the UI could not start or draw.
#[derive(Debug)]
pub enum Error {
    /// A libnx call failed.
    Nx(nxrs::Error),
    #[cfg(feature = "deko3d")]
    /// A deko3d call failed.
    Deko(nxrs_deko3d::Error),
    /// The system font could not be loaded or parsed.
    Font,
}

impl From<nxrs::Error> for Error {
    fn from(e: nxrs::Error) -> Self {
        Error::Nx(e)
    }
}

#[cfg(feature = "deko3d")]
impl From<nxrs_deko3d::Error> for Error {
    fn from(e: nxrs_deko3d::Error) -> Self {
        Error::Deko(e)
    }
}

fn system_theme() -> Theme {
    let Ok(Some(setsys)) = SetSys::open() else {
        return DARK;
    };
    match setsys.color_set() {
        Ok(ColorSet::Light) => LIGHT,
        _ => DARK,
    }
}

fn with_cstr(s: &str, f: impl FnOnce(&CStr)) {
    let bytes: Vec<u8> = s.bytes().chain([0]).collect();
    if let Ok(c) = CStr::from_bytes_until_nul(&bytes) {
        f(c);
    }
}

// Shows the system keyboard. `None` means the user cancelled or it failed.
fn keyboard(title: &str, value: &str, hint: &str, max_len: u32, kind: InputKind) -> Option<String> {
    let mut kb = if kind == InputKind::Password { Swkbd::new_password() } else { Swkbd::new() }.ok()?;
    with_cstr(title, |c| {
        let _ = kb.set_header(c);
    });
    with_cstr(hint, |c| {
        let _ = kb.set_guide_text(c);
    });
    with_cstr(value, |c| {
        let _ = kb.set_initial_text(c);
    });
    if kind == InputKind::Number {
        kb.set_type(SwkbdType::NumPad);
    }
    let max_len = max_len.clamp(1, 500);
    kb.set_max_length(max_len);
    // A character takes up to 4 bytes of UTF-8, plus the terminator.
    let mut out = vec![0u8; max_len as usize * 4 + 1];
    let text = kb.show(&mut out).ok()?;
    Some(String::from_utf8_lossy(text).into_owned())
}

// The D-pad and the left stick move the focus.
const DIRECTION_KEYS: [(Buttons, Key); 4] = [
    (Buttons::UP.union(Buttons::STICK_L_UP), Key::Up),
    (Buttons::DOWN.union(Buttons::STICK_L_DOWN), Key::Down),
    (Buttons::LEFT.union(Buttons::STICK_L_LEFT), Key::Left),
    (Buttons::RIGHT.union(Buttons::STICK_L_RIGHT), Key::Right),
];
const ACTION_KEYS: [(Buttons, Key); 2] = [(Buttons::A, Key::A), (Buttons::B, Key::B)];

const fn union_masks(keys: &[(Buttons, Key)]) -> Buttons {
    let mut mask = Buttons::NONE;
    let mut i = 0;
    while i < keys.len() {
        mask = mask.union(keys[i].0);
        i += 1;
    }
    mask
}

const DIRECTIONS: Buttons = union_masks(&DIRECTION_KEYS);

trait Presenter {
    fn draw(
        &mut self,
        ui: &mut Ui,
        theme: &Theme,
        tick: u32,
        text: &mut Text,
    ) -> Result<(), Error>;

    fn draw_every_frame(&self) -> bool {
        false
    }
}

struct CpuPresenter {
    fb: nxrs::display::Framebuffer,
}

impl Presenter for CpuPresenter {
    fn draw(
        &mut self,
        ui: &mut Ui,
        theme: &Theme,
        tick: u32,
        text: &mut Text,
    ) -> Result<(), Error> {
        let mut frame = self.fb.begin();
        let stride = frame.stride() as usize;
        ui.draw(&mut Canvas::new(frame.data(), stride, text), theme, tick);
        Ok(())
    }
}

#[cfg(feature = "deko3d")]
struct GpuPresenter {
    renderer: DekoRenderer,
}

#[cfg(feature = "deko3d")]
impl Presenter for GpuPresenter {
    fn draw(
        &mut self,
        ui: &mut Ui,
        theme: &Theme,
        tick: u32,
        text: &mut Text,
    ) -> Result<(), Error> {
        self.renderer.draw(ui, theme, tick, text)?;
        Ok(())
    }

    fn draw_every_frame(&self) -> bool {
        true
    }
}

/// Shows `ui` until + is pressed, drawing with the CPU framebuffer.
///
/// `on_event` may change the UI.
///
/// No `Console` may be alive, because it owns the screen.
pub fn run(ui: &mut Ui, mut on_event: impl FnMut(&mut Ui, Event)) -> Result<(), Error> {
    run_with(ui, &mut on_event, || {
        let screen = crate::layout::SCREEN;
        let mut fb = nxrs::display::Framebuffer::new(
            screen.w as u32,
            screen.h as u32,
            nxrs::display::PixelFormat::RGBA8888,
            2,
        )?;
        fb.make_linear()?;
        Ok(CpuPresenter { fb })
    })
}

#[cfg(feature = "deko3d")]
/// Shows `ui` until + is pressed, drawing with deko3d and a swapchain.
///
/// `on_event` may change the UI. Use this instead of [`run`] when the app
/// also draws with deko3d, or when it wants GPU drawing and vsync.
///
/// No `Console` may be alive, because both use the default window.
pub fn run_deko3d(ui: &mut Ui, mut on_event: impl FnMut(&mut Ui, Event)) -> Result<(), Error> {
    run_with(ui, &mut on_event, || {
        Ok(GpuPresenter {
            renderer: DekoRenderer::new()?,
        })
    })
}

fn run_with<P: Presenter>(
    ui: &mut Ui,
    on_event: &mut impl FnMut(&mut Ui, Event),
    make_presenter: impl FnOnce() -> Result<P, Error>,
) -> Result<(), Error> {
    let pl = Pl::open()?.ok_or(Error::Font)?;
    let font = pl.shared_font(SharedFontType::Standard)?;
    let mut text = Text::new(font.data()).ok_or(Error::Font)?;
    let theme = system_theme();
    let mut presenter = make_presenter()?;
    main_loop(ui, on_event, &mut text, &theme, &mut presenter)
}

fn main_loop(
    ui: &mut Ui,
    on_event: &mut impl FnMut(&mut Ui, Event),
    text: &mut Text,
    theme: &Theme,
    presenter: &mut impl Presenter,
) -> Result<(), Error> {
    let mut pad = Pad::new_default();
    let touch = TouchScreen::new();
    let mut touch_prev = false;
    let mut touch_start = (0i32, 0i32);
    let mut touch_moved = false;
    let mut touch_item: Option<usize> = None;
    let mut touch_is_slider = false;
    let (mut tick, mut held_for) = (0u32, 0u32);
    let mut dirty = true;
    // Set after the keyboard closes, until the screen is released.
    let mut ignore_touch = false;

    while nxrs::applet::main_loop() {
        pad.update();
        if pad.pressed_down(Buttons::PLUS) {
            break;
        }
        let touch_point = touch.first_touch();
        ignore_touch &= touch_point.is_some();
        let touching = if ignore_touch { None } else { touch_point };
        if let Some(point) = touching {
            let (x, y) = (point.x, point.y);
            if !touch_prev {
                touch_prev = true;
                touch_start = (x, y);
                touch_moved = false;
                touch_item = ui.item_index_at(x, y);
                touch_is_slider = touch_item.map(|i| ui.is_slider(i)).unwrap_or(false);
            } else {
                let dx = x - touch_start.0;
                let dy = y - touch_start.1;
                if !touch_moved && (dx.abs() > 10 || dy.abs() > 10) {
                    touch_moved = true;
                }
                if touch_moved {
                    if touch_is_slider {
                        if let Some(idx) = touch_item {
                            if let Some(ev) = ui.drag_slider(idx, x) {
                                on_event(ui, ev);
                            }
                        }
                    } else {
                        ui.scroll_by(-dy);
                    }
                    touch_start = (x, y);
                    dirty = true;
                }
            }
        } else if touch_prev {
            touch_prev = false;
            if !touch_moved {
                dirty = true;
                if let Some(event) = ui.touch(touch_start.0, touch_start.1) {
                    on_event(ui, event);
                }
            }
        }
        let held = pad.buttons();
        held_for = if held.intersects(DIRECTIONS) { held_for + 1 } else { 0 };
        let mut down = pad.buttons_down();
        if held_for > 24 && held_for % 6 == 0 {
            down = down.union(held & DIRECTIONS);
        }
        if !down.is_empty() {
            dirty = true;
        }
        for (mask, key) in DIRECTION_KEYS.into_iter().chain(ACTION_KEYS) {
            if down.intersects(mask) {
                if let Some(event) = ui.input(key) {
                    on_event(ui, event);
                }
            }
        }
        if let Some(Item::Input { id, title, value, placeholder, max_len, kind }) = ui.take_keyboard() {
            let id = *id;
            if let Some(text) = keyboard(title, value, placeholder, *max_len, *kind) {
                *value = text;
                on_event(ui, Event::Input(id));
            }
            // The keyboard is confirmed with +, which would also exit the app.
            // Reading the pad once stops held buttons counting as new presses.
            pad.update();
            held_for = 0;
            touch_prev = false;
            ignore_touch = true;
            dirty = true;
        }

        // Draw on input or every other frame; never sleep, so button presses
        // are polled at full rate and never missed.
        if dirty || tick % 2 == 0 || presenter.draw_every_frame() {
            presenter.draw(ui, theme, tick, text)?;
            dirty = false;
        }
        tick = tick.wrapping_add(1);
    }
    Ok(())
}
