//! Colors from borealis `theme.cpp`, as `0xRRGGBB`.

/// The palette used by every view.
#[derive(Clone, Copy)]
#[allow(missing_docs)]
pub struct Theme {
    pub background: u32,
    pub text: u32,
    pub text_disabled: u32,
    pub accent: u32,
    pub highlight_bg: u32,
    pub highlight_1: u32,
    pub highlight_2: u32,
    pub separator: u32,
    pub sidebar_bg: u32,
    pub line: u32,
    pub header_bar: u32,
    pub value: u32,
    pub primary_bg: u32,
    pub primary_text: u32,
    pub button_bg: u32,
    pub slider_empty: u32,
}

/// Basic Black / Basic White, following borealis.
pub const DARK: Theme = Theme {
    background: 0x2d2d2d, text: 0xffffff, text_disabled: 0x505050, accent: 0x00ffcc,
    highlight_bg: 0x1f2227, highlight_1: 0x198ac6, highlight_2: 0x89f1f2,
    separator: 0xffffff, sidebar_bg: 0x323232, line: 0x4e4e4e, header_bar: 0xa0a0a0,
    value: 0x58c3a9, primary_bg: 0x01ffc9, primary_text: 0x342937, button_bg: 0x505050,
    slider_empty: 0x8c8c8c,
};

/// Light variant.
pub const LIGHT: Theme = Theme {
    background: 0xebebeb, text: 0x2d2d2d, text_disabled: 0x8c8c8c, accent: 0x314feb,
    highlight_bg: 0xfcfff8, highlight_1: 0x0db6d5, highlight_2: 0x50efd9,
    separator: 0x2d2d2d, sidebar_bg: 0xf0f0f0, line: 0xcfcfcf, header_bar: 0x7f7f7f,
    value: 0x2b51e2, primary_bg: 0x324ff1, primary_text: 0xffffff, button_bg: 0xffffff,
    slider_empty: 0x8c8c8c,
};
