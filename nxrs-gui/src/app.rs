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
#[non_exhaustive]
pub enum Error {
    /// A libnx call failed.
    Nx(nxrs::Error),
    #[cfg(feature = "deko3d")]
    /// A deko3d call failed.
    Deko(nxrs_deko3d::Error),
    /// The system font could not be parsed.
    Font,
    /// The app holds the font service. Drop your [`Pl`] before running the UI.
    FontServiceInUse,
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Error::Nx(e) => write!(f, "system call failed: {e}"),
            #[cfg(feature = "deko3d")]
            Error::Deko(e) => write!(f, "graphics call failed: {e}"),
            Error::Font => f.write_str("the system font could not be read"),
            Error::FontServiceInUse => f.write_str("the font service is already open"),
        }
    }
}

impl core::error::Error for Error {}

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

/// Returns the theme that matches the system settings, or [`DARK`] if they
/// cannot be read.
pub fn system_theme() -> Theme {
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
    let mut kb = if kind == InputKind::Password {
        Swkbd::new_password()
    } else {
        Swkbd::new()
    }
    .ok()?;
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
    fn draw(&mut self, ui: &mut Ui, theme: &Theme, tick: u32, text: &mut Text)
    -> Result<(), Error>;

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

/// What an app does while its UI runs. Use it with [`run_app`].
///
/// ```
/// use nxrs_gui::{App, Event, Ui};
///
/// const PROGRESS: u32 = 1;
///
/// struct Download {
///     percent: u8,
/// }
///
/// impl App for Download {
///     fn event(&mut self, _ui: &mut Ui, _event: Event) {
///         self.percent = 0;
///     }
///
///     fn frame(&mut self, ui: &mut Ui) {
///         ui.set_value(PROGRESS, self.percent);
///     }
/// }
/// ```
pub trait App {
    /// Called when the user does something.
    fn event(&mut self, ui: &mut Ui, event: Event);

    /// Called again and again while the UI runs, at least 30 times a second.
    ///
    /// Use it to check on background work. The UI stands still until it
    /// returns, so move slow work to a thread.
    fn frame(&mut self, _ui: &mut Ui) {}
}

struct Callback<F>(F);

impl<F: FnMut(&mut Ui, Event)> App for Callback<F> {
    fn event(&mut self, ui: &mut Ui, event: Event) {
        (self.0)(ui, event);
    }
}

/// What draws the UI.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Backend {
    /// The CPU. Works everywhere and needs little memory.
    Cpu,
    /// The GPU through deko3d. Smoother, and the best choice for most apps.
    #[cfg(feature = "deko3d")]
    Deko3d,
}

/// Shows `ui` until it is closed, drawing with the CPU.
///
/// The UI closes when + is pressed (unless [`Ui::exit_on_plus`] is off), when
/// you call [`Ui::quit`], or when the system closes the app. `on_event` may
/// change the UI.
///
/// Returns an error if something else draws to the screen, such as a
/// `Console`.
pub fn run(ui: &mut Ui, on_event: impl FnMut(&mut Ui, Event)) -> Result<(), Error> {
    run_app(ui, &mut Callback(on_event), Backend::Cpu)
}

/// Like [`run`], but draws with the GPU through deko3d.
#[cfg(feature = "deko3d")]
pub fn run_deko3d(ui: &mut Ui, on_event: impl FnMut(&mut Ui, Event)) -> Result<(), Error> {
    run_app(ui, &mut Callback(on_event), Backend::Deko3d)
}

/// Like [`run`], for apps that also do something every frame.
pub fn run_app(ui: &mut Ui, app: &mut impl App, backend: Backend) -> Result<(), Error> {
    let pl = Pl::open()?.ok_or(Error::FontServiceInUse)?;
    let standard = pl.shared_font(SharedFontType::Standard)?;
    // The others add Chinese, Korean and button symbols. The UI also works
    // without them.
    let fallbacks = [
        SharedFontType::NintendoExtended,
        SharedFontType::ChineseSimplified,
        SharedFontType::ExtendedChineseSimplified,
        SharedFontType::ChineseTraditional,
        SharedFontType::Korean,
    ]
    .map(|font| pl.shared_font(font).ok());
    let mut text = Text::new(standard.data()).ok_or(Error::Font)?;
    for font in fallbacks.iter().flatten() {
        text.add_font(font.data());
    }
    match backend {
        Backend::Cpu => {
            let screen = crate::layout::SCREEN;
            let mut fb = nxrs::display::Framebuffer::new(
                screen.w as u32,
                screen.h as u32,
                nxrs::display::PixelFormat::RGBA8888,
                2,
            )?;
            fb.make_linear()?;
            main_loop(ui, app, &mut text, &mut CpuPresenter { fb })
        }
        #[cfg(feature = "deko3d")]
        Backend::Deko3d => {
            let renderer = DekoRenderer::new()?;
            main_loop(ui, app, &mut text, &mut GpuPresenter { renderer })
        }
    }
}

fn main_loop(
    ui: &mut Ui,
    app: &mut impl App,
    text: &mut Text,
    presenter: &mut impl Presenter,
) -> Result<(), Error> {
    let system_theme = system_theme();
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
        app.frame(ui);
        if ui.take_quit() || (ui.exit_on_plus && pad.pressed_down(Buttons::PLUS)) {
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
                                app.event(ui, ev);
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
                    app.event(ui, event);
                }
            }
        }
        let held = pad.buttons();
        held_for = if held.intersects(DIRECTIONS) {
            held_for + 1
        } else {
            0
        };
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
                    app.event(ui, event);
                }
            }
        }
        if let Some(Item::Input {
            id,
            title,
            value,
            placeholder,
            max_len,
            kind,
        }) = ui.take_keyboard()
        {
            let id = *id;
            if let Some(text) = keyboard(title, value, placeholder, *max_len, *kind) {
                *value = text;
                app.event(ui, Event::Input(id));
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
            let theme = ui.theme.unwrap_or(system_theme);
            presenter.draw(ui, &theme, tick, text)?;
            dirty = false;
        }
        tick = tick.wrapping_add(1);
    }
    Ok(())
}
