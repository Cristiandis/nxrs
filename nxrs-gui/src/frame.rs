//! The window: [`Ui`], its [`Tab`]s and [`Dialog`]s.

use crate::canvas::{DrawTarget, Rect};
use crate::layout::{self, DialogLayout, Dropdown};
use crate::theme::Theme;
use crate::views::{Event, Item, fit_text};
use alloc::borrow::ToOwned;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

/// Buttons the UI reacts to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// D-pad or left stick up.
    Up,
    /// D-pad or left stick down.
    Down,
    /// D-pad or left stick left.
    Left,
    /// D-pad or left stick right.
    Right,
    /// The A button: activate.
    A,
    /// The B button: go back.
    B,
}

/// A page of the window, with its entry in the sidebar.
///
/// ```
/// use nxrs_gui::{Item, Tab};
///
/// let tab = Tab::new("Settings", vec![Item::slider(1, "Volume", 50)]);
/// # let _ = tab;
/// ```
#[derive(Default)]
pub struct Tab {
    /// Sidebar text.
    pub title: String,
    /// Content, from top to bottom.
    pub items: Vec<Item>,
    /// Draws a sidebar separator above this tab.
    pub separated: bool,
}

impl Tab {
    /// Creates a tab.
    pub fn new(title: impl Into<String>, items: Vec<Item>) -> Self {
        Self {
            title: title.into(),
            items,
            separated: false,
        }
    }

    /// Draws a line above this tab in the sidebar.
    pub fn with_separator(mut self) -> Self {
        self.separated = true;
        self
    }
}

/// A message box. Show it with [`Ui::show_dialog`].
///
/// ```
/// use nxrs_gui::Dialog;
///
/// let dialog = Dialog::new(7, "Delete the save file?", ["Cancel", "Delete"]);
/// # let _ = dialog;
/// ```
pub struct Dialog {
    /// The text. Long lines are wrapped.
    pub message: String,
    /// Button labels, from left to right.
    pub buttons: Vec<String>,
    /// Reported back in [`Event::DialogButton`] and [`Event::DialogClosed`].
    pub id: u32,
}

impl Dialog {
    /// Creates a dialog.
    pub fn new<B: Into<String>>(
        id: u32,
        message: impl Into<String>,
        buttons: impl IntoIterator<Item = B>,
    ) -> Self {
        Self {
            id,
            message: message.into(),
            buttons: buttons.into_iter().map(Into::into).collect(),
        }
    }

    /// Creates a dialog with one "OK" button.
    pub fn message(id: u32, message: impl Into<String>) -> Self {
        Self::new(id, message, ["OK"])
    }
}

/// The words that the UI itself shows. Change them to translate the UI.
///
/// ```
/// use nxrs_gui::{Labels, Ui};
///
/// let mut ui = Ui::new("La mia app", vec![]);
/// ui.labels = Labels { back: "Indietro".into(), exit: "Esci".into(), ..Labels::default() };
/// ```
#[derive(Clone, Debug)]
pub struct Labels {
    /// Hint for the A button.
    pub ok: String,
    /// Hint for the B button.
    pub back: String,
    /// Hint for the + button.
    pub exit: String,
    /// Value of a toggle that is on.
    pub on: String,
    /// Value of a toggle that is off.
    pub off: String,
}

impl Default for Labels {
    fn default() -> Self {
        Self {
            ok: "OK".into(),
            back: "Back".into(),
            exit: "Exit".into(),
            on: "On".into(),
            off: "Off".into(),
        }
    }
}

enum Popup {
    None,
    Dropdown {
        item: usize,
        cursor: usize,
        // First visible option.
        first: usize,
        // Touch movement that has not scrolled a whole row yet.
        drag: i32,
    },
    Dialog {
        dialog: Dialog,
        cursor: usize,
        lines: Vec<String>,
    },
}

/// The whole window: header, sidebar, content and hint bar.
pub struct Ui {
    /// Header title.
    pub title: String,
    /// The tabs. You can change them at any time.
    pub tabs: Vec<Tab>,
    /// The words that the UI itself shows.
    pub labels: Labels,
    /// The colors, or `None` to follow the system theme.
    pub theme: Option<Theme>,
    /// Whether the + button closes the UI. On by default.
    pub exit_on_plus: bool,
    tab: usize,
    // `None` while the sidebar has the focus.
    focus: Option<usize>,
    popup: Popup,
    scroll: i32,
    // Input cell waiting for the keyboard.
    keyboard: Option<usize>,
    quit: bool,
    // Labels of the open tab, wrapped. Filled while drawing, because only a
    // draw target knows how wide text is.
    wrapped: BTreeMap<String, Vec<String>>,
}

