//! The items that can be placed in a tab, matching borealis cells and widgets.

use crate::canvas::{DrawTarget, Rect};
use crate::frame::{Key, Labels};
use crate::image::Image;
use crate::layout;
use crate::theme::Theme;
use alloc::borrow::Cow;
use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

const PICTURE_SIDE: i32 = 80;

// The largest rectangle with the image's shape, centered in `area`.
fn fit(image: &Image, area: Rect) -> Rect {
    let (iw, ih) = (image.width() as i32, image.height() as i32);
    let (w, h) = if iw * area.h > ih * area.w {
        (area.w, (area.w * ih / iw).max(1))
    } else {
        ((area.h * iw / ih).max(1), area.h)
    };
    Rect::new(area.x + (area.w - w) / 2, area.y + (area.h - h) / 2, w, h)
}

/// Shortens `s` with "…" when it is wider than `room` pixels.
pub(crate) fn fit_text<'a, C: DrawTarget>(c: &C, s: &'a str, size: u32, room: i32) -> Cow<'a, str> {
    if c.text_width(s, size) <= room {
        return Cow::Borrowed(s);
    }
    let room = room - c.text_width("…", size);
    let mut used = 0;
    let end = s
        .char_indices()
        .find(|(_, ch)| {
            used += c.text_width(ch.encode_utf8(&mut [0; 4]), size);
            used > room
        })
        .map_or(s.len(), |(i, _)| i);
    let mut short = String::from(s[..end].trim_end());
    short.push('…');
    Cow::Owned(short)
}

// A title on the left and a value on the right. The value is shortened first.
fn title_and_value<C: DrawTarget>(
    c: &mut C,
    a: Rect,
    title: &str,
    value: &str,
    th: &Theme,
    color: u32,
) {
    let mid = a.y + a.h / 2;
    let title = fit_text(c, title, 22, a.w - 40 - 120);
    c.text(&title, a.x + 20, mid, 22, th.text);
    let room = a.w - 70 - c.text_width(&title, 22);
    let value = fit_text(c, value, 20, room);
    let w = c.text_width(&value, 20);
    c.text(&value, a.x + a.w - 20 - w, mid, 20, color);
    c.rect(Rect::new(a.x, a.y + a.h - 1, a.w, 1), th.line);
}

fn title<C: DrawTarget>(c: &mut C, a: Rect, s: &str, room: i32, th: &Theme) {
    c.text(
        &fit_text(c, s, 22, room),
        a.x + 20,
        a.y + a.h / 2,
        22,
        th.text,
    );
    c.rect(Rect::new(a.x, a.y + a.h - 1, a.w, 1), th.line);
}

/// Button styles from borealis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    /// Filled with the neutral color.
    Default,
    /// Filled with the accent color.
    Primary,
    /// Outline only.
    Bordered,
}

/// What an input cell accepts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputKind {
    /// Any text.
    Text,
    /// Text shown as dots.
    Password,
    /// Digits from the number pad.
    Number,
}

/// What the user did. The first value is the id of the item or dialog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Event {
    /// A button, detail, picture or radio cell was activated.
    Click(u32),
    /// A toggle changed to this state.
    Toggle(u32, bool),
    /// This option of a selector was chosen.
    Select(u32, usize),
    /// A slider moved to this value, from 0 to 100.
    Slide(u32, u8),
    /// An input cell changed. Read it with
    /// [`Ui::input_value`](crate::Ui::input_value).
    Input(u32),
    /// This button of a dialog was pressed, counting from 0.
    DialogButton(u32, usize),
    /// A dialog was closed with B, or by tapping outside it.
    DialogClosed(u32),
    /// Sent by your own [`Widget`]s. The second value is up to you.
    Custom(u32, i64),
}

