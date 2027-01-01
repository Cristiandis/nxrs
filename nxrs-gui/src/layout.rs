//! Shared screen geometry for drawing and hit testing.

use crate::canvas::Rect;
use crate::frame::Tab;
use alloc::string::String;
use alloc::vec::Vec;

pub(crate) const SCREEN: Rect = Rect::new(0, 0, 1280, 720);
pub(crate) const VIEW_TOP: i32 = 88;
pub(crate) const FOOTER_H: i32 = 73;
pub(crate) const FOOTER_Y: i32 = SCREEN.h - FOOTER_H;
pub(crate) const VIEW_H: i32 = FOOTER_Y - VIEW_TOP;
pub(crate) const SIDEBAR_W: i32 = 410;
pub(crate) const ITEM_X: i32 = 470;
pub(crate) const ITEM_W: i32 = 730;
/// The area that shows the items.
pub(crate) const CONTENT: Rect = Rect::new(SIDEBAR_W, VIEW_TOP, SCREEN.w - SIDEBAR_W, VIEW_H - 1);

const LABEL_LINE_H: i32 = 34;

pub(crate) fn label_height(lines: usize) -> i32 {
    LABEL_LINE_H * lines.max(1) as i32 + 12
}

pub(crate) fn label_line_y(area: Rect, line: usize) -> i32 {
    area.y + 23 + LABEL_LINE_H * line as i32
}

/// Splits `text` into lines that are at most `room` pixels wide.
///
/// Breaks at spaces, and inside words that are too long for one line.
pub(crate) fn wrap(text: &str, room: i32, width: impl Fn(&str) -> i32) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in text.lines() {
        let mut line = String::new();
        let mut used = 0;
        for word in paragraph.split_inclusive(' ') {
            let full = width(word);
            // A trailing space may stick out of the line.
            if used + width(word.trim_end()) > room && used > 0 {
                lines.push(core::mem::take(&mut line));
                used = 0;
            }
            if full <= room {
                line.push_str(word);
                used += full;
                continue;
            }
            for ch in word.chars() {
                let w = width(ch.encode_utf8(&mut [0; 4]));
                if used + w > room && used > 0 {
                    lines.push(core::mem::take(&mut line));
                    used = 0;
                }
                line.push(ch);
                used += w;
            }
        }
        lines.push(line);
    }
    lines
}

const PAD_TOP: i32 = 32;
const PAD_BOTTOM: i32 = 30;
const CONTENT_TOP: i32 = VIEW_TOP + PAD_TOP;
const ITEM_OVERDRAW: i32 = 20;

const TAB_H: i32 = 70;
const TAB_SEPARATOR_H: i32 = 30;

const SLIDER_WIDTH: i32 = 300;
const SLIDER_RIGHT_MARGIN: i32 = 40;

pub(crate) fn max_scroll(heights: impl Iterator<Item = i32>) -> i32 {
    (heights.sum::<i32>() + PAD_TOP + PAD_BOTTOM - VIEW_H).max(0)
}

/// Returns the scroll position closest to `scroll` that shows all of an item.
pub(crate) fn scroll_for_item(
    heights: impl Iterator<Item = i32>,
    index: usize,
    scroll: i32,
) -> i32 {
    let (mut top, mut bottom) = (0, 0);
    for height in heights.take(index + 1) {
        top = bottom;
        bottom += height;
    }
    // Also show what is just above, which is often a header.
    let lowest = (top - 60).max(0);
    let highest = (bottom + PAD_TOP + PAD_BOTTOM - VIEW_H).max(0);
    scroll.min(lowest).max(highest)
}

pub(crate) fn item_rects(
    heights: impl Iterator<Item = i32>,
    scroll: i32,
) -> impl Iterator<Item = (usize, Rect)> {
    let mut y = CONTENT_TOP - scroll;
    heights.enumerate().map(move |(i, h)| {
        let rect = Rect::new(ITEM_X, y, ITEM_W, h);
        y += h;
        (i, rect)
    })
}

