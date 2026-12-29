//! `AppletFrame`, `TabFrame`, `Sidebar`, `Dropdown` and `Dialog`.

use crate::canvas::{DrawTarget, Rect};
use crate::layout::{self, DialogLayout, Dropdown};
use crate::theme::Theme;
use crate::views::{Event, Item};
use alloc::string::String;
use alloc::vec::Vec;

/// Buttons the UI reacts to.
#[derive(Clone, Copy, PartialEq)]
#[allow(missing_docs)]
pub enum Key {
    Up,
    Down,
    Left,
    Right,
    A,
    B,
}

/// A sidebar entry and its content.
pub struct Tab {
    /// Sidebar text.
    pub title: String,
    /// Content, from top to bottom.
    pub items: Vec<Item>,
    /// Draws a sidebar separator above this tab.
    pub separated: bool,
}

/// A message box with one or more buttons.
pub struct Dialog {
    /// Lines separated by `\n`.
    pub message: String,
    /// Button labels; pressing one reports [`Event::Select`].
    pub buttons: Vec<String>,
    /// Reported back in the event.
    pub id: u32,
}

enum Popup {
    None,
    Dropdown { item: usize, cursor: usize },
    Dialog { dialog: Dialog, cursor: usize },
}

/// The whole window: header, sidebar, content and hint bar.
pub struct Ui {
    /// Header title.
    pub title: String,
    /// The tabs.
    pub tabs: Vec<Tab>,
    tab: usize,
    // `None` while the sidebar has the focus.
    focus: Option<usize>,
    popup: Popup,
    scroll: i32,
    // Input cell waiting for the keyboard.
    keyboard: Option<usize>,
}

impl Ui {
    /// Creates a window with the sidebar focused.
    pub fn new(title: &str, tabs: Vec<Tab>) -> Self {
        Self { title: title.into(), tabs, tab: 0, focus: None, popup: Popup::None, scroll: 0, keyboard: None }
    }

    /// The text of the input cell with this `id`.
    pub fn input_value(&self, id: u32) -> Option<&str> {
        self.tabs.iter().flat_map(|t| &t.items).find_map(|item| match item {
            Item::Input { id: i, value, .. } if *i == id => Some(value.as_str()),
            _ => None,
        })
    }

    pub(crate) fn take_keyboard(&mut self) -> Option<&mut Item> {
        let index = self.keyboard.take()?;
        self.tabs.get_mut(self.tab)?.items.get_mut(index)
    }

    /// Opens a dialog on top of everything.
    pub fn show_dialog(&mut self, dialog: Dialog) {
        self.popup = Popup::Dialog { dialog, cursor: 0 };
    }

    /// Scrolls the content by `delta` pixels (clamped).
    pub fn scroll_by(&mut self, delta: i32) {
        self.scroll = self.scroll.saturating_add(delta).max(0);
        self.clamp_scroll();
    }

    fn clamp_scroll(&mut self) {
        if let Some(tab) = self.tabs.get(self.tab) {
            self.scroll = self.scroll.clamp(0, layout::max_scroll(&tab.items));
        }
    }

    fn activate(&mut self, index: usize, x: Option<i32>) -> Option<Event> {
        let tab = self.tabs.get_mut(self.tab)?;
        let mut group = None;
        let event = match tab.items.get_mut(index)? {
            Item::Button { id, .. } | Item::Detail { id, .. } | Item::Picture { id, .. } => Some(Event::Click(*id)),
            Item::Bool { id, on, .. } => {
                *on = !*on;
                Some(Event::Toggle(*id, *on))
            }
            Item::Radio { id, group: g, selected, .. } => {
                *selected = true;
                group = Some(*g);
                Some(Event::Click(*id))
            }
            Item::Input { .. } => {
                self.keyboard = Some(index);
                None
            }
            Item::Selector { selected, .. } => {
                self.popup = Popup::Dropdown { item: index, cursor: *selected };
                None
            }
            Item::Slider { id, value, .. } => {
                let new_value = layout::item_slider_value(x?);
                *value = new_value;
                Some(Event::Slide(*id, new_value))
            }
            _ => None,
        };
        if let Some(g) = group {
            for (i, item) in tab.items.iter_mut().enumerate() {
                if i != index {
                    if let Item::Radio { group, selected, .. } = item {
                        if *group == g {
                            *selected = false;
                        }
                    }
                }
            }
        }
        event
    }