impl Ui {
    /// Creates a window with the sidebar focused.
    pub fn new(title: impl Into<String>, tabs: Vec<Tab>) -> Self {
        Self {
            title: title.into(),
            tabs,
            labels: Labels::default(),
            theme: None,
            exit_on_plus: true,
            tab: 0,
            focus: None,
            popup: Popup::None,
            scroll: 0,
            keyboard: None,
            quit: false,
            wrapped: BTreeMap::new(),
        }
    }

    /// Makes [`run`](crate::run) return after the current event.
    pub fn quit(&mut self) {
        self.quit = true;
    }

    pub(crate) fn take_quit(&mut self) -> bool {
        core::mem::take(&mut self.quit)
    }

    /// Returns the index of the open tab.
    pub fn current_tab(&self) -> usize {
        self.tab
    }

    /// Opens a tab and moves the focus to the sidebar. Ignores indices that
    /// do not exist.
    pub fn select_tab(&mut self, index: usize) {
        if index < self.tabs.len() {
            self.tab = index;
            self.focus = None;
            self.scroll = 0;
            if let Popup::Dropdown { .. } = self.popup {
                self.popup = Popup::None;
            }
        }
    }

    /// Finds the first item with this id, in any tab.
    pub fn item(&self, id: u32) -> Option<&Item> {
        self.tabs
            .iter()
            .flat_map(|tab| &tab.items)
            .find(|item| item.id() == Some(id))
    }

    /// Finds the first item with this id, in any tab, to change it.
    pub fn item_mut(&mut self, id: u32) -> Option<&mut Item> {
        self.tabs
            .iter_mut()
            .flat_map(|tab| &mut tab.items)
            .find(|item| item.id() == Some(id))
    }

    /// Changes the text of a label or button, the detail of a detail or
    /// picture cell, or the value of an input cell.
    ///
    /// Returns whether there is such an item.
    pub fn set_text(&mut self, id: u32, text: impl Into<String>) -> bool {
        let slot = match self.item_mut(id) {
            Some(Item::Label { text, .. } | Item::Button { text, .. }) => text,
            Some(Item::Detail { detail, .. } | Item::Picture { detail, .. }) => detail,
            Some(Item::Input { value, .. }) => value,
            _ => return false,
        };
        *slot = text.into();
        true
    }

    /// Changes a slider or progress bar, from 0 to 100.
    ///
    /// Returns whether there is such an item.
    pub fn set_value(&mut self, id: u32, new: u8) -> bool {
        match self.item_mut(id) {
            Some(Item::Slider { value, .. } | Item::Progress { value, .. }) => {
                *value = new.min(100);
                true
            }
            _ => false,
        }
    }

    /// Returns the text of the input cell with this id.
    pub fn input_value(&self, id: u32) -> Option<&str> {
        match self.item(id) {
            Some(Item::Input { value, .. }) => Some(value),
            _ => None,
        }
    }

    pub(crate) fn take_keyboard(&mut self) -> Option<&mut Item> {
        let index = self.keyboard.take()?;
        self.tabs.get_mut(self.tab)?.items.get_mut(index)
    }

    /// Opens a dialog on top of everything. It replaces an open popup.
    pub fn show_dialog(&mut self, dialog: Dialog) {
        let lines = dialog.message.lines().map(ToOwned::to_owned).collect();
        self.popup = Popup::Dialog {
            dialog,
            cursor: 0,
            lines,
        };
    }

    /// Closes the open dialog or dropdown without an event.
    pub fn close_popup(&mut self) {
        self.popup = Popup::None;
    }

    /// Returns whether a dialog or dropdown is open.
    pub fn popup_open(&self) -> bool {
        !matches!(self.popup, Popup::None)
    }

