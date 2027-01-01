//! Software keyboard dialog wrapper from `switch/applets/swkbd.h`.
//!
//! [`Swkbd`] owns a libnx `SwkbdConfig` and closes it in `Drop`. Use
//! [`Swkbd::show`] to run the keyboard applet and read the entered UTF-8 text.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::swkbd::Swkbd;
//!
//! let mut keyboard = Swkbd::new()?;
//! keyboard.set_header(c"Enter a name")?;
//! let mut buffer = [0u8; 64];
//! let text = keyboard.show(&mut buffer)?;
//! # let _ = text;
//! # Ok::<(), nxrs::Error>(())
//! ```

use core::ffi::{CStr, c_char};
use core::mem;
use nxrs_sys as sys;

/// Keyboard layout type.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum SwkbdType {
    /// Normal keyboard.
    Normal,
    /// Number pad.
    NumPad,
    /// QWERTY keyboard.
    Qwerty,
    /// Latin script keyboards.
    Latin,
    /// Simplified Chinese keyboard.
    ZhHans,
    /// Traditional Chinese keyboard.
    ZhHant,
    /// Korean keyboard.
    Korean,
    /// All language keyboards.
    All,
}

impl SwkbdType {
    fn raw(self) -> sys::SwkbdType {
        match self {
            SwkbdType::Normal => sys::SwkbdType_SwkbdType_Normal,
            SwkbdType::NumPad => sys::SwkbdType_SwkbdType_NumPad,
            SwkbdType::Qwerty => sys::SwkbdType_SwkbdType_QWERTY,
            SwkbdType::Latin => sys::SwkbdType_SwkbdType_Latin,
            SwkbdType::ZhHans => sys::SwkbdType_SwkbdType_ZhHans,
            SwkbdType::ZhHant => sys::SwkbdType_SwkbdType_ZhHant,
            SwkbdType::Korean => sys::SwkbdType_SwkbdType_Korean,
            SwkbdType::All => sys::SwkbdType_SwkbdType_All,
        }
    }
}

/// A software keyboard dialog configuration.
///
/// `Drop` calls `swkbdClose`.
#[cfg(feature = "alloc")]
struct AlignedBuffer {
    ptr: *mut u8,
    layout: alloc::alloc::Layout,
}

#[cfg(feature = "alloc")]
impl AlignedBuffer {
    fn new_zeroed(size: usize) -> crate::Result<Self> {
        assert!(
            size > 0 && size % 0x1000 == 0,
            "buffer size must be a non-zero multiple of 0x1000"
        );
        let layout = match alloc::alloc::Layout::from_size_align(size, 0x1000) {
            Ok(layout) => layout,
            Err(_) => return Err(crate::Error::from_raw(1).unwrap()),
        };
        // SAFETY: `layout` has a non-zero size.
        let ptr = unsafe { alloc::alloc::alloc_zeroed(layout) };
        if ptr.is_null() {
            return Err(crate::Error::from_raw(1).unwrap());
        }
        Ok(Self { ptr, layout })
    }
}

#[cfg(feature = "alloc")]
impl Drop for AlignedBuffer {
    fn drop(&mut self) {
        // SAFETY: `self.ptr` was allocated with `self.layout`.
        unsafe { alloc::alloc::dealloc(self.ptr, self.layout) }
    }
}

/// A software keyboard dialog configuration.
///
/// `Drop` calls `swkbdClose`.
pub struct Swkbd {
    raw: sys::SwkbdConfig,
    #[cfg(feature = "alloc")]
    dic_buffer: Option<AlignedBuffer>,
}

impl Swkbd {
    #[cfg(feature = "alloc")]
    fn from_raw(raw: sys::SwkbdConfig) -> Self {
        Self {
            raw,
            dic_buffer: None,
        }
    }

    #[cfg(not(feature = "alloc"))]
    fn from_raw(raw: sys::SwkbdConfig) -> Self {
        Self { raw }
    }

    /// Creates a keyboard configuration with the default preset.
    ///
    /// Calls `swkbdCreate` and `swkbdConfigMakePresetDefault`.
    pub fn new() -> crate::Result<Self> {
        let mut raw: sys::SwkbdConfig = unsafe { mem::zeroed() };
        let res = unsafe { sys::swkbdCreate(&mut raw, 0) };
        crate::result::check(res)?;
        unsafe {
            sys::swkbdConfigMakePresetDefault(&mut raw);
        }
        Ok(Self::from_raw(raw))
    }

    /// Creates a keyboard configuration that can suggest up to `max_words`
    /// words from [`set_dictionary`](Self::set_dictionary).
    ///
    /// Uses the default preset, like [`new`](Self::new).
    ///
    /// # Panics
    ///
    /// Panics if `max_words` is more than 1000.
    pub fn with_dictionary(max_words: usize) -> crate::Result<Self> {
        assert!(
            max_words <= 1000,
            "a keyboard dictionary holds at most 1000 words"
        );
        // SAFETY: zero is a valid value for this plain struct.
        let mut raw: sys::SwkbdConfig = unsafe { mem::zeroed() };
        // SAFETY: `raw` is writable.
        crate::result::check(unsafe { sys::swkbdCreate(&mut raw, max_words as sys::s32) })?;
        // SAFETY: `raw` was created above.
        unsafe { sys::swkbdConfigMakePresetDefault(&mut raw) };
        Ok(Self::from_raw(raw))
    }