/// An item that you draw yourself. Add it with [`Item::custom`].
///
/// ```
/// use nxrs_gui::{DrawTarget, Event, Item, Key, Rect, Theme, Widget};
///
/// struct ColorBox {
///     red: bool,
/// }
///
/// impl Widget for ColorBox {
///     fn draw(&self, c: &mut dyn DrawTarget, area: Rect, _: &Theme, _: bool, _: u32) {
///         c.round_rect(area.grow(-8), 6, if self.red { 0xff0000 } else { 0x00ff00 }, 255);
///     }
///
///     fn key(&mut self, key: Key) -> Option<Event> {
///         self.red = !self.red;
///         (key == Key::A).then_some(Event::Custom(1, self.red.into()))
///     }
/// }
///
/// let item = Item::custom(ColorBox { red: true });
/// # let _ = item;
/// ```
pub trait Widget {
    /// Draws the widget in `area`. `tick` counts frames, for animations.
    ///
    /// The focus highlight is already drawn.
    fn draw(&self, c: &mut dyn DrawTarget, area: Rect, theme: &Theme, focused: bool, tick: u32);

    /// Returns the id for [`Ui::item`](crate::Ui::item).
    fn id(&self) -> Option<u32> {
        None
    }

    /// Returns the height in pixels. The width is always 730.
    fn height(&self) -> i32 {
        70
    }

    /// Returns whether the focus can move onto the widget.
    fn focusable(&self) -> bool {
        true
    }

    /// Returns whether [`key`](Self::key) also gets left and right. Otherwise
    /// left goes back to the sidebar.
    fn handles_left_right(&self) -> bool {
        false
    }

    /// Handles a key while the widget has the focus.
    fn key(&mut self, _key: Key) -> Option<Event> {
        None
    }

    /// Handles a tap at a position inside the widget. Acts like A by default.
    fn tap(&mut self, _x: i32, _y: i32) -> Option<Event> {
        self.key(Key::A)
    }
}

/// One row in a tab.
///
/// Create items with the functions below, such as [`Item::button`]. The `id`
/// is a number of your choice that comes back in the [`Event`].
///
/// ```
/// use nxrs_gui::Item;
///
/// const SAVE: u32 = 1;
/// const LANGUAGE: u32 = 2;
///
/// let items = vec![
///     Item::header("Settings"),
///     Item::selector(LANGUAGE, "Language", ["English", "Italiano"], 0),
///     Item::primary_button(SAVE, "Save"),
/// ];
/// # let _ = items;
/// ```
#[non_exhaustive]
pub enum Item {
    /// A small title above a group of items.
    Header(String),
    /// Text. Long lines are wrapped.
    Label {
        /// Identifies the label, to change its text later.
        id: Option<u32>,
        /// The text.
        text: String,
    },
    /// A button. Sends [`Event::Click`].
    Button {
        /// Comes back in the event.
        id: u32,
        /// The text.
        text: String,
        /// How it looks.
        style: Style,
    },
    /// A title with a value. Sends [`Event::Click`].
    Detail {
        /// Comes back in the event.
        id: u32,
        /// Text on the left.
        title: String,
        /// Text on the right.
        detail: String,
    },
    /// An on/off setting. Sends [`Event::Toggle`].
    Toggle {
        /// Comes back in the event.
        id: u32,
        /// Text on the left.
        title: String,
        /// Whether it is on.
        on: bool,
    },
    /// One choice of a group. Sends [`Event::Click`].
    Radio {
        /// Comes back in the event.
        id: u32,
        /// Only one choice of each group in a tab is selected.
        group: u32,
        /// Text on the left.
        title: String,
        /// Whether this is the selected choice.
        selected: bool,
    },
    /// A list of options that opens as a menu. Sends [`Event::Select`].
    Selector {
        /// Comes back in the event.
        id: u32,
        /// Text on the left.
        title: String,
        /// The options.
        options: Vec<String>,
        /// Index of the selected option.
        selected: usize,
    },
    /// A value that the user can change. Sends [`Event::Slide`].
    Slider {
        /// Comes back in the event.
        id: u32,
        /// Text on the left.
        title: String,
        /// From 0 to 100.
        value: u8,
    },
    /// A bar that shows a value.
    Progress {
        /// Identifies the bar, to change its value later.
        id: u32,
        /// Text on the left.
        title: String,
        /// From 0 to 100.
        value: u8,
    },
    /// An animation that shows that something is happening.
    Spinner,
    /// A detail cell with a picture on the left. Sends [`Event::Click`].
    Picture {
        /// Comes back in the event.
        id: u32,
        /// The picture. `None` shows a gray box.
        image: Option<Image>,
        /// Text next to the picture.
        title: String,
        /// Text on the right.
        detail: String,
    },
    /// Text that the user can edit. Sends [`Event::Input`].
    Input {
        /// Comes back in the event.
        id: u32,
        /// Text on the left, and the title of the keyboard.
        title: String,
        /// The current text.
        value: String,
        /// Shown while the value is empty.
        placeholder: String,
        /// Longest allowed text in characters, from 1 to 500.
        max_len: u32,
        /// What can be typed.
        kind: InputKind,
    },
    /// Your own [`Widget`].
    Custom(Box<dyn Widget>),
}