    /// Scrolls the content, or an open dropdown, by `delta` pixels.
    pub fn scroll_by(&mut self, delta: i32) {
        self.repair();
        match &mut self.popup {
            Popup::None => {
                self.scroll = self.scroll.saturating_add(delta);
                self.clamp_scroll();
            }
            Popup::Dropdown {
                item,
                cursor,
                first,
                drag,
            } => {
                let Some(Item::Selector { options, .. }) =
                    self.tabs.get(self.tab).and_then(|tab| tab.items.get(*item))
                else {
                    return;
                };
                let shown = layout::dropdown_rows(options.len());
                *drag += delta;
                let rows = *drag / layout::DROPDOWN_ROW_H;
                *drag %= layout::DROPDOWN_ROW_H;
                *first = first
                    .saturating_add_signed(rows as isize)
                    .min(options.len().saturating_sub(shown));
                *cursor = (*cursor).clamp(*first, (*first + shown).saturating_sub(1).max(*first));
            }
            Popup::Dialog { .. } => {}
        }
    }

    /// Makes the focus, popup and scroll position valid again after the app
    /// has changed the tabs.
    fn repair(&mut self) {
        self.tab = self.tab.min(self.tabs.len().saturating_sub(1));
        let items = self.tabs.get(self.tab).map_or(&[][..], |tab| &tab.items);
        if let Some(focus) = self.focus {
            if !items.get(focus).is_some_and(Item::focusable) {
                let end = focus.min(items.len());
                self.focus = (0..end)
                    .rev()
                    .chain(end..items.len())
                    .find(|&i| items[i].focusable());
            }
        }
        if let Popup::Dropdown {
            item,
            cursor,
            first,
            ..
        } = &mut self.popup
        {
            match items.get(*item) {
                Some(Item::Selector { options, .. }) if !options.is_empty() => {
                    let last = options.len() - 1;
                    *cursor = (*cursor).min(last);
                    *first = (*first).min(options.len() - layout::dropdown_rows(options.len()));
                }
                _ => self.popup = Popup::None,
            }
        }
        self.clamp_scroll();
    }