    /// Creates a keyboard configuration with the password preset.
    ///
    /// Calls `swkbdCreate` and `swkbdConfigMakePresetPassword`.
    pub fn new_password() -> crate::Result<Self> {
        let mut raw: sys::SwkbdConfig = unsafe { mem::zeroed() };
        let res = unsafe { sys::swkbdCreate(&mut raw, 0) };
        crate::result::check(res)?;
        unsafe {
            sys::swkbdConfigMakePresetPassword(&mut raw);
        }
        Ok(Self::from_raw(raw))
    }

    /// Creates a keyboard configuration with the user name preset.
    ///
    /// Calls `swkbdCreate` and `swkbdConfigMakePresetUserName`.
    pub fn new_user_name() -> crate::Result<Self> {
        let mut raw: sys::SwkbdConfig = unsafe { mem::zeroed() };
        let res = unsafe { sys::swkbdCreate(&mut raw, 0) };
        crate::result::check(res)?;
        unsafe {
            sys::swkbdConfigMakePresetUserName(&mut raw);
        }
        Ok(Self::from_raw(raw))
    }

    /// Creates a keyboard configuration with the download code preset.
    ///
    /// Calls `swkbdCreate` and `swkbdConfigMakePresetDownloadCode`.
    pub fn new_download_code() -> crate::Result<Self> {
        let mut raw: sys::SwkbdConfig = unsafe { mem::zeroed() };
        let res = unsafe { sys::swkbdCreate(&mut raw, 0) };
        crate::result::check(res)?;
        unsafe {
            sys::swkbdConfigMakePresetDownloadCode(&mut raw);
        }
        Ok(Self::from_raw(raw))
    }

    /// Sets the header text.
    pub fn set_header(&mut self, text: &CStr) -> crate::Result<()> {
        // C string.
        unsafe {
            sys::swkbdConfigSetHeaderText(&mut self.raw, text.as_ptr());
        }
        Ok(())
    }

    /// Sets the sub text.
    pub fn set_sub_text(&mut self, text: &CStr) -> crate::Result<()> {
        // C string.
        unsafe {
            sys::swkbdConfigSetSubText(&mut self.raw, text.as_ptr());
        }
        Ok(())
    }

    /// Sets the guide text.
    pub fn set_guide_text(&mut self, text: &CStr) -> crate::Result<()> {
        // C string.
        unsafe {
            sys::swkbdConfigSetGuideText(&mut self.raw, text.as_ptr());
        }
        Ok(())
    }

    /// Sets the initial text.
    pub fn set_initial_text(&mut self, text: &CStr) -> crate::Result<()> {
        // C string.
        unsafe {
            sys::swkbdConfigSetInitialText(&mut self.raw, text.as_ptr());
        }
        Ok(())
    }

    /// Sets the OK button text.
    pub fn set_ok_button_text(&mut self, text: &CStr) {
        // C string.
        unsafe {
            sys::swkbdConfigSetOkButtonText(&mut self.raw, text.as_ptr());
        }
    }

    /// Sets the left optional symbol key.
    pub fn set_left_optional_symbol_key(&mut self, text: &CStr) {
        // C string.
        unsafe {
            sys::swkbdConfigSetLeftOptionalSymbolKey(&mut self.raw, text.as_ptr());
        }
    }

    /// Sets the right optional symbol key.
    pub fn set_right_optional_symbol_key(&mut self, text: &CStr) {
        // C string.
        unsafe {
            sys::swkbdConfigSetRightOptionalSymbolKey(&mut self.raw, text.as_ptr());
        }
    }

    /// Enables or disables the return button for newline input.
    pub fn set_return_button(&mut self, enabled: bool) {
        unsafe {
            sys::nxrs_inline_swkbdConfigSetReturnButtonFlag(&mut self.raw, u16::from(enabled));
        }
    }

    /// Enables or disables dictionary usage.
    pub fn set_dictionary_flag(&mut self, enabled: bool) {
        unsafe {
            sys::nxrs_inline_swkbdConfigSetDicFlag(&mut self.raw, u8::from(enabled));
        }
    }

    /// Sets the initial cursor position.
    pub fn set_initial_cursor_position(&mut self, position: u32) {
        unsafe {
            sys::nxrs_inline_swkbdConfigSetInitialCursorPos(&mut self.raw, position);
        }
    }

    /// Enables or disables background blur.
    pub fn set_blur_background(&mut self, blur: bool) {
        unsafe {
            sys::nxrs_inline_swkbdConfigSetBlurBackground(&mut self.raw, u8::from(blur));
        }
    }

    /// Sets the keyboard layout type.
    pub fn set_type(&mut self, keyboard_type: SwkbdType) {
        unsafe {
            sys::nxrs_inline_swkbdConfigSetType(&mut self.raw, keyboard_type.raw());
        }
    }

    /// Sets the maximum input length.
    pub fn set_max_length(&mut self, len: u32) {
        unsafe {
            sys::nxrs_inline_swkbdConfigSetStringLenMax(&mut self.raw, len);
        }
    }

    /// Sets the minimum input length.
    pub fn set_min_length(&mut self, len: u32) {
        unsafe {
            sys::nxrs_inline_swkbdConfigSetStringLenMin(&mut self.raw, len);
        }
    }

    /// Enables or disables password mode.
    pub fn set_password(&mut self, enabled: bool) {
        unsafe {
            sys::nxrs_inline_swkbdConfigSetPasswordFlag(&mut self.raw, u32::from(enabled));
        }
    }