    /// Handles one key press. `B` closes popups and returns to the sidebar.
    pub fn input(&mut self, key: Key) -> Option<Event> {
        match &mut self.popup {
            Popup::Dropdown { item, cursor } => {
                let item = *item;
                let Some(Item::Selector { id, options, selected, .. }) =
                    self.tabs.get_mut(self.tab).and_then(|t| t.items.get_mut(item))
                else { return None };
                match key {
                    Key::Up => *cursor = cursor.saturating_sub(1),
                    Key::Down => *cursor = (*cursor + 1).min(options.len().saturating_sub(1)),
                    Key::A => {
                        *selected = *cursor;
                        let ev = Event::Select(*id, *cursor);
                        self.popup = Popup::None;
                        return Some(ev);
                    }
                    Key::B => self.popup = Popup::None,
                    _ => {}
                }
                return None;
            }
            Popup::Dialog { dialog, cursor } => {
                match key {
                    Key::Left => *cursor = cursor.saturating_sub(1),
                    Key::Right => *cursor = (*cursor + 1).min(dialog.buttons.len().saturating_sub(1)),
                    Key::A => {
                        let ev = Event::Select(dialog.id, *cursor);
                        self.popup = Popup::None;
                        return Some(ev);
                    }
                    Key::B => self.popup = Popup::None,
                    _ => {}
                }
                return None;
            }
            Popup::None => {}
        }

        let items = &mut self.tabs.get_mut(self.tab)?.items;
        let next = |from: usize| (from..items.len()).find(|&i| items[i].focusable());
        let Some(f) = self.focus else {
            match key {
                Key::Up => self.tab = self.tab.saturating_sub(1),
                Key::Down => self.tab = (self.tab + 1).min(self.tabs.len() - 1),
                Key::A | Key::Right => self.focus = next(0),
                _ => {}
            }
            if self.focus.is_none() {
                self.scroll = 0;
            }
            return None;
        };
        match key {
            Key::Up => {
                if let Some(p) = (0..f).rev().find(|&i| items[i].focusable()) {
                    self.focus = Some(p);
                    self.scroll = layout::scroll_for_item(items, p);
                } else {
                    self.scroll = (self.scroll - 60).max(0);
                }
            }
            Key::Down => {
                if let Some(n) = next(f + 1) {
                    self.focus = Some(n);
                    self.scroll = layout::scroll_for_item(items, n);
                } else {
                    self.scroll += 60;
                }
            }
            Key::B => self.focus = None,
            Key::Left if !matches!(items[f], Item::Slider { .. }) => self.focus = None,
            _ => {}
        }
        self.clamp_scroll();
        match key {
            Key::A => self.activate(f, None),
            Key::Left | Key::Right => {
                let items = &mut self.tabs.get_mut(self.tab)?.items;
                if let Item::Slider { id, value, .. } = &mut items[f] {
                    *value = if key == Key::Left { value.saturating_sub(5) } else { (*value + 5).min(100) };
                    return Some(Event::Slide(*id, *value));
                }
                None
            }
            _ => None,
        }
    }

    /// Returns the content item index at (x, y), if any.
    pub fn item_index_at(&self, x: i32, y: i32) -> Option<usize> {
        if x < layout::SIDEBAR_W { return None; }
        let tab = self.tabs.get(self.tab)?;
        layout::item_rects(&tab.items, self.scroll)
            .find(|(_, rect)| rect.contains(x, y))
            .map(|(i, _)| i)
    }

    /// Whether the item at index is a slider.
    pub fn is_slider(&self, idx: usize) -> bool {
        self.tabs.get(self.tab).and_then(|t| t.items.get(idx)).map(|it| matches!(it, Item::Slider { .. })).unwrap_or(false)
    }

    /// Updates a slider from a touch x coordinate and returns the event.
    pub fn drag_slider(&mut self, idx: usize, x: i32) -> Option<Event> {
        let new_val = layout::item_slider_value(x);
        if let Some(Item::Slider { id, value, .. }) = self.tabs.get_mut(self.tab).and_then(|t| t.items.get_mut(idx)) {
            *value = new_val;
            return Some(Event::Slide(*id, new_val));
        }
        None
    }

    /// Handles a touch tap at (x, y). Returns an event when one is produced.
    pub fn touch(&mut self, x: i32, y: i32) -> Option<Event> {
        match &mut self.popup {
            Popup::Dropdown { item, cursor } => {
                let item = *item;
                let Some(Item::Selector { options, .. }) =
                    self.tabs.get(self.tab).and_then(|t| t.items.get(item))
                else { return None };
                let dropdown = Dropdown::new(*cursor, options.len());
                for row in 0..dropdown.shown {
                    if !dropdown.row(row).contains(x, y) {
                        continue;
                    }
                    let idx = dropdown.first + row;
                    if let Some(Item::Selector { id, options, selected, .. }) =
                        self.tabs.get_mut(self.tab).and_then(|t| t.items.get_mut(item))
                    {
                        if idx < options.len() {
                            *selected = idx;
                            let ev = Event::Select(*id, idx);
                            self.popup = Popup::None;
                            return Some(ev);
                        }
                    }
                }
                self.popup = Popup::None;
                return None;
            }
            Popup::Dialog { dialog, .. } => {
                let dialog_id = dialog.id;
                let buttons = dialog.buttons.len();
                let layout = DialogLayout::new();
                for i in 0..buttons {
                    if layout.button(i, buttons).contains(x, y) {
                        self.popup = Popup::None;
                        return Some(Event::Select(dialog_id, i));
                    }
                }
                self.popup = Popup::None;
                return None;
            }
            Popup::None => {}
        }

        if x < layout::SIDEBAR_W {
            for (i, rect) in layout::sidebar_rects(&self.tabs, self.tab) {
                if rect.contains(x, y) {
                    self.tab = i;
                    self.focus = None;
                    self.scroll = 0;
                    return None;
                }
            }
            return None;
        }

        let hit = self.item_index_at(x, y);
        if let Some(i) = hit {
            self.focus = Some(i);
            return self.activate(i, Some(x));
        }
        None
    }

