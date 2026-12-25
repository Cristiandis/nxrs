//! Controller input through the libnx pad API.
//!
//! This module wraps the simple Npad input API from `switch/runtime/pad.h`.
//! Create a [`Pad`], call [`Pad::update`] once per frame, and then read
//! buttons and analog sticks. The value keeps its own `PadState` in normal
//! Rust memory, so it needs no cleanup when it is dropped.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::applet;
//! use nxrs::pad::{Buttons, Pad};
//!
//! let mut pad = Pad::new_default();
//!
//! while applet::main_loop() {
//!     pad.update();
//!
//!     if pad.pressed_down(Buttons::PLUS) {
//!         break;
//!     }
//!     if pad.pressed(Buttons::A) {
//!         // The A button is held.
//!     }
//! }
//! ```
//!
//! # Behavior
//!
//! - The pad API reads input that libnx's `hid` service tracks. It does not
//!   require separate service initialization in application code.
//! - Read buttons and sticks only after calling [`Pad::update`]. Before the
//!   first update, all buttons are released and both sticks report zero.
//! - "Down" means newly pressed since the previous update. "Up" means newly
//!   released since the previous update.
//! - The pad API returns no libnx result codes in these functions, so the
//!   methods in this module do not return `Result`.

use core::mem;
use core::ops::{BitAnd, BitOr};
use nxrs_sys as sys;

/// A bitmask of Npad buttons.
///
/// Each bit matches the `HidNpadButton` bitmask from libnx. Use the named
/// constants to check buttons, and combine them with `|` or [`Buttons::union`].
///
/// # Examples
///
/// ```
/// use nxrs::pad::Buttons;
///
/// let combo = Buttons::A | Buttons::B;
/// assert!(combo.contains(Buttons::A));
/// assert!(combo.contains(Buttons::B));
/// assert!(!combo.contains(Buttons::PLUS));
/// assert!(Buttons::NONE.is_empty());
/// ```
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct Buttons(u64);

impl Buttons {
    /// No buttons pressed.
    pub const NONE: Self = Self(0);

    /// The A button (right face button).
    pub const A: Self = Self(sys::HidNpadButton_HidNpadButton_A as u64);

    /// The B button (bottom face button).
    pub const B: Self = Self(sys::HidNpadButton_HidNpadButton_B as u64);

    /// The X button (top face button).
    pub const X: Self = Self(sys::HidNpadButton_HidNpadButton_X as u64);

    /// The Y button (left face button).
    pub const Y: Self = Self(sys::HidNpadButton_HidNpadButton_Y as u64);

    /// The left stick click button.
    pub const STICK_L: Self = Self(sys::HidNpadButton_HidNpadButton_StickL as u64);

    /// The right stick click button.
    pub const STICK_R: Self = Self(sys::HidNpadButton_HidNpadButton_StickR as u64);

    /// The L shoulder button.
    pub const L: Self = Self(sys::HidNpadButton_HidNpadButton_L as u64);

    /// The R shoulder button.
    pub const R: Self = Self(sys::HidNpadButton_HidNpadButton_R as u64);

    /// The ZL trigger button.
    pub const ZL: Self = Self(sys::HidNpadButton_HidNpadButton_ZL as u64);

    /// The ZR trigger button.
    pub const ZR: Self = Self(sys::HidNpadButton_HidNpadButton_ZR as u64);

    /// The plus button.
    pub const PLUS: Self = Self(sys::HidNpadButton_HidNpadButton_Plus as u64);

    /// The minus button.
    pub const MINUS: Self = Self(sys::HidNpadButton_HidNpadButton_Minus as u64);

    /// The left D-pad button.
    pub const LEFT: Self = Self(sys::HidNpadButton_HidNpadButton_Left as u64);

    /// The up D-pad button.
    pub const UP: Self = Self(sys::HidNpadButton_HidNpadButton_Up as u64);

    /// The right D-pad button.
    pub const RIGHT: Self = Self(sys::HidNpadButton_HidNpadButton_Right as u64);

    /// The down D-pad button.
    pub const DOWN: Self = Self(sys::HidNpadButton_HidNpadButton_Down as u64);

    /// Left on the left stick.
    pub const STICK_L_LEFT: Self = Self(sys::HidNpadButton_HidNpadButton_StickLLeft as u64);

    /// Up on the left stick.
    pub const STICK_L_UP: Self = Self(sys::HidNpadButton_HidNpadButton_StickLUp as u64);