    /// Shows the keyboard dialog and returns the entered UTF-8 text.
    ///
    /// `out` must not be empty. libnx writes the entered text and a null
    /// terminator into `out`. This method returns the bytes before the first
    /// null byte. Calls `swkbdShow`.
    ///
    /// # Panics
    ///
    /// Panics if `out` is empty.
    pub fn show<'a>(&mut self, out: &'a mut [u8]) -> crate::Result<&'a [u8]> {
        assert!(!out.is_empty(), "keyboard output buffer must not be empty");
        out.fill(0);
        let res =
            unsafe { sys::swkbdShow(&mut self.raw, out.as_mut_ptr().cast::<c_char>(), out.len()) };
        crate::result::check(res)?;
        let end = out.iter().position(|&b| b == 0).unwrap_or(out.len());
        Ok(&out[..end])
    }
}

impl Swkbd {
    /// Copies `words` into the dictionary that the keyboard suggests from.
    ///
    /// Create the keyboard with [`with_dictionary`](Self::with_dictionary)
    /// first; the other constructors leave no room for a dictionary.
    ///
    /// # Panics
    ///
    /// Panics if `words` has more entries than `with_dictionary` was given.
    pub fn set_dictionary(&mut self, words: &[sys::SwkbdDictWord]) {
        assert!(
            words.len() <= self.raw.max_dictwords.max(0) as usize,
            "the keyboard was created without room for this many dictionary words"
        );
        let entries = words.len() as i32;
        unsafe {
            sys::swkbdConfigSetDictionary(&mut self.raw, words.as_ptr(), entries);
        }
    }

    /// Sets the key set disable bitmask.
    ///
    /// Calls libnx's `swkbdConfigSetKeySetDisableBitmask`. The bits match
    /// `SwkbdKeyDisableBitmask_*`.
    pub fn set_key_set_disable_bitmask(&mut self, mask: u32) {
        unsafe {
            sys::nxrs_inline_swkbdConfigSetKeySetDisableBitmask(&mut self.raw, mask);
        }
    }

    /// Sets the text draw type.
    ///
    /// Calls libnx's `swkbdConfigSetTextDrawType`.
    pub fn set_text_draw_type(&mut self, kind: sys::SwkbdTextDrawType) {
        unsafe {
            sys::nxrs_inline_swkbdConfigSetTextDrawType(&mut self.raw, kind);
        }
    }

    /// Sets a text grouping entry.
    ///
    /// Calls libnx's `swkbdConfigSetTextGrouping`.
    pub fn set_text_grouping(&mut self, index: u32, value: u32) {
        unsafe {
            sys::nxrs_inline_swkbdConfigSetTextGrouping(&mut self.raw, index, value);
        }
    }

    /// Sets the applet trigger mode.
    ///
    /// Calls libnx's `swkbdConfigSetTrigger`.
    pub fn set_trigger(&mut self, trigger: u8) {
        unsafe {
            sys::nxrs_inline_swkbdConfigSetTrigger(&mut self.raw, trigger);
        }
    }

    /// Sets the unknown flag byte.
    ///
    /// Calls libnx's `swkbdConfigSetUnkFlag`.
    pub fn set_unk_flag(&mut self, flag: u8) {
        unsafe {
            sys::nxrs_inline_swkbdConfigSetUnkFlag(&mut self.raw, flag);
        }
    }

    /// Checks the text when the user presses OK.
    ///
    /// `check` gets the typed text. Return `Err` with a message to show it
    /// and send the user back to the keyboard. Long messages are cut to fit.
    ///
    /// libnx has no user data pointer for this callback, so `check` must not
    /// capture anything: pass a `fn` item or a closure without captures.
    pub fn set_text_check_callback<F>(&mut self, check: F)
    where
        F: Fn(&CStr) -> Result<(), &'static str> + Copy + 'static,
    {
        unsafe extern "C" fn run<F>(text: *mut c_char, size: usize) -> sys::SwkbdTextCheckResult
        where
            F: Fn(&CStr) -> Result<(), &'static str> + Copy + 'static,
        {
            // SAFETY: `run::<F>` is only registered with a real `F` value.
            let check = unsafe { callback::<F>() };
            // SAFETY: libnx passes its NUL-terminated input text.
            match check(unsafe { CStr::from_ptr(text) }) {
                Ok(()) => sys::SwkbdTextCheckResult_SwkbdTextCheckResult_OK,
                Err(message) => {
                    if size > 0 {
                        let mut len = message.len().min(size - 1);
                        while !message.is_char_boundary(len) {
                            len -= 1;
                        }
                        // SAFETY: `text` has room for `size` bytes and
                        // `len + 1 <= size`.
                        unsafe {
                            core::ptr::copy_nonoverlapping(message.as_ptr(), text.cast(), len);
                            text.add(len).write(0);
                        }
                    }
                    sys::SwkbdTextCheckResult_SwkbdTextCheckResult_Bad
                }
            }
        }
        register(check);
        // SAFETY: `run` matches the callback type and keeps no state.
        unsafe { sys::swkbdConfigSetTextCheckCallback(&mut self.raw, Some(run::<F>)) }
    }

