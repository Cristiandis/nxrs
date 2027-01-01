//! Colors from borealis `theme.cpp`, as `0xRRGGBB`.

/// The colors of the UI. Set yours in [`Ui::theme`](crate::Ui::theme).
///
/// ```
/// use nxrs_gui::{DARK, Theme, Ui};
///
/// let mut ui = Ui::new("My app", vec![]);
/// ui.theme = Some(Theme { accent: 0xff8800, ..DARK });
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Theme {
    /// Behind everything.
    pub background: u32,
    /// Normal text.
    pub text: u32,
    /// Text of something that is off or empty.
    pub text_disabled: u32,
    /// The open tab and dialog buttons.
    pub accent: u32,
    /// Inside of the focus highlight.
    pub highlight_bg: u32,
    /// First color of the pulsing focus border.
    pub highlight_1: u32,
    /// Second color of the pulsing focus border.
    pub highlight_2: u32,
    /// Lines below the title and above the hints.
    pub separator: u32,
    /// Behind the sidebar.
    pub sidebar_bg: u32,
    /// Lines between items.
    pub line: u32,
    /// The bar next to a header, and the spinner.
    pub header_bar: u32,
    /// Values on the right of an item.
    pub value: u32,
    /// Primary buttons and the filled part of bars.
    pub primary_bg: u32,
    /// Text on a primary button.
    pub primary_text: u32,
    /// Plain buttons.
    pub button_bg: u32,
    /// The empty part of bars.
    pub slider_empty: u32,
}

/// The system's "Basic Black" theme, following borealis.
pub const DARK: Theme = Theme {
    background: 0x2d2d2d,
    text: 0xffffff,
    text_disabled: 0x505050,
    accent: 0x00ffcc,
    highlight_bg: 0x1f2227,
    highlight_1: 0x198ac6,
    highlight_2: 0x89f1f2,
    separator: 0xffffff,
    sidebar_bg: 0x323232,
    line: 0x4e4e4e,
    header_bar: 0xa0a0a0,
    value: 0x58c3a9,
    primary_bg: 0x01ffc9,
    primary_text: 0x342937,
    button_bg: 0x505050,
    slider_empty: 0x8c8c8c,
};

/// The system's "Basic White" theme, following borealis.
pub const LIGHT: Theme = Theme {
    background: 0xebebeb,
    text: 0x2d2d2d,
    text_disabled: 0x8c8c8c,
    accent: 0x314feb,
    highlight_bg: 0xfcfff8,
    highlight_1: 0x0db6d5,
    highlight_2: 0x50efd9,
    separator: 0x2d2d2d,
    sidebar_bg: 0xf0f0f0,
    line: 0xcfcfcf,
    header_bar: 0x7f7f7f,
    value: 0x2b51e2,
    primary_bg: 0x324ff1,
    primary_text: 0xffffff,
    button_bg: 0xffffff,
    slider_empty: 0x8c8c8c,
};