    /// Right on the left stick.
    pub const STICK_L_RIGHT: Self = Self(sys::HidNpadButton_HidNpadButton_StickLRight as u64);

    /// Down on the left stick.
    pub const STICK_L_DOWN: Self = Self(sys::HidNpadButton_HidNpadButton_StickLDown as u64);

    /// Creates a button mask from raw `HidNpadButton` bits.
    ///
    /// All bits are kept, including bits that the named constants do not
    /// cover.
    ///
    /// # Examples
    ///
    /// ```
    /// use nxrs::pad::Buttons;
    ///
    /// let mask = Buttons::from_bits(Buttons::A.bits() | Buttons::B.bits());
    /// assert_eq!(mask, Buttons::A | Buttons::B);
    /// ```
    pub const fn from_bits(bits: u64) -> Self {
        Self(bits)
    }

    /// Returns the raw `HidNpadButton` bitmask.
    pub const fn bits(self) -> u64 {
        self.0
    }

    /// Returns `true` when no button bits are set.
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// Returns `true` when every bit in `other` is set in `self`.
    ///
    /// For a single button constant, this checks if that button is part of
    /// the mask. For a combined mask, all buttons in the mask must be set.
    /// Use [`Buttons::intersects`] to check for any common button.
    pub const fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }

    /// Returns `true` when `self` and `other` share at least one set bit.
    pub const fn intersects(self, other: Self) -> bool {
        self.0 & other.0 != 0
    }

    /// Returns the union of two masks.
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    /// Returns the intersection of two masks.
    pub const fn intersection(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }
}

impl BitOr for Buttons {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        self.union(rhs)
    }
}

impl BitAnd for Buttons {
    type Output = Self;

    fn bitand(self, rhs: Self) -> Self::Output {
        self.intersection(rhs)
    }
}

/// Identifies one of the two analog sticks.
///
/// # Examples
///
/// ```
/// use nxrs::pad::StickIndex;
///
/// let stick = StickIndex::Left;
/// ```
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum StickIndex {
    /// The left analog stick.
    Left,
    /// The right analog stick.
    Right,
}

impl StickIndex {
    const fn raw_index(self) -> u32 {
        match self {
            StickIndex::Left => 0,
            StickIndex::Right => 1,
        }
    }
}

/// The position of an analog stick.
///
/// Both axes are signed and normally range from about `-32767` to `32767`.
/// `0, 0` is the center. The axes use the raw libnx values, with no
/// deadzone or calibration applied.
///
/// # Examples
///
/// ```
/// use nxrs::pad::Stick;
///
/// let centered = Stick::default();
/// assert_eq!((centered.x, centered.y), (0, 0));
/// ```
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct Stick {
    /// The horizontal axis. Negative is left, positive is right.
    pub x: i32,
    /// The vertical axis. Negative is up, positive is down.
    pub y: i32,
}

/// Controller input state for one or more controllers.
///
/// `Pad` owns a libnx `PadState`. Create it once with [`Pad::new_default`],
/// [`Pad::new_any`], or [`Pad::with_mask`], then call [`Pad::update`] before
/// each frame's reads. No cleanup is needed on drop.
///
/// # Examples
///
/// ```rust,ignore
/// use nxrs::pad::{Buttons, Pad, StickIndex};
///
/// let mut pad = Pad::new_default();
/// pad.update();
///
/// if pad.pressed_down(Buttons::PLUS) {
///     // Exit the loop.
/// }
/// let left = pad.stick(StickIndex::Left);
/// ```
pub struct Pad {
    state: sys::PadState,
}

impl Pad {
    /// Creates a pad that reads player 1 and the handheld controls.
    ///
    /// Calls `padInitializeDefault`, which selects `HidNpadIdType_No1`
    /// and `HidNpadIdType_Handheld`. Use it for a single player application
    /// that works with a Pro Controller in docked mode and handheld mode.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// use nxrs::pad::Pad;
    ///
    /// let mut pad = Pad::new_default();
    /// pad.update();
    /// ```
    pub fn new_default() -> Self {
        // SAFETY: `PadState` is a C plain-data struct. All-zero bytes are a
        // valid initial value, and `padInitializeDefault` fills the fields it
        // needs without reading the old contents.
        let mut state: sys::PadState = unsafe { mem::zeroed() };

        // SAFETY: `state` is a valid, writable `PadState`. The wrapper calls
        // libnx's `padInitializeDefault`.
        configure_input();
        unsafe {
            sys::nxrs_pad_initialize_default(&mut state);
        }

        Pad { state }
    }