    /// Sets the customized dictionaries from generated entries and a work
    /// buffer size. Calls `swkbdConfigSetCustomizedDictionaries`.
    ///
    /// This allocates an aligned zeroed work buffer of `buffer_size` bytes
    /// and keeps it until the keyboard is dropped.
    ///
    /// # Panics
    ///
    /// Panics if `buffer_size` is not a non-zero multiple of 0x1000 or is
    /// larger than `u32::MAX`.
    #[cfg(feature = "alloc")]
    pub fn set_customized_dictionaries(
        &mut self,
        buffer_size: usize,
        entries: [u64; 0x18],
        total_entries: u16,
    ) -> crate::Result<()> {
        assert!(buffer_size <= u32::MAX as usize, "buffer too large");
        let buffer = AlignedBuffer::new_zeroed(buffer_size)?;
        let dic = sys::SwkbdCustomizedDictionarySet {
            buffer: buffer.ptr.cast(),
            buffer_size: buffer_size as u32,
            entries,
            total_entries,
        };
        let res = unsafe { sys::swkbdConfigSetCustomizedDictionaries(&mut self.raw, &dic) };
        crate::result::check(res)?;
        self.dic_buffer = Some(buffer);
        Ok(())
    }
}

impl Drop for Swkbd {
    fn drop(&mut self) {
        unsafe {
            sys::swkbdClose(&mut self.raw);
        }
    }
}

/// Arguments for an inline keyboard appearance.
pub struct AppearArg {
    raw: sys::SwkbdAppearArg,
}

impl AppearArg {
    /// Creates appearance arguments for keyboard type `type_`.
    pub fn new(type_: sys::SwkbdType) -> Self {
        let mut raw: sys::SwkbdAppearArg = unsafe { mem::zeroed() };
        unsafe { sys::swkbdInlineMakeAppearArg(&mut raw, type_) };
        Self { raw }
    }

    /// Sets the left button text. Calls
    /// `swkbdInlineAppearArgSetLeftButtonText`.
    pub fn set_left_button_text(&mut self, text: &CStr) {
        unsafe { sys::swkbdInlineAppearArgSetLeftButtonText(&mut self.raw, text.as_ptr()) }
    }

    /// Sets the OK button text. Calls
    /// `swkbdInlineAppearArgSetOkButtonText`.
    pub fn set_ok_button_text(&mut self, text: &CStr) {
        unsafe { sys::swkbdInlineAppearArgSetOkButtonText(&mut self.raw, text.as_ptr()) }
    }

    /// Sets the right button text. Calls
    /// `swkbdInlineAppearArgSetRightButtonText`.
    pub fn set_right_button_text(&mut self, text: &CStr) {
        unsafe { sys::swkbdInlineAppearArgSetRightButtonText(&mut self.raw, text.as_ptr()) }
    }

    /// Sets the maximum string length. Calls
    /// `swkbdInlineAppearArgSetStringLenMax`.
    pub fn set_string_len_max(&mut self, len: i32) {
        // SAFETY: `self.raw` is initialized.
        unsafe {
            sys::nxrs_inline_swkbdInlineAppearArgSetStringLenMax(&mut self.raw, len);
        }
    }

    /// Sets the minimum string length. Calls
    /// `swkbdInlineAppearArgSetStringLenMin`.
    pub fn set_string_len_min(&mut self, len: i32) {
        // SAFETY: `self.raw` is initialized.
        unsafe {
            sys::nxrs_inline_swkbdInlineAppearArgSetStringLenMin(&mut self.raw, len);
        }
    }
}

/// An inline software keyboard.
///
/// `Drop` calls `swkbdInlineClose` when the keyboard is still open. Callback
/// setters stay in `nxrs_sys`.
pub struct SwkbdInline {
    raw: sys::SwkbdInline,
    closed: bool,
    #[cfg(feature = "alloc")]
    dic_buffer: Option<AlignedBuffer>,
}

impl SwkbdInline {
    #[cfg(feature = "alloc")]
    fn from_raw(raw: sys::SwkbdInline) -> Self {
        Self {
            raw,
            closed: false,
            dic_buffer: None,
        }
    }

    #[cfg(not(feature = "alloc"))]
    fn from_raw(raw: sys::SwkbdInline) -> Self {
        Self { raw, closed: false }
    }

    /// Creates an inline keyboard.
    pub fn new() -> crate::Result<Self> {
        let mut raw: sys::SwkbdInline = unsafe { mem::zeroed() };
        let res = unsafe { sys::swkbdInlineCreate(&mut raw) };
        crate::result::check(res)?;
        Ok(Self::from_raw(raw))
    }

    /// Closes the inline keyboard. Calls `swkbdInlineClose`.
    ///
    /// `Drop` also closes it if this method was not called.
    pub fn close(&mut self) -> crate::Result<()> {
        if self.closed {
            return Ok(());
        }
        self.closed = true;
        let res = unsafe { sys::swkbdInlineClose(&mut self.raw) };
        crate::result::check(res)
    }

    /// Updates the keyboard and returns its current state. Calls
    /// `swkbdInlineUpdate`.
    pub fn update(&mut self) -> crate::Result<sys::SwkbdState> {
        let mut state: sys::SwkbdState = 0;
        let res = unsafe { sys::swkbdInlineUpdate(&mut self.raw, &mut state) };
        crate::result::check(res)?;
        Ok(state)
    }

    /// Shows the inline keyboard with `arg`. Calls `swkbdInlineAppear`.
    pub fn appear(&mut self, arg: &AppearArg) {
        unsafe { sys::swkbdInlineAppear(&mut self.raw, &arg.raw) }
    }

    /// Shows the inline keyboard with `arg` and trigger `trigger`. Calls
    /// `swkbdInlineAppearEx`.
    pub fn appear_ex(&mut self, arg: &AppearArg, trigger: u8) {
        unsafe { sys::swkbdInlineAppearEx(&mut self.raw, &arg.raw, trigger) }
    }

