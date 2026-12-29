//! The views that can be placed in a tab, matching borealis cells and widgets.

use crate::canvas::{DrawTarget, Rect};
use crate::image::Image;
use crate::layout;
use crate::theme::Theme;
use alloc::string::String;
use alloc::vec::Vec;

const LABEL_LINE_H: i32 = 34;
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

fn value<C: DrawTarget>(c: &mut C, a: Rect, s: &str, mid: i32, color: u32) {
    let w = c.text_width(s, 20);
    c.text(s, a.x + a.w - 20 - w, mid, 20, color);
}

fn title<C: DrawTarget>(c: &mut C, a: Rect, s: &str, th: &Theme) {
    let mid = a.y + a.h / 2;
    c.text(s, a.x + 20, mid, 22, th.text);
    c.rect(Rect::new(a.x, a.y + a.h - 1, a.w, 1), th.line);
}

/// Button styles from borealis.
#[derive(Clone, Copy, PartialEq)]
pub enum Style {
    /// Filled with the neutral color.
    Default,
    /// Filled with the accent color.
    Primary,
    /// Outline only.
    Bordered,
}

/// What an input cell accepts.
#[derive(Clone, Copy, PartialEq)]
pub enum InputKind {
    /// Any text.
    Text,
    /// Text shown as dots.
    Password,
    /// Digits from the number pad.
    Number,
}

/// What the user did. `id` is the one given when the view was created.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// A button, detail or picture cell was activated.
    Click(u32),
    /// A boolean cell changed.
    Toggle(u32, bool),
    /// A selector cell changed.
    Select(u32, usize),
    /// A slider moved (0 to 100).
    Slide(u32, u8),
    /// An input cell changed. Read it with `Ui::input_value`.
    Input(u32),
}

/// One view in a tab's content column.
#[allow(missing_docs)]
#[non_exhaustive]
pub enum Item {
    Header(String),
    Label(String),
    Button { id: u32, text: String, style: Style },
    Detail { id: u32, title: String, detail: String },
    Bool { id: u32, title: String, on: bool },
    Radio { id: u32, group: u32, title: String, selected: bool },
    Selector { id: u32, title: String, options: Vec<String>, selected: usize },
    Slider { id: u32, title: String, value: u8 },
    Progress { title: String, value: u8 },
    Spinner,
    /// A detail cell with a picture on the left, such as an avatar. A gray
    /// box is shown while `image` is `None`.
    Picture { id: u32, image: Option<Image>, title: String, detail: String },
    Input { id: u32, title: String, value: String, placeholder: String, max_len: u32, kind: InputKind },
}

impl Item {
    /// Whether the highlight can move onto this view.
    pub fn focusable(&self) -> bool {
        !matches!(self, Item::Header(_) | Item::Label(_))
    }

    /// Height in pixels.
    pub fn height(&self) -> i32 {
        match self {
            Item::Header(_) => 55,
            Item::Label(t) => LABEL_LINE_H * t.lines().count().max(1) as i32 + 12,
            Item::Button { .. } => 72,
            Item::Spinner => 90,
            Item::Picture { .. } => 100,
            _ => 70,
        }
    }

    pub(crate) fn draw<C: DrawTarget>(&self, c: &mut C, a: Rect, th: &Theme, focused: bool, tick: u32) {
        let mid = a.y + a.h / 2;
        let body = if let Item::Button { .. } = self { Rect::new(a.x, a.y + 6, a.w, 60) } else { a };
        if focused {
            c.highlight(body, th.highlight_bg, th.highlight_1, th.highlight_2, tick);
        }
        match self {
            Item::Header(t) => {
                c.rect(Rect::new(a.x, mid - 16, 5, 33), th.header_bar);
                c.text(t, a.x + 16, mid, 18, th.text);
                c.rect(Rect::new(a.x, a.y + a.h - 1, a.w, 1), th.line);
            }
            Item::Label(t) => {
                for (i, line) in t.lines().enumerate() {
                    c.text(line, a.x, a.y + 23 + LABEL_LINE_H * i as i32, 20, th.text);
                }
            }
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
                        let inner = if focused { th.highlight_bg } else { th.background };
                        c.round_rect(body.grow(-2), 3, inner, 255);
                    }
                }
                let w = c.text_width(text, 18);
                c.text(text, a.x + (a.w - w) / 2, mid, 18, color);
            }
            Item::Detail { title: t, detail, .. } => {
                title(c, a, t, th);
                value(c, a, detail, mid, th.value);
            }
            Item::Picture { image, title: t, detail, .. } => {
                let area = Rect::new(a.x + 10, mid - PICTURE_SIDE / 2, PICTURE_SIDE, PICTURE_SIDE);
                match image {
                    Some(image) => c.image(image, fit(image, area)),
                    None => c.round_rect(area, 8, th.slider_empty, 90),
                }
                c.text(t, area.x + area.w + 20, mid, 22, th.text);
                value(c, a, detail, mid, th.value);
                c.rect(Rect::new(a.x, a.y + a.h - 1, a.w, 1), th.line);
            }
            Item::Bool { title: t, on, .. } => {
                title(c, a, t, th);
                value(c, a, if *on { "On" } else { "Off" }, mid, if *on { th.value } else { th.text_disabled });
            }
            Item::Radio { title: t, selected, .. } => {
                title(c, a, t, th);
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
            Item::Input { title: t, value: v, placeholder, kind, .. } => {
                title(c, a, t, th);
                if v.is_empty() {
                    value(c, a, placeholder, mid, th.text_disabled);
                } else {
                    let mut shown: String = match kind {
                        InputKind::Password => v.chars().map(|_| '•').collect(),
                        _ => v.clone(),
                    };
                    let room = a.w - 80 - c.text_width(t, 22);
                    if c.text_width(&shown, 20) > room {
                        while !shown.is_empty() && c.text_width(&shown, 20) + c.text_width("…", 20) > room {
                            shown.pop();
                        }
                        shown.push('…');
                    }
                    value(c, a, &shown, mid, th.value);
                }
            }
            Item::Selector { title: t, options, selected, .. } => {
                title(c, a, t, th);
                if let Some(s) = options.get(*selected) {
                    value(c, a, s, mid, th.value);
                }
            }
            Item::Slider { title: t, value: v, .. } | Item::Progress { title: t, value: v } => {
                title(c, a, t, th);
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
                const DOTS: [(i32, i32); 8] = [(0, -28), (20, -20), (28, 0), (20, 20), (0, 28), (-20, 20), (-28, 0), (-20, -20)];
                for (i, (dx, dy)) in DOTS.into_iter().enumerate() {
                    let age = (tick / 6 + 8 - i as u32) % 8;
                    let dot = Rect::new(a.x + a.w / 2 + dx - 4, mid + dy - 4, 9, 9);
                    c.round_rect(dot, 4, th.header_bar, 255 - age * 28);
                }
            }
        }
    }
}