    /// Creates a pad that reads every controller input source.
    ///
    /// Calls `padInitializeAny`, which uses `PAD_ANY_ID_MASK`. Use it
    /// when any connected controller should control the application.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// use nxrs::pad::Pad;
    ///
    /// let mut pad = Pad::new_any();
    /// pad.update();
    /// ```
    pub fn new_any() -> Self {
        // SAFETY: `PadState` is a C plain-data struct. All-zero bytes are a
        // valid initial value, and `padInitializeAny` fills its fields without
        // reading the old contents.
        let mut state: sys::PadState = unsafe { mem::zeroed() };

        // SAFETY: `state` is a valid, writable `PadState`. The wrapper calls
        // libnx's `padInitializeAny`.
        configure_input();
        unsafe {
            sys::nxrs_pad_initialize_any(&mut state);
        }

        Pad { state }
    }

    /// Creates a pad from a raw controller id bitmask.
    ///
    /// Bit `n` selects controller id `n` (`HidNpadIdType`). For example, bit
    /// 0 selects player 1, bit 1 selects player 2, and bit 0x20 selects the
    /// handheld controls. `nxrs_sys::PAD_ANY_ID_MASK` selects all sources.
    ///
    /// The mask is stored in a `u8` inside libnx, so bits above bit 7 are
    /// truncated by libnx. Use the named constructors when you only need
    /// players 1 and handheld or all sources.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// use nxrs::pad::Pad;
    ///
    /// // Read player 1 (bit 0) and player 2 (bit 1).
    /// let mut pad = Pad::with_mask((1 << 0) | (1 << 1));
    /// pad.update();
    /// ```
    pub fn with_mask(mask: u64) -> Self {
        // SAFETY: `PadState` is a C plain-data struct. All-zero bytes are a
        // valid initial value, and `padInitializeWithMask` fills its fields
        // without reading the old contents.
        let mut state: sys::PadState = unsafe { mem::zeroed() };

        // SAFETY: `state` is a valid, writable `PadState`. The mask is passed
        // through to libnx unchanged.
        unsafe {
            sys::padInitializeWithMask(&mut state, mask);
        }

        Pad { state }
    }

    /// Reads the current controller state.
    ///
    /// Call this once per frame before reading buttons or sticks. It calls
    /// `padUpdate`, which polls the controllers selected at construction and
    /// updates both the current state and the previous state used for "down"
    /// and "up" checks.
    ///
    /// Reading before the first `update` is safe: all buttons read as
    /// released and both sticks read as zero.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// use nxrs::pad::Pad;
    ///
    /// let mut pad = Pad::new_default();
    /// pad.update();
    /// ```
    pub fn update(&mut self) {
        // valid for writes by `padUpdate`.
        unsafe {
            sys::padUpdate(&mut self.state);
        }
    }

    /// Returns the buttons that are currently held.
    ///
    /// Call [`update`](Pad::update) first to refresh the state.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// use nxrs::pad::{Buttons, Pad};
    ///
    /// let mut pad = Pad::new_default();
    /// pad.update();
    /// let held = pad.buttons();
    /// let a_is_held = held.contains(Buttons::A);
    /// ```
    pub fn buttons(&self) -> Buttons {
        // wrapper calls libnx's `padGetButtons`,
        // which only reads the struct.
        let bits = unsafe { sys::nxrs_pad_get_buttons(&self.state) };
        Buttons(bits as u64)
    }

    /// Returns the buttons that were pressed since the last update.
    ///
    /// Call [`update`](Pad::update) first. A button appears here for one
    /// update cycle after it goes from released to pressed.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// use nxrs::pad::{Buttons, Pad};
    ///
    /// let mut pad = Pad::new_default();
    /// pad.update();
    /// if pad.buttons_down().contains(Buttons::A) {
    ///     // The A button was just pressed.
    /// }
    /// ```
    pub fn buttons_down(&self) -> Buttons {
        // wrapper calls libnx's `padGetButtonsDown`,
        // which only reads the struct.
        let bits = unsafe { sys::nxrs_pad_get_buttons_down(&self.state) };
        Buttons(bits as u64)
    }

    /// Returns the buttons that were released since the last update.
    ///
    /// Call [`update`](Pad::update) first. A button appears here for one
    /// update cycle after it goes from pressed to released.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// use nxrs::pad::{Buttons, Pad};
    ///
    /// let mut pad = Pad::new_default();
    /// pad.update();
    /// if pad.buttons_up().contains(Buttons::A) {
    ///     // The A button was just released.
    /// }
    /// ```
    pub fn buttons_up(&self) -> Buttons {
        // wrapper calls libnx's `padGetButtonsUp`,
        // which only reads the struct.
        let bits = unsafe { sys::nxrs_pad_get_buttons_up(&self.state) };
        Buttons(bits as u64)
    }