    /// Hides the inline keyboard. Calls `swkbdInlineDisappear`.
    pub fn disappear(&mut self) {
        unsafe { sys::swkbdInlineDisappear(&mut self.raw) }
    }

    /// Launches the inline keyboard applet. Calls `swkbdInlineLaunch`.
    pub fn launch(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::swkbdInlineLaunch(&mut self.raw) };
        crate::result::check(res)
    }

    /// Launches the inline keyboard for a parent library applet. Calls
    /// `swkbdInlineLaunchForLibraryApplet`.
    ///
    /// libnx does not know what `unknown` means.
    pub fn launch_for_library_applet(&mut self, mode: u8, unknown: u8) -> crate::Result<()> {
        let res = unsafe { sys::swkbdInlineLaunchForLibraryApplet(&mut self.raw, mode, unknown) };
        crate::result::check(res)
    }

    /// Sets the alpha enabled in input mode flag. Calls
    /// `swkbdInlineSetAlphaEnabledInInputMode`.
    pub fn set_alpha_enabled_in_input_mode(&mut self, flag: bool) {
        unsafe { sys::swkbdInlineSetAlphaEnabledInInputMode(&mut self.raw, flag) }
    }

    /// Sets the backspace flag. Calls `swkbdInlineSetBackspaceFlag`.
    pub fn set_backspace_flag(&mut self, flag: bool) {
        unsafe { sys::swkbdInlineSetBackspaceFlag(&mut self.raw, flag) }
    }

    /// Sets the cursor position. Calls `swkbdInlineSetCursorPos`.
    pub fn set_cursor_pos(&mut self, pos: i32) {
        unsafe { sys::swkbdInlineSetCursorPos(&mut self.raw, pos) }
    }

    /// Sets the directional button assign flag. Calls
    /// `swkbdInlineSetDirectionalButtonAssignFlag`.
    pub fn set_directional_button_assign_flag(&mut self, flag: bool) {
        unsafe { sys::swkbdInlineSetDirectionalButtonAssignFlag(&mut self.raw, flag) }
    }

    /// Sets the footer background alpha. Calls `swkbdInlineSetFooterBgAlpha`.
    pub fn set_footer_bg_alpha(&mut self, alpha: f32) {
        unsafe { sys::swkbdInlineSetFooterBgAlpha(&mut self.raw, alpha) }
    }

    /// Sets the footer scalable flag. Calls `swkbdInlineSetFooterScalable`.
    pub fn set_footer_scalable(&mut self, flag: bool) {
        unsafe { sys::swkbdInlineSetFooterScalable(&mut self.raw, flag) }
    }

    /// Sets the hardware keyboard flag. Calls
    /// `swkbdInlineSetHardwareKeyboardFlag`.
    pub fn set_hardware_keyboard_flag(&mut self, flag: bool) {
        unsafe { sys::swkbdInlineSetHardwareKeyboardFlag(&mut self.raw, flag) }
    }

    /// Sets the input mode fade type. Calls
    /// `swkbdInlineSetInputModeFadeType`.
    pub fn set_input_mode_fade_type(&mut self, type_: u8) {
        unsafe { sys::swkbdInlineSetInputModeFadeType(&mut self.raw, type_) }
    }

    /// Sets the input text. Calls `swkbdInlineSetInputText`.
    pub fn set_input_text(&mut self, text: &CStr) {
        unsafe { sys::swkbdInlineSetInputText(&mut self.raw, text.as_ptr()) }
    }

    /// Sets the keytop as floating flag. Calls
    /// `swkbdInlineSetKeytopAsFloating`.
    pub fn set_keytop_as_floating(&mut self, flag: bool) {
        unsafe { sys::swkbdInlineSetKeytopAsFloating(&mut self.raw, flag) }
    }

    /// Sets the keytop background alpha. Calls `swkbdInlineSetKeytopBgAlpha`.
    pub fn set_keytop_bg_alpha(&mut self, alpha: f32) {
        unsafe { sys::swkbdInlineSetKeytopBgAlpha(&mut self.raw, alpha) }
    }

    /// Sets the keytop scale. Calls `swkbdInlineSetKeytopScale`.
    pub fn set_keytop_scale(&mut self, scale: f32) {
        unsafe { sys::swkbdInlineSetKeytopScale(&mut self.raw, scale) }
    }

    /// Sets the keytop translation. Calls `swkbdInlineSetKeytopTranslate`.
    pub fn set_keytop_translate(&mut self, x: f32, y: f32) {
        unsafe { sys::swkbdInlineSetKeytopTranslate(&mut self.raw, x, y) }
    }

    /// Sets an SE group flag. Calls `swkbdInlineSetSeGroup`.
    pub fn set_se_group(&mut self, se_group: u8, flag: bool) {
        unsafe { sys::swkbdInlineSetSeGroup(&mut self.raw, se_group, flag) }
    }

    /// Sets the touch flag. Calls `swkbdInlineSetTouchFlag`.
    pub fn set_touch_flag(&mut self, flag: bool) {
        unsafe { sys::swkbdInlineSetTouchFlag(&mut self.raw, flag) }
    }

    /// Sets user words. Calls `swkbdInlineSetUserWordInfo`.
    ///
    /// # Panics
    ///
    /// Panics if `words.len()` is greater than `i32::MAX`.
    pub fn set_user_word_info(&mut self, words: &[sys::SwkbdDictWord]) -> crate::Result<()> {
        assert!(words.len() <= i32::MAX as usize, "too many words");
        let ptr = if words.is_empty() {
            core::ptr::null()
        } else {
            words.as_ptr()
        };
        let res =
            unsafe { sys::swkbdInlineSetUserWordInfo(&mut self.raw, ptr, words.len() as i32) };
        crate::result::check(res)
    }

    /// Unsets user words. Calls `swkbdInlineUnsetUserWordInfo`.
    pub fn unset_user_word_info(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::swkbdInlineUnsetUserWordInfo(&mut self.raw) };
        crate::result::check(res)
    }

    /// Sets the UTF-8 mode flag. Calls `swkbdInlineSetUtf8Mode`.
    pub fn set_utf8_mode(&mut self, flag: bool) {
        unsafe { sys::swkbdInlineSetUtf8Mode(&mut self.raw, flag) }
    }

    /// Sets the volume. Calls `swkbdInlineSetVolume`.
    pub fn set_volume(&mut self, volume: f32) {
        unsafe { sys::swkbdInlineSetVolume(&mut self.raw, volume) }
    }

    /// Unsets the customize dictionary. Calls `swkbdInlineUnsetCustomizeDic`.
    pub fn unset_customize_dic(&mut self) {
        unsafe { sys::swkbdInlineUnsetCustomizeDic(&mut self.raw) }
    }

    /// Unsets the customized dictionaries. Calls
    /// `swkbdInlineUnsetCustomizedDictionaries`.
    pub fn unset_customized_dictionaries(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::swkbdInlineUnsetCustomizedDictionaries(&mut self.raw) };
        crate::result::check(res)
    }

    /// Returns the maximum height. Calls `swkbdInlineGetMaxHeight`.
    pub fn max_height(&mut self) -> i32 {
        unsafe { sys::swkbdInlineGetMaxHeight(&mut self.raw) }
    }

    /// Returns the miniaturized height. Calls
    /// `swkbdInlineGetMiniaturizedHeight`.
    pub fn miniaturized_height(&mut self) -> i32 {
        unsafe { sys::swkbdInlineGetMiniaturizedHeight(&mut self.raw) }
    }

    /// Returns the window size as width and height. Calls libnx's `swkbdInlineGetWindowSize`.
    pub fn window_size() -> (i32, i32) {
        let mut width = 0i32;
        let mut height = 0i32;
        // SAFETY: both out pointers are writable.
        unsafe { sys::nxrs_inline_swkbdInlineGetWindowSize(&mut width, &mut height) };
        (width, height)
    }

    /// Returns the image memory requirement as size and alignment. Calls
    /// `swkbdInlineGetImageMemoryRequirement`.
    pub fn image_memory_requirement() -> crate::Result<(u64, u64)> {
        let mut size = 0u64;
        let mut alignment = 0u64;
        // SAFETY: both out pointers are writable.
        let res = unsafe { sys::swkbdInlineGetImageMemoryRequirement(&mut size, &mut alignment) };
        crate::result::check(res)?;
        Ok((size, alignment))
    }

    /// Returns the touch rectangles and a count. Calls
    /// `swkbdInlineGetTouchRectangles`.
    pub fn touch_rectangles(&mut self) -> (i32, sys::SwkbdRect, sys::SwkbdRect) {
        let mut keytop: sys::SwkbdRect = unsafe { mem::zeroed() };
        let mut footer: sys::SwkbdRect = unsafe { mem::zeroed() };
        let count =
            unsafe { sys::swkbdInlineGetTouchRectangles(&mut self.raw, &mut keytop, &mut footer) };
        (count, keytop, footer)
    }

    /// Returns `true` when the touch point is used by the keyboard. Calls
    /// `swkbdInlineIsUsedTouchPointByKeyboard`.
    pub fn is_used_touch_point_by_keyboard(&mut self, x: i32, y: i32) -> bool {
        unsafe { sys::swkbdInlineIsUsedTouchPointByKeyboard(&mut self.raw, x, y) }
    }

    // Every setter below takes a callback that captures nothing, because libnx
    // passes no user data pointer. Callbacks run inside `update`.

    /// Runs `f` when the keyboard has started.
    ///
    /// `f` must not capture anything. Calls `swkbdInlineSetFinishedInitializeCallback`.
    pub fn set_finished_initialize_callback<F: Fn() + Copy + 'static>(&mut self, f: F) {
        unsafe extern "C" fn run<F: Fn() + Copy + 'static>() {
            // SAFETY: `run::<F>` is only registered with a real `F` value.
            (unsafe { callback::<F>() })()
        }
        register(f);
        // SAFETY: `run` matches the callback type and keeps no state.
        unsafe { sys::swkbdInlineSetFinishedInitializeCallback(&mut self.raw, Some(run::<F>)) }
    }

    /// Runs `f` when the user cancels.
    ///
    /// `f` must not capture anything. Calls `swkbdInlineSetDecidedCancelCallback`.
    pub fn set_decided_cancel_callback<F: Fn() + Copy + 'static>(&mut self, f: F) {
        unsafe extern "C" fn run<F: Fn() + Copy + 'static>() {
            // SAFETY: `run::<F>` is only registered with a real `F` value.
            (unsafe { callback::<F>() })()
        }
        register(f);
        // SAFETY: `run` matches the callback type and keeps no state.
        unsafe { sys::swkbdInlineSetDecidedCancelCallback(&mut self.raw, Some(run::<F>)) }
    }

    /// Runs `f` when the user word info is released.
    ///
    /// `f` must not capture anything. Calls `swkbdInlineSetReleasedUserWordInfoCallback`.
    pub fn set_released_user_word_info_callback<F: Fn() + Copy + 'static>(&mut self, f: F) {
        unsafe extern "C" fn run<F: Fn() + Copy + 'static>() {
            // SAFETY: `run::<F>` is only registered with a real `F` value.
            (unsafe { callback::<F>() })()
        }
        register(f);
        // SAFETY: `run` matches the callback type and keeps no state.
        unsafe { sys::swkbdInlineSetReleasedUserWordInfoCallback(&mut self.raw, Some(run::<F>)) }
    }

    /// Runs `f` with the current text when the text changes.
    ///
    /// `f` must not capture anything. Calls `swkbdInlineSetChangedStringCallback`.
    pub fn set_changed_string_callback<F>(&mut self, f: F)
    where
        F: Fn(&CStr, &sys::SwkbdChangedStringArg) + Copy + 'static,
    {
        unsafe extern "C" fn run<F>(text: *const c_char, arg: *mut sys::SwkbdChangedStringArg)
        where
            F: Fn(&CStr, &sys::SwkbdChangedStringArg) + Copy + 'static,
        {
            // SAFETY: `run::<F>` is only registered with a real `F` value, and
            // libnx passes a NUL-terminated string and a valid argument.
            unsafe { callback::<F>()(CStr::from_ptr(text), &*arg) }
        }
        register(f);
        // SAFETY: `run` matches the callback type and keeps no state.
        unsafe { sys::swkbdInlineSetChangedStringCallback(&mut self.raw, Some(run::<F>)) }
    }

    /// Runs `f` with the current text when the text changes (8.0.0+).
    ///
    /// `f` must not capture anything. Calls `swkbdInlineSetChangedStringV2Callback`.
    pub fn set_changed_string_v2_callback<F>(&mut self, f: F)
    where
        F: Fn(&CStr, &sys::SwkbdChangedStringArg, bool) + Copy + 'static,
    {
        unsafe extern "C" fn run<F>(
            text: *const c_char,
            arg: *mut sys::SwkbdChangedStringArg,
            flag: bool,
        ) where
            F: Fn(&CStr, &sys::SwkbdChangedStringArg, bool) + Copy + 'static,
        {
            // SAFETY: `run::<F>` is only registered with a real `F` value, and
            // libnx passes a NUL-terminated string and a valid argument.
            unsafe { callback::<F>()(CStr::from_ptr(text), &*arg, flag) }
        }
        register(f);
        // SAFETY: `run` matches the callback type and keeps no state.
        unsafe { sys::swkbdInlineSetChangedStringV2Callback(&mut self.raw, Some(run::<F>)) }
    }

    /// Runs `f` with the current text when the cursor moves.
    ///
    /// `f` must not capture anything. Calls `swkbdInlineSetMovedCursorCallback`.
    pub fn set_moved_cursor_callback<F>(&mut self, f: F)
    where
        F: Fn(&CStr, &sys::SwkbdMovedCursorArg) + Copy + 'static,
    {
        unsafe extern "C" fn run<F>(text: *const c_char, arg: *mut sys::SwkbdMovedCursorArg)
        where
            F: Fn(&CStr, &sys::SwkbdMovedCursorArg) + Copy + 'static,
        {
            // SAFETY: `run::<F>` is only registered with a real `F` value, and
            // libnx passes a NUL-terminated string and a valid argument.
            unsafe { callback::<F>()(CStr::from_ptr(text), &*arg) }
        }
        register(f);
        // SAFETY: `run` matches the callback type and keeps no state.
        unsafe { sys::swkbdInlineSetMovedCursorCallback(&mut self.raw, Some(run::<F>)) }
    }

    /// Runs `f` with the current text when the cursor moves (8.0.0+).
    ///
    /// `f` must not capture anything. Calls `swkbdInlineSetMovedCursorV2Callback`.
    pub fn set_moved_cursor_v2_callback<F>(&mut self, f: F)
    where
        F: Fn(&CStr, &sys::SwkbdMovedCursorArg, bool) + Copy + 'static,
    {
        unsafe extern "C" fn run<F>(
            text: *const c_char,
            arg: *mut sys::SwkbdMovedCursorArg,
            flag: bool,
        ) where
            F: Fn(&CStr, &sys::SwkbdMovedCursorArg, bool) + Copy + 'static,
        {
            // SAFETY: `run::<F>` is only registered with a real `F` value, and
            // libnx passes a NUL-terminated string and a valid argument.
            unsafe { callback::<F>()(CStr::from_ptr(text), &*arg, flag) }
        }
        register(f);
        // SAFETY: `run` matches the callback type and keeps no state.
        unsafe { sys::swkbdInlineSetMovedCursorV2Callback(&mut self.raw, Some(run::<F>)) }
    }

    /// Runs `f` with the current text when the selected tab changes.
    ///
    /// `f` must not capture anything. Calls `swkbdInlineSetMovedTabCallback`.
    pub fn set_moved_tab_callback<F>(&mut self, f: F)
    where
        F: Fn(&CStr, &sys::SwkbdMovedTabArg) + Copy + 'static,
    {
        unsafe extern "C" fn run<F>(text: *const c_char, arg: *mut sys::SwkbdMovedTabArg)
        where
            F: Fn(&CStr, &sys::SwkbdMovedTabArg) + Copy + 'static,
        {
            // SAFETY: `run::<F>` is only registered with a real `F` value, and
            // libnx passes a NUL-terminated string and a valid argument.
            unsafe { callback::<F>()(CStr::from_ptr(text), &*arg) }
        }
        register(f);
        // SAFETY: `run` matches the callback type and keeps no state.
        unsafe { sys::swkbdInlineSetMovedTabCallback(&mut self.raw, Some(run::<F>)) }
    }

    /// Runs `f` with the current text when the user submits the text.
    ///
    /// `f` must not capture anything. Calls `swkbdInlineSetDecidedEnterCallback`.
    pub fn set_decided_enter_callback<F>(&mut self, f: F)
    where
        F: Fn(&CStr, &sys::SwkbdDecidedEnterArg) + Copy + 'static,
    {
        unsafe extern "C" fn run<F>(text: *const c_char, arg: *mut sys::SwkbdDecidedEnterArg)
        where
            F: Fn(&CStr, &sys::SwkbdDecidedEnterArg) + Copy + 'static,
        {
            // SAFETY: `run::<F>` is only registered with a real `F` value, and
            // libnx passes a NUL-terminated string and a valid argument.
            unsafe { callback::<F>()(CStr::from_ptr(text), &*arg) }
        }
        register(f);
        // SAFETY: `run` matches the callback type and keeps no state.
        unsafe { sys::swkbdInlineSetDecidedEnterCallback(&mut self.raw, Some(run::<F>)) }
    }

    /// Sets the customize dictionary buffer and info. Calls
    /// `swkbdInlineSetCustomizeDic`.
    ///
    /// This allocates an aligned zeroed buffer of `buffer_size` bytes and
    /// keeps it until the keyboard is dropped.
    ///
    /// # Panics
    ///
    /// Panics if `buffer_size` is not a non-zero multiple of 0x1000.
    #[cfg(feature = "alloc")]
    pub fn set_customize_dic(
        &mut self,
        buffer_size: usize,
        info: &mut sys::SwkbdCustomizeDicInfo,
    ) -> crate::Result<()> {
        let buffer = AlignedBuffer::new_zeroed(buffer_size)?;
        let res = unsafe {
            sys::swkbdInlineSetCustomizeDic(
                &mut self.raw,
                buffer.ptr.cast(),
                buffer.layout.size(),
                info,
            )
        };
        crate::result::check(res)?;
        self.dic_buffer = Some(buffer);
        Ok(())
    }

    /// Sets the customized dictionaries from generated entries and a work
    /// buffer size. Calls `swkbdInlineSetCustomizedDictionaries`.
    ///
    /// This allocates an aligned zeroed buffer of `buffer_size` bytes and
    /// keeps it until the keyboard is dropped.
    ///
    /// # Panics
    ///
    /// Panics if `buffer_size` is not a non-zero multiple of 0x1000 or is
    /// larger than `u32::MAX`.
    #[cfg(feature = "alloc")]
    pub fn set_customized_dictionaries(
        &mut self,
        buffer_size: usize,
        entries: [u64; 0x18],
        total_entries: u16,
    ) -> crate::Result<()> {
        assert!(buffer_size <= u32::MAX as usize, "buffer too large");
        let buffer = AlignedBuffer::new_zeroed(buffer_size)?;
        let dic = sys::SwkbdCustomizedDictionarySet {
            buffer: buffer.ptr.cast(),
            buffer_size: buffer_size as u32,
            entries,
            total_entries,
        };
        let res = unsafe { sys::swkbdInlineSetCustomizedDictionaries(&mut self.raw, &dic) };
        crate::result::check(res)?;
        self.dic_buffer = Some(buffer);
        Ok(())
    }

    /// Gets the keyboard image into `buffer`.
    ///
    /// Calls `swkbdInlineGetImageMemoryRequirement` and then
    /// `swkbdInlineGetImage`. The buffer must have the size and alignment
    /// reported by [`SwkbdInline::image_memory_requirement`].
    ///
    /// # Panics
    ///
    /// Panics if `buffer` is smaller than the requirement or is not aligned
    /// to the requirement.
    pub fn get_image(&mut self, buffer: &mut [u8]) -> crate::Result<bool> {
        let (size, alignment) = Self::image_memory_requirement()?;
        assert!(buffer.len() as u64 >= size, "image buffer too small");
        assert!(alignment != 0, "invalid image alignment");
        assert!(
            (buffer.as_mut_ptr() as usize) % (alignment as usize) == 0,
            "image buffer is not aligned"
        );
        let mut available = false;
        let res = unsafe {
            sys::swkbdInlineGetImage(
                &mut self.raw,
                buffer.as_mut_ptr().cast(),
                size,
                &mut available,
            )
        };
        crate::result::check(res)?;
        Ok(available)
    }
}

impl Drop for SwkbdInline {
    fn drop(&mut self) {
        if !self.closed {
            // SAFETY: `self.raw` is still an open inline keyboard.
            unsafe {
                sys::swkbdInlineClose(&mut self.raw);
            }
            self.closed = true;
        }
    }
}

/// Checks at compile time that a callback captures nothing.
fn register<F: Copy + 'static>(_: F) {
    const {
        assert!(
            mem::size_of::<F>() == 0,
            "the callback must not capture anything"
        )
    };
}

/// Recreates a callback that was passed to [`register`].
///
/// # Safety
///
/// A value of type `F` must have been passed to [`register`].
unsafe fn callback<F: Copy + 'static>() -> F {
    const { assert!(mem::size_of::<F>() == 0) };
    // SAFETY: `F` has no bytes, and `F: Copy` with an existing value means
    // another copy may be made.
    unsafe { core::ptr::NonNull::<F>::dangling().read() }
}