    fn heights(&self) -> impl Iterator<Item = i32> + '_ {
        let items = self.tabs.get(self.tab).map_or(&[][..], |tab| &tab.items);
        items.iter().map(|item| match item {
            Item::Label { text, .. } => match self.wrapped.get(text) {
                Some(lines) => layout::label_height(lines.len()),
                None => item.height(),
            },
            _ => item.height(),
        })
    }

    fn clamp_scroll(&mut self) {
        self.scroll = self.scroll.clamp(0, layout::max_scroll(self.heights()));
    }

    fn scroll_to(&mut self, index: usize) {
        self.scroll = layout::scroll_for_item(self.heights(), index, self.scroll);
    }

    fn activate(&mut self, index: usize, touch: Option<(i32, i32)>) -> Option<Event> {
        let items = &mut self.tabs.get_mut(self.tab)?.items;
        match items.get_mut(index)? {
            Item::Button { id, .. } | Item::Detail { id, .. } | Item::Picture { id, .. } => {
                Some(Event::Click(*id))
            }
            Item::Toggle { id, on, .. } => {
                *on = !*on;
                Some(Event::Toggle(*id, *on))
            }
            Item::Radio { id, group, .. } => {
                let (id, group) = (*id, *group);
                for (i, item) in items.iter_mut().enumerate() {
                    if let Item::Radio {
                        group: other,
                        selected,
                        ..
                    } = item
                    {
                        if *other == group {
                            *selected = i == index;
                        }
                    }
                }
                Some(Event::Click(id))
            }
            Item::Input { .. } => {
                self.keyboard = Some(index);
                None
            }
            Item::Selector {
                selected, options, ..
            } => {
                let last = options.len().checked_sub(1)?;
                let cursor = (*selected).min(last);
                let first = (cursor + 1).saturating_sub(layout::dropdown_rows(options.len()));
                self.popup = Popup::Dropdown {
                    item: index,
                    cursor,
                    first,
                    drag: 0,
                };
                None
            }
            Item::Slider { id, value, .. } => {
                *value = layout::item_slider_value(touch?.0);
                Some(Event::Slide(*id, *value))
            }
            Item::Custom(widget) => match touch {
                Some((x, y)) => widget.tap(x, y),
                None => widget.key(Key::A),
            },
            _ => None,
        }
    }

    /// Chooses an option of the open dropdown.
    fn choose(&mut self, item: usize, index: usize) -> Option<Event> {
        self.popup = Popup::None;
        match self.tabs.get_mut(self.tab)?.items.get_mut(item)? {
            Item::Selector {
                id,
                options,
                selected,
                ..
            } if index < options.len() => {
                *selected = index;
                Some(Event::Select(*id, index))
            }
            _ => None,
        }
    }

    fn popup_input(&mut self, key: Key) -> Option<Event> {
        match &mut self.popup {
            Popup::None => None,
            Popup::Dropdown {
                item,
                cursor,
                first,
                ..
            } => {
                let options = match self.tabs.get(self.tab).and_then(|tab| tab.items.get(*item)) {
                    Some(Item::Selector { options, .. }) => options.len(),
                    _ => 0,
                };
                match key {
                    Key::Up => *cursor = cursor.saturating_sub(1),
                    Key::Down => *cursor = (*cursor + 1).min(options.saturating_sub(1)),
                    Key::A => {
                        let (item, cursor) = (*item, *cursor);
                        return self.choose(item, cursor);
                    }
                    Key::B => {
                        self.popup = Popup::None;
                        return None;
                    }
                    Key::Left | Key::Right => {}
                }
                let shown = layout::dropdown_rows(options);
                *first = (*first).clamp((*cursor + 1).saturating_sub(shown), *cursor);
                None
            }
            Popup::Dialog { dialog, cursor, .. } => {
                let event = match key {
                    Key::Left => {
                        *cursor = cursor.saturating_sub(1);
                        return None;
                    }
                    Key::Right => {
                        *cursor = (*cursor + 1).min(dialog.buttons.len().saturating_sub(1));
                        return None;
                    }
                    Key::A if !dialog.buttons.is_empty() => Event::DialogButton(dialog.id, *cursor),
                    Key::A | Key::B => Event::DialogClosed(dialog.id),
                    Key::Up | Key::Down => return None,
                };
                self.popup = Popup::None;
                Some(event)
            }
        }
    }

    /// Handles one key press. `B` closes popups and returns to the sidebar.
    pub fn input(&mut self, key: Key) -> Option<Event> {
        self.repair();
        if self.popup_open() {
            return self.popup_input(key);
        }
        let tab_count = self.tabs.len();
        let items = &mut self.tabs.get_mut(self.tab)?.items;
        let next = |from: usize| (from..items.len()).find(|&i| items[i].focusable());
        let Some(focus) = self.focus else {
            match key {
                Key::Up => self.select_tab(self.tab.saturating_sub(1)),
                Key::Down => self.select_tab((self.tab + 1).min(tab_count - 1)),
                Key::A | Key::Right => {
                    self.focus = next(0);
                    match self.focus {
                        Some(index) => self.scroll_to(index),
                        // Nothing to focus, but long text can still scroll.
                        None => self.scroll_by(60),
                    }
                }
                Key::Left | Key::B => self.scroll = 0,
            }
            return None;
        };
        let moved = match key {
            Key::Up => (0..focus).rev().find(|&i| items[i].focusable()),
            Key::Down => next(focus + 1),
            _ => None,
        };
        match (key, &mut items[focus]) {
            (Key::Up | Key::Down, _) => {
                match moved {
                    Some(index) => {
                        self.focus = Some(index);
                        self.scroll_to(index);
                    }
                    None => self.scroll_by(if key == Key::Up { -60 } else { 60 }),
                }
                None
            }
            (Key::A, _) => self.activate(focus, None),
            (Key::B, _) => {
                self.focus = None;
                None
            }
            (Key::Left | Key::Right, Item::Slider { id, value, .. }) => {
                let current = (*value).min(100);
                *value = if key == Key::Left {
                    current.saturating_sub(5)
                } else {
                    (current + 5).min(100)
                };
                Some(Event::Slide(*id, *value))
            }
            (Key::Left | Key::Right, Item::Custom(widget)) if widget.handles_left_right() => {
                widget.key(key)
            }
            (Key::Left, _) => {
                self.focus = None;
                None
            }
            (Key::Right, _) => None,
        }
    }

    /// Returns the index of the item at (x, y) in the open tab.
    ///
    /// Returns `None` while a popup covers the items.
    pub fn item_index_at(&self, x: i32, y: i32) -> Option<usize> {
        if self.popup_open() || !layout::CONTENT.contains(x, y) {
            return None;
        }
        layout::item_rects(self.heights(), self.scroll)
            .find(|(_, rect)| rect.contains(x, y))
            .map(|(i, _)| i)
    }

    /// Returns whether the item at `index` of the open tab is a slider.
    pub fn is_slider(&self, index: usize) -> bool {
        let item = self.tabs.get(self.tab).and_then(|tab| tab.items.get(index));
        matches!(item, Some(Item::Slider { .. }))
    }

    /// Moves a slider of the open tab to the touch coordinate `x`.
    pub fn drag_slider(&mut self, index: usize, x: i32) -> Option<Event> {
        if self.popup_open() || !self.is_slider(index) {
            return None;
        }
        self.activate(index, Some((x, 0)))
    }

    /// Handles a touch tap at (x, y).
    pub fn touch(&mut self, x: i32, y: i32) -> Option<Event> {
        self.repair();
        match &self.popup {
            Popup::None => {}
            Popup::Dropdown { item, first, .. } => {
                let (item, first) = (*item, *first);
                let options = match self.tabs.get(self.tab).and_then(|tab| tab.items.get(item)) {
                    Some(Item::Selector { options, .. }) => options.len(),
                    _ => 0,
                };
                let dropdown = Dropdown::new(options);
                let row = (0..dropdown.shown).find(|&row| dropdown.row(row).contains(x, y));
                if let Some(row) = row {
                    return self.choose(item, first + row);
                }
                if y < dropdown.top {
                    self.popup = Popup::None;
                }
                return None;
            }
            Popup::Dialog { dialog, lines, .. } => {
                let layout = DialogLayout::new(lines.len());
                let count = dialog.buttons.len();
                let button = (0..count).find(|&i| layout.button(i, count).contains(x, y));
                let event = match button {
                    Some(i) => Event::DialogButton(dialog.id, i),
                    None if layout.panel.contains(x, y) && count > 0 => return None,
                    None => Event::DialogClosed(dialog.id),
                };
                self.popup = Popup::None;
                return Some(event);
            }
        }

        if x < layout::SIDEBAR_W {
            let hit = layout::sidebar_rects(&self.tabs, self.tab)
                .find(|(_, rect)| rect.contains(x, y))
                .map(|(i, _)| i);
            if let Some(index) = hit {
                self.select_tab(index);
            }
            return None;
        }
        let index = self.item_index_at(x, y)?;
        let (_, area) = layout::item_rects(self.heights(), self.scroll).nth(index)?;
        if !self.tabs.get(self.tab)?.items.get(index)?.focusable() {
            return None;
        }
        self.focus = Some(index);
        let item = &self.tabs[self.tab].items[index];
        let point = if let Item::Custom(_) = item {
            (x - area.x, y - area.y)
        } else {
            (x, y)
        };
        self.activate(index, Some(point))
    }

    /// Wraps the labels of the open tab and the dialog message.
    fn wrap_text<C: DrawTarget>(&mut self, c: &C) {
        let items = self.tabs.get(self.tab).map_or(&[][..], |tab| &tab.items);
        let text_of = |item: &'_ Item| match item {
            Item::Label { text, .. } => Some(text.clone()),
            _ => None,
        };
        let mut old = core::mem::take(&mut self.wrapped);
        for text in items.iter().filter_map(text_of) {
            let lines = old
                .remove(&text)
                .unwrap_or_else(|| layout::wrap(&text, layout::ITEM_W, |s| c.text_width(s, 20)));
            self.wrapped.insert(text, lines);
        }
        if let Popup::Dialog { dialog, lines, .. } = &mut self.popup {
            *lines = layout::wrap(&dialog.message, layout::DIALOG_TEXT_W, |s| {
                c.text_width(s, 24)
            });
        }
    }

    /// Draws a full frame. `tick` counts frames and drives animations.
    pub fn draw<C: DrawTarget>(&mut self, c: &mut C, th: &Theme, tick: u32) {
        self.wrap_text(c);
        self.repair();
        let screen = layout::SCREEN;
        c.set_clip(screen);
        c.rect(screen, th.background);
        self.draw_bars(c, th);
        self.draw_sidebar(c, th, tick);

        c.set_clip(layout::CONTENT);
        let items = self.tabs.get(self.tab).map_or(&[][..], |tab| &tab.items);
        for (i, a) in layout::item_rects(self.heights(), self.scroll) {
            if !layout::item_visible(a) {
                continue;
            }
            match &items[i] {
                Item::Label { text, .. } => {
                    for (n, line) in self.wrapped.get(text).into_iter().flatten().enumerate() {
                        c.text(line, a.x, layout::label_line_y(a, n), 20, th.text);
                    }
                }
                item => item.draw(c, a, th, &self.labels, self.focus == Some(i), tick),
            }
        }
        c.set_clip(screen);
        self.draw_popup(c, th, tick);
    }

    fn draw_bars<C: DrawTarget>(&self, c: &mut C, th: &Theme) {
        c.text(&fit_text(c, &self.title, 28, 1140), 70, 48, 28, th.text);
        c.rect(Rect::new(30, layout::VIEW_TOP - 1, 1220, 1), th.separator);
        c.rect(Rect::new(30, layout::FOOTER_Y, 1220, 1), th.separator);
        let exit = self.exit_on_plus.then_some(("+", &self.labels.exit));
        let hints = [
            Some(("A", &self.labels.ok)),
            Some(("B", &self.labels.back)),
            exit,
        ];
        let mut x = 1225;
        for (glyph, label) in hints.into_iter().flatten() {
            x -= c.text_width(label, 22);
            c.text(label, x, 684, 22, th.text);
            x -= 38;
            c.round_rect(Rect::new(x, 670, 28, 28), 14, th.text, 255);
            let w = c.text_width(glyph, 18);
            c.text(glyph, x + (28 - w) / 2, 684, 18, th.background);
            x -= 30;
        }
    }

    fn draw_sidebar<C: DrawTarget>(&self, c: &mut C, th: &Theme, tick: u32) {
        let sidebar = Rect::new(0, layout::VIEW_TOP, layout::SIDEBAR_W, layout::VIEW_H - 1);
        c.set_clip(sidebar);
        c.rect(sidebar, th.sidebar_bg);
        for (i, a) in layout::sidebar_rects(&self.tabs, self.tab) {
            let tab = &self.tabs[i];
            if tab.separated {
                c.rect(Rect::new(a.x, a.y - 15, a.w, 1), th.line);
            }
            let open = i == self.tab;
            if open {
                if self.focus.is_none() && !self.popup_open() {
                    c.highlight(a, th.highlight_bg, th.highlight_1, th.highlight_2, tick);
                }
                c.rect(Rect::new(a.x + 8, a.y + 9, 4, 52), th.accent);
            }
            let color = if open { th.accent } else { th.text };
            c.text(
                &fit_text(c, &tab.title, 22, a.w - 34),
                a.x + 24,
                a.y + 35,
                22,
                color,
            );
        }
    }

    fn draw_popup<C: DrawTarget>(&self, c: &mut C, th: &Theme, tick: u32) {
        let screen = layout::SCREEN;
        match &self.popup {
            Popup::None => {}
            Popup::Dropdown {
                item,
                cursor,
                first,
                ..
            } => {
                let item = self.tabs.get(self.tab).and_then(|tab| tab.items.get(*item));
                let Some(Item::Selector { title, options, .. }) = item else {
                    return;
                };
                let dropdown = Dropdown::new(options.len());
                let panel = Rect::new(0, dropdown.top, screen.w, screen.h - dropdown.top);
                c.round_rect(screen, 0, 0, 178);
                c.rect(panel, th.background);
                c.text(
                    &fit_text(c, title, 24, 1140),
                    70,
                    dropdown.top + 35,
                    24,
                    th.text,
                );
                c.rect(Rect::new(30, dropdown.top + 70, 1220, 1), th.separator);
                let visible = options.iter().enumerate().skip(*first).take(dropdown.shown);
                for (row, (i, option)) in visible.enumerate() {
                    let a = dropdown.row(row);
                    if i == *cursor {
                        c.highlight(a, th.highlight_bg, th.highlight_1, th.highlight_2, tick);
                    }
                    c.text(
                        &fit_text(c, option, 20, a.w - 40),
                        a.x + 20,
                        a.y + 30,
                        20,
                        th.text,
                    );
                }
            }
            Popup::Dialog {
                dialog,
                cursor,
                lines,
            } => {
                let layout = DialogLayout::new(lines.len());
                c.round_rect(screen, 0, 0, 178);
                c.round_rect(layout.panel, 5, th.background, 255);
                for (i, line) in lines.iter().enumerate() {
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
                    let label = fit_text(c, label, 20, b.w - 20);
                    let w = c.text_width(&label, 20);
                    c.text(&label, b.x + (b.w - w) / 2, b.y + b.h / 2, 20, th.accent);
                }
            }
        }
    }
}