    /// Returns `true` when `button` is currently held.
    ///
    /// This is a shortcut for `self.buttons().contains(button)`. Call
    /// [`update`](Pad::update) first.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// use nxrs::pad::{Buttons, Pad};
    ///
    /// let mut pad = Pad::new_default();
    /// pad.update();
    /// if pad.pressed(Buttons::A) {
    ///     // ...
    /// }
    /// ```
    pub fn pressed(&self, button: Buttons) -> bool {
        self.buttons().contains(button)
    }

    /// Returns `true` when `button` was pressed since the last update.
    ///
    /// This is a shortcut for `self.buttons_down().contains(button)`. Call
    /// [`update`](Pad::update) first.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// use nxrs::pad::{Buttons, Pad};
    ///
    /// let mut pad = Pad::new_default();
    /// pad.update();
    /// if pad.pressed_down(Buttons::PLUS) {
    ///     // Exit.
    /// }
    /// ```
    pub fn pressed_down(&self, button: Buttons) -> bool {
        self.buttons_down().contains(button)
    }

    /// Returns `true` when `button` was released since the last update.
    ///
    /// This is a shortcut for `self.buttons_up().contains(button)`. Call
    /// [`update`](Pad::update) first.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// use nxrs::pad::{Buttons, Pad};
    ///
    /// let mut pad = Pad::new_default();
    /// pad.update();
    /// if pad.pressed_up(Buttons::A) {
    ///     // ...
    /// }
    /// ```
    pub fn pressed_up(&self, button: Buttons) -> bool {
        self.buttons_up().contains(button)
    }

    /// Returns the position of an analog stick.
    ///
    /// `stick` selects the left or right stick. Call [`update`](Pad::update)
    /// first. The returned values are raw libnx axis values with no deadzone.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// use nxrs::pad::{Pad, StickIndex};
    ///
    /// let mut pad = Pad::new_default();
    /// pad.update();
    /// let left = pad.stick(StickIndex::Left);
    /// let right = pad.stick(StickIndex::Right);
    /// ```
    pub fn stick(&self, stick: StickIndex) -> Stick {
        // wrapper calls `padGetStickPos` only for index 0 or 1, which are the
        // two valid stick indices and match the two entries in `sticks`.
        let raw = unsafe { sys::nxrs_pad_get_stick_pos(&self.state, stick.raw_index()) };
        Stick {
            x: raw.x as i32,
            y: raw.y as i32,
        }
    }

    /// Returns `true` when the pad has at least one active input source.
    ///
    /// Calls `padIsConnected` through a C wrapper. Call
    /// [`update`](Pad::update) first for current data.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// use nxrs::pad::Pad;
    ///
    /// let mut pad = Pad::new_default();
    /// pad.update();
    /// if !pad.is_connected() {
    ///     // No selected controller is active.
    /// }
    /// ```
    pub fn is_connected(&self) -> bool {
        // wrapper calls libnx's `padIsConnected`,
        // which only reads the struct.
        unsafe { sys::nxrs_pad_is_connected(&self.state) }
    }

    /// Returns `true` when the handheld controls are an active input source.
    ///
    /// Calls `padIsHandheld` through a C wrapper. It is only meaningful
    /// after [`update`](Pad::update), and only when the handheld id was part
    /// of the selected inputs.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// use nxrs::pad::Pad;
    ///
    /// let mut pad = Pad::new_default();
    /// pad.update();
    /// if pad.is_handheld() {
    ///     // Handheld controls are active.
    /// }
    /// ```
    pub fn is_handheld(&self) -> bool {
        // wrapper calls libnx's `padIsHandheld`,
        // which only reads the struct.
        unsafe { sys::nxrs_pad_is_handheld(&self.state) }
    }

    /// Returns `true` when the selected controller id is active.
    ///
    /// `id` is a raw `HidNpadIdType` value, for example `0` for player 1 or
    /// `0x20` for the handheld controls. Call [`update`](Pad::update) first.
    ///
    /// This function does not return an error. It does not panic for any
    /// `id` value; libnx treats an out-of-range id as inactive.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// use nxrs::pad::Pad;
    ///
    /// let mut pad = Pad::new_default();
    /// pad.update();
    /// let player_one_active = pad.is_npad_active(0);
    /// let handheld_active = pad.is_npad_active(0x20);
    /// ```
    pub fn is_npad_active(&self, id: u32) -> bool {
        // passed as the `HidNpadIdType` C unsigned integer type. The wrapper
        // calls libnx's `padIsNpadActive`, which
        // only reads the struct.
        unsafe { sys::nxrs_pad_is_npad_active(&self.state, id as sys::HidNpadIdType) }
    }

