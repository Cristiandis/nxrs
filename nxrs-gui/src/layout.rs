//! Shared screen geometry for drawing and hit testing.

use crate::canvas::Rect;
use crate::frame::Tab;
use crate::views::Item;

pub(crate) const SCREEN: Rect = Rect::new(0, 0, 1280, 720);
pub(crate) const VIEW_TOP: i32 = 88;
pub(crate) const FOOTER_H: i32 = 73;
pub(crate) const FOOTER_Y: i32 = SCREEN.h - FOOTER_H;
pub(crate) const VIEW_H: i32 = FOOTER_Y - VIEW_TOP;
pub(crate) const SIDEBAR_W: i32 = 410;
pub(crate) const ITEM_X: i32 = 470;
pub(crate) const ITEM_W: i32 = 730;

const PAD_TOP: i32 = 32;
const PAD_BOTTOM: i32 = 30;
const CONTENT_TOP: i32 = VIEW_TOP + PAD_TOP;
const ITEM_OVERDRAW: i32 = 20;

const TAB_H: i32 = 70;
const TAB_SEPARATOR_H: i32 = 30;

const SLIDER_WIDTH: i32 = 300;
const SLIDER_RIGHT_MARGIN: i32 = 40;

pub(crate) fn max_scroll(items: &[Item]) -> i32 {
    let total: i32 = items.iter().map(Item::height).sum();
    (total + PAD_TOP + PAD_BOTTOM - VIEW_H).max(0)
}

pub(crate) fn scroll_for_item(items: &[Item], index: usize) -> i32 {
    let bottom: i32 = items[..=index].iter().map(Item::height).sum();
    (bottom + PAD_TOP + PAD_BOTTOM - VIEW_H).max(0)
}

pub(crate) fn item_rects(
    items: &[Item],
    scroll: i32,
) -> impl Iterator<Item = (usize, Rect)> + '_ {
    let mut y = CONTENT_TOP - scroll;
    items.iter().enumerate().map(move |(i, item)| {
        let h = item.height();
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
const DROPDOWN_ROW_H: i32 = 60;

pub(crate) struct Dropdown {
    pub(crate) first: usize,
    pub(crate) shown: usize,
    pub(crate) top: i32,
}

impl Dropdown {
    pub(crate) fn new(cursor: usize, len: usize) -> Self {
        let shown = len.min(DROPDOWN_ROWS);
        let first = (cursor + 1).saturating_sub(shown);
        let top = FOOTER_Y - DROPDOWN_ROW_H * shown as i32 - 110;
        Self { first, shown, top }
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

pub(crate) struct DialogLayout {
    pub(crate) panel: Rect,
}

impl DialogLayout {
    pub(crate) const fn new() -> Self {
        Self {
            panel: Rect::new(256, 210, 768, 300),
        }
    }

    pub(crate) fn separator(&self) -> Rect {
        Rect::new(self.panel.x, self.panel.y + 228, self.panel.w, 1)
    }

    pub(crate) fn message_y(&self, line: usize) -> i32 {
        self.panel.y + 90 + 36 * line as i32
    }

    pub(crate) fn button(&self, index: usize, count: usize) -> Rect {
        let n = count.max(1) as i32;
        Rect::new(
            self.panel.x + self.panel.w / n * index as i32,
            self.panel.y + 229,
            self.panel.w / n,
            71,
        )
        .grow(-6)
    }
}