    /// Draws a full frame. `tick` counts frames and drives animations.
    pub fn draw<C: DrawTarget>(&mut self, c: &mut C, th: &Theme, tick: u32) {
        let screen = layout::SCREEN;
        c.set_clip(screen);
        c.rect(screen, th.background);

        c.text(&self.title, 70, 48, 28, th.text);
        c.rect(Rect::new(30, layout::VIEW_TOP - 1, 1220, 1), th.separator);
        c.rect(Rect::new(30, layout::FOOTER_Y, 1220, 1), th.separator);
        let mut x = 1225;
        for (glyph, label) in [("A", "OK"), ("B", "Back"), ("+", "Exit")] {
            x -= c.text_width(label, 22);
            c.text(label, x, 684, 22, th.text);
            x -= 38;
            c.round_rect(Rect::new(x, 670, 28, 28), 14, th.text, 255);
            let w = c.text_width(glyph, 18);
            c.text(glyph, x + (28 - w) / 2, 684, 18, th.background);
            x -= 30;
        }

        let sidebar = Rect::new(0, layout::VIEW_TOP, layout::SIDEBAR_W, layout::VIEW_H - 1);
        c.set_clip(sidebar);
        c.rect(sidebar, th.sidebar_bg);
        for (i, a) in layout::sidebar_rects(&self.tabs, self.tab) {
            let tab = &self.tabs[i];
            if tab.separated {
                c.rect(Rect::new(a.x, a.y - 15, a.w, 1), th.line);
            }
            if i == self.tab {
                if self.focus.is_none() {
                    c.highlight(a, th.highlight_bg, th.highlight_1, th.highlight_2, tick);
                }
                c.rect(Rect::new(a.x + 8, a.y + 9, 4, 52), th.accent);
            }
            c.text(&tab.title, a.x + 24, a.y + 35, 22, if i == self.tab { th.accent } else { th.text });
        }

        c.set_clip(Rect::new(
            layout::SIDEBAR_W,
            layout::VIEW_TOP,
            layout::SCREEN.w - layout::SIDEBAR_W,
            layout::VIEW_H - 1,
        ));
        self.clamp_scroll();
        let Some(tab) = self.tabs.get(self.tab) else { return };
        for (i, a) in layout::item_rects(&tab.items, self.scroll) {
            if layout::item_visible(a) {
                tab.items[i].draw(c, a, th, self.focus == Some(i), tick);
            }
        }

        c.set_clip(screen);
        match &self.popup {
            Popup::None => {}
            Popup::Dropdown { item, cursor } => {
                let Some(Item::Selector { title, options, .. }) = tab.items.get(*item) else { return };
                let dropdown = Dropdown::new(*cursor, options.len());
                c.round_rect(screen, 0, 0, 178);
                c.rect(Rect::new(0, dropdown.top, layout::SCREEN.w, layout::SCREEN.h - dropdown.top), th.background);
                c.text(title, 70, dropdown.top + 35, 24, th.text);
                c.rect(Rect::new(30, dropdown.top + 70, 1220, 1), th.separator);
                for row in 0..dropdown.shown {
                    let i = dropdown.first + row;
                    let a = dropdown.row(row);
                    if i == *cursor {
                        c.highlight(a, th.highlight_bg, th.highlight_1, th.highlight_2, tick);
                    }
                    c.text(&options[i], a.x + 20, a.y + 30, 20, th.text);
                }
            }
            Popup::Dialog { dialog, cursor } => {
                let layout = DialogLayout::new();
                c.round_rect(screen, 0, 0, 178);
                c.round_rect(layout.panel, 5, th.background, 255);
                for (i, line) in dialog.message.lines().enumerate() {
                    let w = c.text_width(line, 24);
                    c.text(line, 640 - w / 2, layout.message_y(i), 24, th.text);
                }
                c.rect(layout.separator(), th.line);
                let count = dialog.buttons.len();
                for (i, label) in dialog.buttons.iter().enumerate() {
                    let b = layout.button(i, count);
                    if i == *cursor {
                        c.highlight(b, th.highlight_bg, th.highlight_1, th.highlight_2, tick);
                    }
                    let w = c.text_width(label, 20);
                    c.text(label, b.x + (b.w - w) / 2, b.y + b.h / 2, 20, th.accent);
                }
            }
        }
    }
}