impl Item {
    /// Creates a small title above a group of items.
    pub fn header(text: impl Into<String>) -> Self {
        Item::Header(text.into())
    }

    /// Creates text. Long lines are wrapped.
    pub fn label(text: impl Into<String>) -> Self {
        Item::Label {
            id: None,
            text: text.into(),
        }
    }

    /// Creates text that [`Ui::set_text`](crate::Ui::set_text) can change.
    pub fn label_with_id(id: u32, text: impl Into<String>) -> Self {
        Item::Label {
            id: Some(id),
            text: text.into(),
        }
    }

    /// Creates a plain button.
    pub fn button(id: u32, text: impl Into<String>) -> Self {
        Item::Button {
            id,
            text: text.into(),
            style: Style::Default,
        }
    }

    /// Creates a button in the accent color, for the main action.
    pub fn primary_button(id: u32, text: impl Into<String>) -> Self {
        Item::Button {
            id,
            text: text.into(),
            style: Style::Primary,
        }
    }

    /// Creates a button that is only an outline.
    pub fn bordered_button(id: u32, text: impl Into<String>) -> Self {
        Item::Button {
            id,
            text: text.into(),
            style: Style::Bordered,
        }
    }

    /// Creates a title with a value on the right.
    pub fn detail(id: u32, title: impl Into<String>, detail: impl Into<String>) -> Self {
        Item::Detail {
            id,
            title: title.into(),
            detail: detail.into(),
        }
    }

    /// Creates an on/off setting.
    pub fn toggle(id: u32, title: impl Into<String>, on: bool) -> Self {
        Item::Toggle {
            id,
            title: title.into(),
            on,
        }
    }

    /// Creates one choice of `group`.
    pub fn radio(id: u32, group: u32, title: impl Into<String>, selected: bool) -> Self {
        Item::Radio {
            id,
            group,
            title: title.into(),
            selected,
        }
    }

    /// Creates a menu. `selected` is the index of the chosen option.
    pub fn selector<O: Into<String>>(
        id: u32,
        title: impl Into<String>,
        options: impl IntoIterator<Item = O>,
        selected: usize,
    ) -> Self {
        let options = options.into_iter().map(Into::into).collect();
        Item::Selector {
            id,
            title: title.into(),
            options,
            selected,
        }
    }

    /// Creates a slider with a value from 0 to 100.
    pub fn slider(id: u32, title: impl Into<String>, value: u8) -> Self {
        Item::Slider {
            id,
            title: title.into(),
            value: value.min(100),
        }
    }

    /// Creates a progress bar with a value from 0 to 100.
    ///
    /// Change it with [`Ui::set_value`](crate::Ui::set_value).
    pub fn progress(id: u32, title: impl Into<String>, value: u8) -> Self {
        Item::Progress {
            id,
            title: title.into(),
            value: value.min(100),
        }
    }

    /// Creates a detail cell with a picture on the left.
    pub fn picture(
        id: u32,
        image: Option<Image>,
        title: impl Into<String>,
        detail: impl Into<String>,
    ) -> Self {
        Item::Picture {
            id,
            image,
            title: title.into(),
            detail: detail.into(),
        }
    }

    /// Creates a cell for editing text.
    ///
    /// ```
    /// use nxrs_gui::Item;
    ///
    /// let name = Item::text_input(1, "Name", "").with_placeholder("Not set").with_max_len(20);
    /// # let _ = name;
    /// ```
    pub fn text_input(id: u32, title: impl Into<String>, value: impl Into<String>) -> Self {
        Self::input(id, title.into(), value.into(), InputKind::Text)
    }