pub(crate) fn item_visible(rect: Rect) -> bool {
    rect.y + rect.h > VIEW_TOP - ITEM_OVERDRAW && rect.y < FOOTER_Y + ITEM_OVERDRAW
}

fn tab_advance(tab: &Tab) -> i32 {
    TAB_H + if tab.separated { TAB_SEPARATOR_H } else { 0 }
}

pub(crate) fn sidebar_rects(
    tabs: &[Tab],
    active: usize,
) -> impl Iterator<Item = (usize, Rect)> + '_ {
    let active_y: i32 = tabs.iter().take(active + 1).map(tab_advance).sum();
    let mut y = VIEW_TOP + PAD_TOP - (active_y - (VIEW_H - 64)).max(0);
    tabs.iter().enumerate().map(move |(i, tab)| {
        if tab.separated {
            y += TAB_SEPARATOR_H;
        }
        let rect = Rect::new(80, y, 290, TAB_H);
        y += TAB_H;
        (i, rect)
    })
}

fn slider_x(x: i32, w: i32) -> i32 {
    x + w - SLIDER_WIDTH - SLIDER_RIGHT_MARGIN
}

pub(crate) fn slider_line(a: Rect) -> Rect {
    let mid = a.y + a.h / 2;
    Rect::new(slider_x(a.x, a.w), mid - 2, SLIDER_WIDTH, 4)
}

pub(crate) fn item_slider_value(x: i32) -> u8 {
    let line_x = slider_x(ITEM_X, ITEM_W);
    (((x - line_x).clamp(0, SLIDER_WIDTH) * 100) / SLIDER_WIDTH) as u8
}

const DROPDOWN_ROWS: usize = 6;
pub(crate) const DROPDOWN_ROW_H: i32 = 60;

/// Returns how many options fit on the screen.
pub(crate) fn dropdown_rows(options: usize) -> usize {
    options.min(DROPDOWN_ROWS)
}

pub(crate) struct Dropdown {
    pub(crate) shown: usize,
    pub(crate) top: i32,
}

impl Dropdown {
    pub(crate) fn new(options: usize) -> Self {
        let shown = dropdown_rows(options);
        let top = FOOTER_Y - DROPDOWN_ROW_H * shown as i32 - 110;
        Self { shown, top }
    }

    pub(crate) fn row(&self, row: usize) -> Rect {
        Rect::new(
            232,
            self.top + 90 + DROPDOWN_ROW_H * row as i32,
            816,
            DROPDOWN_ROW_H,
        )
    }
}

pub(crate) const DIALOG_TEXT_W: i32 = 688;
const DIALOG_LINE_H: i32 = 36;
const DIALOG_BUTTONS_H: i32 = 72;

pub(crate) struct DialogLayout {
    pub(crate) panel: Rect,
    first_line: i32,
}

impl DialogLayout {
    /// The panel grows when there are more than three lines.
    pub(crate) fn new(lines: usize) -> Self {
        let text = DIALOG_LINE_H * lines as i32;
        let body = (text + 120).clamp(228, SCREEN.h - 40 - DIALOG_BUTTONS_H);
        let h = body + DIALOG_BUTTONS_H;
        let panel = Rect::new(256, (SCREEN.h - h) / 2, 768, h);
        let first_line = panel.y + (body - text) / 2 + DIALOG_LINE_H / 2;
        Self {
            panel,
            first_line: first_line.max(panel.y + DIALOG_LINE_H),
        }
    }

    pub(crate) fn separator(&self) -> Rect {
        let y = self.panel.y + self.panel.h - DIALOG_BUTTONS_H;
        Rect::new(self.panel.x, y, self.panel.w, 1)
    }

    pub(crate) fn message_y(&self, line: usize) -> i32 {
        self.first_line + DIALOG_LINE_H * line as i32
    }

    pub(crate) fn button(&self, index: usize, count: usize) -> Rect {
        let n = count.max(1) as i32;
        Rect::new(
            self.panel.x + self.panel.w / n * index as i32,
            self.separator().y + 1,
            self.panel.w / n,
            DIALOG_BUTTONS_H - 1,
        )
        .grow(-6)
    }
}