    /// Returns the bitmask of controller styles that are active.
    ///
    /// The bits match `HidNpadStyleTag` from libnx. For example, bit 0 is a
    /// full Pro Controller and bit 1 is handheld Joy-Con. Call
    /// [`update`](Pad::update) first.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// use nxrs::pad::Pad;
    ///
    /// let mut pad = Pad::new_default();
    /// pad.update();
    /// let styles = pad.style_set();
    /// ```
    pub fn style_set(&self) -> u32 {
        // wrapper calls libnx's `padGetStyleSet`,
        // which only reads the struct.
        unsafe { sys::nxrs_pad_get_style_set(&self.state) }
    }

    /// Returns the pad attributes bitmask. Call [`update`](Pad::update) first.
    ///
    /// The bits match `HidNpadAttribute` from libnx.
    pub fn attributes(&self) -> u32 {
        // inline function only reads it.
        unsafe { sys::nxrs_inline_padGetAttributes(&self.state) }
    }

    /// Returns the raw position of GameCube trigger `index`.
    ///
    /// Calls libnx's `padGetGcTriggerPos`. Call
    /// [`update`](Pad::update) first.
    pub fn gc_trigger(&self, index: u32) -> u32 {
        // inline function only reads it.
        unsafe { sys::nxrs_inline_padGetGcTriggerPos(&self.state, index) }
    }
}

impl Default for Pad {
    /// Creates a pad with [`Pad::new_default`].
    fn default() -> Self {
        Self::new_default()
    }
}

// Without this, libnx does not set up the controllers and every read is empty.
fn configure_input() {
    // SAFETY: one player and the standard style set are valid arguments.
    unsafe { sys::padConfigureInput(1, sys::HidNpadStyleTag_HidNpadStyleSet_NpadStandard) };
}

/// Auto-repeat helper for held buttons.
///
/// A repeater turns a held button mask into a delayed, then repeating, button
/// mask. Call [`update`](PadRepeater::update) once per frame with a [`Pad`],
/// then read [`buttons`](PadRepeater::buttons). The value keeps its own
/// `PadRepeater` data and needs no cleanup.
///
/// # Examples
///
/// ```rust,ignore
/// use nxrs::pad::{Pad, PadRepeater};
///
/// let mut pad = Pad::new_default();
/// let mut repeater = PadRepeater::new(30, 5);
/// loop {
///     pad.update();
///     repeater.update(&pad);
///     let repeated = repeater.buttons();
///     if repeated.contains(nxrs::pad::Buttons::DOWN) {
///         // Move the selection down.
///     }
/// }
/// ```
pub struct PadRepeater {
    raw: sys::PadRepeater,
}

impl PadRepeater {
    /// Creates a repeater with `delay` frames before the first repeat and
    /// `repeat` frames between later repeats.
    ///
    /// Calls libnx's `padRepeaterInitialize`.
    pub fn new(delay: u16, repeat: u16) -> Self {
        let mut raw: sys::PadRepeater = unsafe { mem::zeroed() };
        unsafe { sys::nxrs_inline_padRepeaterInitialize(&mut raw, delay, repeat) };
        Self { raw }
    }

    /// Advances the repeater by one frame with the buttons held by `pad`.
    ///
    /// Calls `padRepeaterUpdate` with the current buttons of `pad`.
    pub fn update(&mut self, pad: &Pad) {
        let held = pad.buttons().bits();
        // SAFETY: `self.raw` was initialized by `padRepeaterInitialize`.
        unsafe { sys::padRepeaterUpdate(&mut self.raw, held) };
    }

    /// Returns the buttons reported by the repeater for this frame.
    ///
    /// Calls libnx's `padRepeaterGetButtons`.
    /// Call [`update`](PadRepeater::update) first.
    pub fn buttons(&self) -> Buttons {
        // SAFETY: `self.raw` was initialized by `padRepeaterInitialize` and
        // the inline function only reads it.
        Buttons(unsafe { sys::nxrs_inline_padRepeaterGetButtons(&self.raw) } as u64)
    }
}