    /// Creates a cell for a password, which is shown as dots.
    pub fn password_input(id: u32, title: impl Into<String>, value: impl Into<String>) -> Self {
        Self::input(id, title.into(), value.into(), InputKind::Password)
    }

    /// Creates a cell for digits.
    pub fn number_input(id: u32, title: impl Into<String>, value: impl Into<String>) -> Self {
        Self::input(id, title.into(), value.into(), InputKind::Number)
    }

    fn input(id: u32, title: String, value: String, kind: InputKind) -> Self {
        Item::Input {
            id,
            title,
            value,
            placeholder: String::new(),
            max_len: 100,
            kind,
        }
    }

    /// Sets the text that an empty input cell shows. Does nothing for other
    /// items.
    pub fn with_placeholder(mut self, text: impl Into<String>) -> Self {
        if let Item::Input { placeholder, .. } = &mut self {
            *placeholder = text.into();
        }
        self
    }

    /// Sets how many characters an input cell accepts, up to 500. Does nothing
    /// for other items.
    pub fn with_max_len(mut self, characters: u32) -> Self {
        if let Item::Input { max_len, .. } = &mut self {
            *max_len = characters;
        }
        self
    }

    /// Creates an item that you draw yourself.
    pub fn custom(widget: impl Widget + 'static) -> Self {
        Item::Custom(Box::new(widget))
    }

    /// Returns the id, if this item has one.
    pub fn id(&self) -> Option<u32> {
        match self {
            Item::Header(_) | Item::Spinner => None,
            Item::Label { id, .. } => *id,
            Item::Button { id, .. }
            | Item::Detail { id, .. }
            | Item::Toggle { id, .. }
            | Item::Radio { id, .. }
            | Item::Selector { id, .. }
            | Item::Slider { id, .. }
            | Item::Progress { id, .. }
            | Item::Picture { id, .. }
            | Item::Input { id, .. } => Some(*id),
            Item::Custom(widget) => widget.id(),
        }
    }

    /// Returns whether the focus can move onto this item.
    pub fn focusable(&self) -> bool {
        match self {
            Item::Header(_) | Item::Label { .. } | Item::Progress { .. } | Item::Spinner => false,
            Item::Custom(widget) => widget.focusable(),
            _ => true,
        }
    }

    /// Returns the height in pixels.
    ///
    /// A label can be higher on the screen, because this does not know where
    /// its lines wrap.
    pub fn height(&self) -> i32 {
        match self {
            Item::Header(_) => 55,
            Item::Label { text, .. } => layout::label_height(text.lines().count()),
            Item::Button { .. } => 72,
            Item::Spinner => 90,
            Item::Picture { .. } => 100,
            Item::Custom(widget) => widget.height().max(0),
            _ => 70,
        }
    }

    pub(crate) fn draw<C: DrawTarget>(
        &self,
        c: &mut C,
        a: Rect,
        th: &Theme,
        labels: &Labels,
        focused: bool,
        tick: u32,
    ) {
        let mid = a.y + a.h / 2;
        let body = if let Item::Button { .. } = self {
            Rect::new(a.x, a.y + 6, a.w, 60)
        } else {
            a
        };
        if focused {
            c.highlight(body, th.highlight_bg, th.highlight_1, th.highlight_2, tick);
        }
        match self {
            Item::Header(t) => {
                c.rect(Rect::new(a.x, mid - 16, 5, 33), th.header_bar);
                c.text(&fit_text(c, t, 18, a.w - 16), a.x + 16, mid, 18, th.text);
                c.rect(Rect::new(a.x, a.y + a.h - 1, a.w, 1), th.line);
            }
            // `Ui` draws labels, because it knows where the lines wrap.
            Item::Label { .. } => {}
            Item::Button { text, style, .. } => {
                let mut color = th.text;
                match style {
                    Style::Primary => {
                        c.round_rect(body, 5, th.primary_bg, 255);
                        color = th.primary_text;
                    }
                    Style::Default => c.round_rect(body, 5, th.button_bg, 255),
                    Style::Bordered => {
                        c.round_rect(body, 5, th.text, 255);
                        let inner = if focused {
                            th.highlight_bg
                        } else {
                            th.background
                        };
                        c.round_rect(body.grow(-2), 3, inner, 255);
                    }
                }
                let text = fit_text(c, text, 18, a.w - 40);
                let w = c.text_width(&text, 18);
                c.text(&text, a.x + (a.w - w) / 2, mid, 18, color);
            }
            Item::Detail {
                title: t, detail, ..
            } => {
                title_and_value(c, a, t, detail, th, th.value);
            }
            Item::Picture {
                image,
                title: t,
                detail,
                ..
            } => {
                let area = Rect::new(a.x + 10, mid - PICTURE_SIDE / 2, PICTURE_SIDE, PICTURE_SIDE);
                match image {
                    Some(image) => c.image(image, fit(image, area)),
                    None => c.round_rect(area, 8, th.slider_empty, 90),
                }
                let indent = PICTURE_SIDE + 10;
                let rest = Rect::new(a.x + indent, a.y, a.w - indent, a.h);
                title_and_value(c, rest, t, detail, th, th.value);
                c.rect(Rect::new(a.x, a.y + a.h - 1, indent, 1), th.line);
            }
            Item::Toggle { title: t, on, .. } => {
                let (text, color) = if *on {
                    (&labels.on, th.value)
                } else {
                    (&labels.off, th.text_disabled)
                };
                title_and_value(c, a, t, text, th, color);
            }
            Item::Radio {
                title: t, selected, ..
            } => {
                title(c, a, t, a.w - 90, th);
                if *selected {
                    let dot = Rect::new(a.x + a.w - 50, mid - 15, 30, 30);
                    c.round_rect(dot, 15, th.value, 255);
                    for i in 0..6 {
                        c.rect(Rect::new(dot.x + 7 + i, mid - 1 + i, 3, 3), th.background);
                    }
                    for i in 0..11 {
                        c.rect(Rect::new(dot.x + 13 + i, mid + 4 - i, 3, 3), th.background);
                    }
                }
            }
            Item::Input {
                title: t,
                value: v,
                placeholder,
                kind,
                ..
            } => {
                let (shown, color) = match kind {
                    _ if v.is_empty() => (Cow::Borrowed(placeholder.as_str()), th.text_disabled),
                    InputKind::Password => (v.chars().map(|_| '•').collect(), th.value),
                    _ => (Cow::Borrowed(v.as_str()), th.value),
                };
                title_and_value(c, a, t, &shown, th, color);
            }
            Item::Selector {
                title: t,
                options,
                selected,
                ..
            } => {
                let value = options.get(*selected).map_or("", |s| s.as_str());
                title_and_value(c, a, t, value, th, th.value);
            }
            Item::Custom(widget) => widget.draw(c, a, th, focused, tick),
            Item::Slider {
                title: t, value: v, ..
            }
            | Item::Progress {
                title: t, value: v, ..
            } => {
                title(c, a, t, a.w - 380, th);
                let line = layout::slider_line(a);
                let filled = line.w * (*v).min(100) as i32 / 100;
                c.round_rect(line, 2, th.slider_empty, 255);
                c.round_rect(Rect::new(line.x, line.y, filled, 4), 2, th.primary_bg, 255);
                if let Item::Slider { .. } = self {
                    let knob = Rect::new(line.x + filled - 14, mid - 14, 28, 28);
                    c.round_rect(knob, 14, th.header_bar, 255);
                    c.round_rect(knob.grow(-2), 12, th.button_bg, 255);
                }
            }
            Item::Spinner => {
                const DOTS: [(i32, i32); 8] = [
                    (0, -28),
                    (20, -20),
                    (28, 0),
                    (20, 20),
                    (0, 28),
                    (-20, 20),
                    (-28, 0),
                    (-20, -20),
                ];
                for (i, (dx, dy)) in DOTS.into_iter().enumerate() {
                    let age = (tick / 6 + 8 - i as u32) % 8;
                    let dot = Rect::new(a.x + a.w / 2 + dx - 4, mid + dy - 4, 9, 9);
                    c.round_rect(dot, 4, th.header_bar, 255 - age * 28);
                }
            }
        }
    }
}
