//! Human input device service wrappers from `switch/services/hid.h`.
//!
//! libnx initializes the `hid` service during startup, so these wrappers do
//! not open or close the global service. The touch screen, mouse, and keyboard
//! APIs need one setup call before use; the small handle types in this module
//! do that setup in their constructors.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::hid::{NpadId, Npad};
//!
//! let pad = Npad::new();
//! let style = pad.style_set(NpadId::PLAYER_1);
//! let mut touches = [Default::default(); 8];
//! let count = nxrs::hid::TouchScreen::new().states(&mut touches);
//! # let _ = (style, count);
//! ```

use crate::guard::Guard;
use core::mem;
use nxrs_sys as sys;

static HIDSYS_OPEN: Guard = Guard::new();

/// An exclusive guard for the global `hidsys` service.
pub struct HidSys {
    _private: (),
}

impl HidSys {
    /// Initializes the `hidsys` service.
    ///
    /// Returns `None` when another [`HidSys`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !HIDSYS_OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only `hidsys` guard.
        let res = unsafe { sys::hidsysInitialize() };
        if let Err(err) = crate::result::check(res) {
            HIDSYS_OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Sends a keyboard lock key event.
    pub fn send_keyboard_lock_key_event(&self, events: u32) -> crate::Result<()> {
        // SAFETY: `events` is a plain bitmask.
        let res = unsafe { sys::hidsysSendKeyboardLockKeyEvent(events) };
        crate::result::check(res)
    }

    /// Activates the home button.
    pub fn activate_home_button(&self) -> crate::Result<()> {
        let res = unsafe { sys::hidsysActivateHomeButton() };
        crate::result::check(res)
    }

    /// Activates the sleep button.
    pub fn activate_sleep_button(&self) -> crate::Result<()> {
        let res = unsafe { sys::hidsysActivateSleepButton() };
        crate::result::check(res)
    }

    /// Activates the capture button.
    pub fn activate_capture_button(&self) -> crate::Result<()> {
        let res = unsafe { sys::hidsysActivateCaptureButton() };
        crate::result::check(res)
    }

    /// Applies the Npad system common policy.
    pub fn apply_npad_system_common_policy(&self) -> crate::Result<()> {
        let res = unsafe { sys::hidsysApplyNpadSystemCommonPolicy() };
        crate::result::check(res)
    }

    /// Returns the last active Npad id.
    pub fn last_active_npad(&self) -> crate::Result<u32> {
        let mut out = 0u32;
        let res = unsafe { sys::hidsysGetLastActiveNpad(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns the supported Npad style set of the caller applet.
    pub fn supported_npad_style_set_of_caller_applet(&self) -> crate::Result<u32> {
        let mut out = 0u32;
        let res = unsafe { sys::hidsysGetSupportedNpadStyleSetOfCallerApplet(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns the interface type for `id`.
    pub fn npad_interface_type(&self, id: NpadId) -> crate::Result<u8> {
        let mut out = 0u8;
        let res = unsafe { sys::hidsysGetNpadInterfaceType(id.0, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns the left and right interface types for `id`.
    pub fn npad_left_right_interface_type(&self, id: NpadId) -> crate::Result<(u8, u8)> {
        let mut out0 = 0u8;
        let mut out1 = 0u8;
        let res = unsafe { sys::hidsysGetNpadLeftRightInterfaceType(id.0, &mut out0, &mut out1) };
        crate::result::check(res)?;
        Ok((out0, out1))
    }

    /// Returns whether the controller has a battery.
    pub fn has_battery(&self, id: NpadId) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::hidsysHasBattery(id.0, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns whether the left and right controllers have batteries.
    pub fn has_left_right_battery(&self, id: NpadId) -> crate::Result<(bool, bool)> {
        let mut out0 = false;
        let mut out1 = false;
        let res = unsafe { sys::hidsysHasLeftRightBattery(id.0, &mut out0, &mut out1) };
        crate::result::check(res)?;
        Ok((out0, out1))
    }

    /// Lists unique pad ids for the controller `id`.
    pub fn unique_pads_from_npad(
        &self,
        id: NpadId,
        out: &mut [sys::HidsysUniquePadId],
    ) -> crate::Result<usize> {
        let count = out.len().min(i32::MAX as usize) as sys::s32;
        let mut total: sys::s32 = 0;
        let res =
            unsafe { sys::hidsysGetUniquePadsFromNpad(id.0, out.as_mut_ptr(), count, &mut total) };
        crate::result::check(res)?;
        Ok(total.max(0) as usize)
    }

    /// Controls whether the applet can receive input.
    pub fn enable_applet_to_get_input(&self, enable: bool) -> crate::Result<()> {
        let res = unsafe { sys::hidsysEnableAppletToGetInput(enable) };
        crate::result::check(res)
    }

    /// Enables handheld HIDs.
    pub fn enable_handheld_hids(&self) -> crate::Result<()> {
        let res = unsafe { sys::hidsysEnableHandheldHids() };
        crate::result::check(res)
    }

    /// Disables handheld HIDs.
    pub fn disable_handheld_hids(&self) -> crate::Result<()> {
        let res = unsafe { sys::hidsysDisableHandheldHids() };
        crate::result::check(res)
    }

    /// Enables or disables the Joy-Con rail.
    pub fn set_joycon_rail_enabled(&self, enable: bool) -> crate::Result<()> {
        let res = unsafe { sys::hidsysSetJoyConRailEnabled(enable) };
        crate::result::check(res)
    }

    /// Returns whether the Joy-Con rail is enabled.
    pub fn is_joycon_rail_enabled(&self) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::hidsysIsJoyConRailEnabled(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns whether handheld HIDs are enabled.
    pub fn is_handheld_hids_enabled(&self) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::hidsysIsHandheldHidsEnabled(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns whether Joy-Con controllers are attached on all rails.
    pub fn is_joycon_attached_on_all_rail(&self) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::hidsysIsJoyConAttachedOnAllRail(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns whether an inverted controller is connected on a rail.
    pub fn is_inverted_controller_connected_on_rail(&self) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::hidsysIsInvertedControllerConnectedOnRail(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Lists all unique pad ids.
    pub fn unique_pad_ids(&self, out: &mut [sys::HidsysUniquePadId]) -> crate::Result<usize> {
        let count = out.len().min(i32::MAX as usize) as sys::s32;
        let mut total: sys::s32 = 0;
        let res = unsafe { sys::hidsysGetUniquePadIds(out.as_mut_ptr(), count, &mut total) };
        crate::result::check(res)?;
        Ok(total.max(0) as usize)
    }

    /// Returns the Bluetooth address for `unique_pad_id`.
    pub fn unique_pad_bluetooth_address(
        &self,
        unique_pad_id: sys::HidsysUniquePadId,
    ) -> crate::Result<sys::BtdrvAddress> {
        let mut out: sys::BtdrvAddress = unsafe { mem::zeroed() };
        let res = unsafe { sys::hidsysGetUniquePadBluetoothAddress(unique_pad_id, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Disconnects the unique pad.
    pub fn disconnect_unique_pad(
        &self,
        unique_pad_id: sys::HidsysUniquePadId,
    ) -> crate::Result<()> {
        let res = unsafe { sys::hidsysDisconnectUniquePad(unique_pad_id) };
        crate::result::check(res)
    }

    /// Returns the type of the unique pad.
    pub fn unique_pad_type(
        &self,
        unique_pad_id: sys::HidsysUniquePadId,
    ) -> crate::Result<sys::HidsysUniquePadType> {
        let mut out: sys::HidsysUniquePadType = 0;
        let res = unsafe { sys::hidsysGetUniquePadType(unique_pad_id, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns the interface of the unique pad.
    pub fn unique_pad_interface(
        &self,
        unique_pad_id: sys::HidsysUniquePadId,
    ) -> crate::Result<sys::HidNpadInterfaceType> {
        let mut out: sys::HidNpadInterfaceType = 0;
        let res = unsafe { sys::hidsysGetUniquePadInterface(unique_pad_id, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns the serial number of the unique pad.
    pub fn unique_pad_serial_number(
        &self,
        unique_pad_id: sys::HidsysUniquePadId,
    ) -> crate::Result<sys::HidsysUniquePadSerialNumber> {
        let mut out: sys::HidsysUniquePadSerialNumber = unsafe { mem::zeroed() };
        let res = unsafe { sys::hidsysGetUniquePadSerialNumber(unique_pad_id, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns the controller number of the unique pad.
    pub fn unique_pad_controller_number(
        &self,
        unique_pad_id: sys::HidsysUniquePadId,
    ) -> crate::Result<u64> {
        let mut out = 0u64;
        let res = unsafe { sys::hidsysGetUniquePadControllerNumber(unique_pad_id, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Sets the notification LED pattern for the unique pad.
    pub fn set_notification_led_pattern(
        &self,
        pattern: &sys::HidsysNotificationLedPattern,
        unique_pad_id: sys::HidsysUniquePadId,
    ) -> crate::Result<()> {
        let res = unsafe { sys::hidsysSetNotificationLedPattern(pattern, unique_pad_id) };
        crate::result::check(res)
    }

    /// Sets the notification LED pattern with a timeout.
    pub fn set_notification_led_pattern_with_timeout(
        &self,
        pattern: &sys::HidsysNotificationLedPattern,
        unique_pad_id: sys::HidsysUniquePadId,
        timeout: u64,
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::hidsysSetNotificationLedPatternWithTimeout(pattern, unique_pad_id, timeout)
        };
        crate::result::check(res)
    }

    /// Returns whether USB full key control is enabled.
    pub fn is_usb_full_key_controller_enabled(&self) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::hidsysIsUsbFullKeyControllerEnabled(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Enables or disables USB full key control.
    pub fn enable_usb_full_key_controller(&self, flag: bool) -> crate::Result<()> {
        let res = unsafe { sys::hidsysEnableUsbFullKeyController(flag) };
        crate::result::check(res)
    }

    /// Returns whether the unique pad is connected by USB.
    pub fn is_usb_connected(&self, unique_pad_id: sys::HidsysUniquePadId) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::hidsysIsUsbConnected(unique_pad_id, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns the default touch screen configuration.
    pub fn touch_screen_default_configuration(
        &self,
    ) -> crate::Result<sys::HidTouchScreenConfigurationForNx> {
        let mut out: sys::HidTouchScreenConfigurationForNx = unsafe { mem::zeroed() };
        let res = unsafe { sys::hidsysGetTouchScreenDefaultConfiguration(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns whether the unique pad needs a firmware update notification.
    pub fn is_firmware_update_needed_for_notification(
        &self,
        unique_pad_id: sys::HidsysUniquePadId,
    ) -> crate::Result<bool> {
        let mut out = false;
        let res =
            unsafe { sys::hidsysIsFirmwareUpdateNeededForNotification(unique_pad_id, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }
}

impl Drop for HidSys {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `hidsys` service.
        unsafe {
            sys::hidsysExit();
        }
        HIDSYS_OPEN.release();
    }
}

/// An Npad controller id.
///
/// The constants match `HidNpadIdType` from libnx.
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct NpadId(u32);

impl NpadId {
    /// Player 1.
    pub const PLAYER_1: Self = Self(sys::HidNpadIdType_HidNpadIdType_No1);
    /// Player 2.
    pub const PLAYER_2: Self = Self(sys::HidNpadIdType_HidNpadIdType_No2);
    /// Player 3.
    pub const PLAYER_3: Self = Self(sys::HidNpadIdType_HidNpadIdType_No3);
    /// Player 4.
    pub const PLAYER_4: Self = Self(sys::HidNpadIdType_HidNpadIdType_No4);
    /// Player 5.
    pub const PLAYER_5: Self = Self(sys::HidNpadIdType_HidNpadIdType_No5);
    /// Player 6.
    pub const PLAYER_6: Self = Self(sys::HidNpadIdType_HidNpadIdType_No6);
    /// Player 7.
    pub const PLAYER_7: Self = Self(sys::HidNpadIdType_HidNpadIdType_No7);
    /// Player 8.
    pub const PLAYER_8: Self = Self(sys::HidNpadIdType_HidNpadIdType_No8);
    /// Other controller id.
    pub const OTHER: Self = Self(sys::HidNpadIdType_HidNpadIdType_Other);
    /// Handheld controls.
    pub const HANDHELD: Self = Self(sys::HidNpadIdType_HidNpadIdType_Handheld);

    /// Returns the raw `HidNpadIdType` value.
    pub const fn raw(self) -> u32 {
        self.0
    }
}

/// A handle for the initialized Npad input API.
///
/// Creating this value calls `hidInitializeNpad`. It needs no cleanup.
pub struct Npad {
    _private: (),
}

impl Npad {
    /// Initializes the Npad input API.
    pub fn new() -> Self {
        // SAFETY: `hidInitializeNpad` takes no pointers and sets up global
        // hid Npad state. Repeated calls are accepted by libnx.
        unsafe {
            sys::hidInitializeNpad();
        }
        Self { _private: () }
    }

    /// Returns the style set for controller `id`.
    ///
    /// Calls `hidGetNpadStyleSet`. The bits match `HidNpadStyleTag`.
    pub fn style_set(&self, id: NpadId) -> u32 {
        unsafe { sys::hidGetNpadStyleSet(id.raw()) }
    }

    /// Returns the style sets that libnx reports as supported.
    pub fn supported_style_set(&self) -> crate::Result<u32> {
        let mut style_set = 0u32;
        let res = unsafe { sys::hidGetSupportedNpadStyleSet(&mut style_set) };
        crate::result::check(res)?;
        Ok(style_set)
    }

    /// Sets the supported Npad style set.
    pub fn set_supported_style_set(&self, style_set: u32) -> crate::Result<()> {
        // SAFETY: the style set is a plain bitmask passed to libnx.
        let res = unsafe { sys::hidSetSupportedNpadStyleSet(style_set) };
        crate::result::check(res)
    }
}

impl Default for Npad {
    /// Initializes the Npad input API with [`Npad::new`].
    fn default() -> Self {
        Self::new()
    }
}

/// A handle for the touch screen state API.
///
/// Creating this value calls `hidInitializeTouchScreen`.
pub struct TouchScreen {
    _private: (),
}

impl TouchScreen {
    /// Initializes the touch screen API.
    pub fn new() -> Self {
        // SAFETY: `hidInitializeTouchScreen` takes no pointers and sets up
        // the shared touch screen state.
        unsafe {
            sys::hidInitializeTouchScreen();
        }
        Self { _private: () }
    }

    /// Reads the current touch screen entries into `out`.
    ///
    /// Calls `hidGetTouchScreenStates` with the length of `out`. Returns
    /// the total entry count reported by libnx. libnx writes at most
    /// `out.len()` entries.
    pub fn states(&self, out: &mut [sys::HidTouchScreenState]) -> usize {
        // SAFETY: `out` is a writable slice and libnx is told its length.
        unsafe { sys::hidGetTouchScreenStates(out.as_mut_ptr(), out.len()) }
    }

    /// Returns the first active touch point, if any.
    pub fn first_touch(&self) -> Option<TouchPoint> {
        let mut state: sys::HidTouchScreenState = unsafe { mem::zeroed() };
        self.states(core::slice::from_mut(&mut state));
        if state.count <= 0 {
            return None;
        }
        let touch = state.touches[0];
        Some(TouchPoint {
            x: touch.x as i32,
            y: touch.y as i32,
        })
    }
}

/// A touch point in screen pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TouchPoint {
    /// Horizontal position.
    pub x: i32,
    /// Vertical position.
    pub y: i32,
}

impl Default for TouchScreen {
    /// Initializes the touch screen API with [`TouchScreen::new`].
    fn default() -> Self {
        Self::new()
    }
}

/// A handle for the mouse state API.
///
/// Creating this value calls `hidInitializeMouse`.
pub struct Mouse {
    _private: (),
}

impl Mouse {
    /// Initializes the mouse API.
    pub fn new() -> Self {
        // SAFETY: `hidInitializeMouse` takes no pointers and sets up the
        // shared mouse state.
        unsafe {
            sys::hidInitializeMouse();
        }
        Self { _private: () }
    }

    /// Reads the current mouse entries into `out`.
    ///
    /// Calls `hidGetMouseStates` with the length of `out`. Returns the
    /// total entry count reported by libnx.
    pub fn states(&self, out: &mut [sys::HidMouseState]) -> usize {
        // SAFETY: `out` is a writable slice and libnx is told its length.
        unsafe { sys::hidGetMouseStates(out.as_mut_ptr(), out.len()) }
    }
}

impl Default for Mouse {
    /// Initializes the mouse API with [`Mouse::new`].
    fn default() -> Self {
        Self::new()
    }
}

/// A handle for the keyboard state API.
///
/// Creating this value calls `hidInitializeKeyboard`.
pub struct Keyboard {
    _private: (),
}

impl Keyboard {
    /// Initializes the keyboard API.
    pub fn new() -> Self {
        // SAFETY: `hidInitializeKeyboard` takes no pointers and sets up the
        // shared keyboard state.
        unsafe {
            sys::hidInitializeKeyboard();
        }
        Self { _private: () }
    }

    /// Reads the current keyboard entries into `out`.
    ///
    /// Calls `hidGetKeyboardStates` with the length of `out`. Returns
    /// the total entry count reported by libnx.
    pub fn states(&self, out: &mut [sys::HidKeyboardState]) -> usize {
        // SAFETY: `out` is a writable slice and libnx is told its length.
        unsafe { sys::hidGetKeyboardStates(out.as_mut_ptr(), out.len()) }
    }
}

/// Returns `true` when `key` is held in `state`.
///
/// Calls libnx's `hidKeyboardStateGetKey`. Use
/// it on a state filled by [`Keyboard::states`].
///
/// # Examples
///
/// ```rust,ignore
/// use nxrs::hid::{self, Keyboard};
///
/// let keyboard = Keyboard::new();
/// let mut states = [unsafe { core::mem::zeroed() }; 4];
/// let count = keyboard.states(&mut states);
/// if count > 0 {
///     let a = hid::keyboard_state_get_key(
///         &states[0],
///         nxrs_sys::HidKeyboardKey_HidKeyboardKey_A,
///     );
///     let _ = a;
/// }
/// ```
pub fn keyboard_state_get_key(state: &sys::HidKeyboardState, key: sys::HidKeyboardKey) -> bool {
    // SAFETY: `state` is a valid keyboard state and `key` is a key value.
    unsafe { sys::nxrs_inline_hidKeyboardStateGetKey(state, key) }
}

impl Default for Keyboard {
    /// Initializes the keyboard API with [`Keyboard::new`].
    fn default() -> Self {
        Self::new()
    }
}

impl Npad {
    /// Returns the Joy-Con assignment mode for `id`.
    pub fn joy_assignment(&self, id: NpadId) -> sys::HidNpadJoyAssignmentMode {
        unsafe { sys::hidGetNpadJoyAssignment(id.raw()) }
    }

    /// Returns the main controller color for `id`.
    pub fn controller_color_single(
        &self,
        id: NpadId,
    ) -> crate::Result<sys::HidNpadControllerColor> {
        let mut color: sys::HidNpadControllerColor = unsafe { mem::zeroed() };
        let res = unsafe { sys::hidGetNpadControllerColorSingle(id.raw(), &mut color) };
        crate::result::check(res)?;
        Ok(color)
    }

    /// Returns the left and right controller colors for `id`.
    pub fn controller_color_split(
        &self,
        id: NpadId,
    ) -> crate::Result<(sys::HidNpadControllerColor, sys::HidNpadControllerColor)> {
        let mut left: sys::HidNpadControllerColor = unsafe { mem::zeroed() };
        let mut right: sys::HidNpadControllerColor = unsafe { mem::zeroed() };
        let res = unsafe { sys::hidGetNpadControllerColorSplit(id.raw(), &mut left, &mut right) };
        crate::result::check(res)?;
        Ok((left, right))
    }

    /// Returns the device type bitmask for `id`.
    pub fn device_type(&self, id: NpadId) -> u32 {
        unsafe { sys::hidGetNpadDeviceType(id.raw()) }
    }

    /// Returns the system properties for `id`.
    pub fn system_properties(&self, id: NpadId) -> sys::HidNpadSystemProperties {
        let mut out: sys::HidNpadSystemProperties = unsafe { mem::zeroed() };
        unsafe {
            sys::hidGetNpadSystemProperties(id.raw(), &mut out);
        }
        out
    }

    /// Returns the system button properties for `id`.
    pub fn system_button_properties(&self, id: NpadId) -> sys::HidNpadSystemButtonProperties {
        let mut out: sys::HidNpadSystemButtonProperties = unsafe { mem::zeroed() };
        unsafe {
            sys::hidGetNpadSystemButtonProperties(id.raw(), &mut out);
        }
        out
    }

    /// Returns the power info for `id`.
    pub fn power_info_single(&self, id: NpadId) -> sys::HidPowerInfo {
        let mut info: sys::HidPowerInfo = unsafe { mem::zeroed() };
        unsafe {
            sys::hidGetNpadPowerInfoSingle(id.raw(), &mut info);
        }
        info
    }

    /// Returns the left and right power info for `id`.
    pub fn power_info_split(&self, id: NpadId) -> (sys::HidPowerInfo, sys::HidPowerInfo) {
        let mut left: sys::HidPowerInfo = unsafe { mem::zeroed() };
        let mut right: sys::HidPowerInfo = unsafe { mem::zeroed() };
        unsafe {
            sys::hidGetNpadPowerInfoSplit(id.raw(), &mut left, &mut right);
        }
        (left, right)
    }

    /// Returns the applet footer UI attributes bitmask for `id`.
    pub fn footer_ui_attributes_set(&self, id: NpadId) -> u32 {
        unsafe { sys::hidGetAppletFooterUiAttributesSet(id.raw()) }
    }

    /// Returns the applet footer UI type for `id`.
    pub fn footer_ui_type(&self, id: NpadId) -> sys::HidAppletFooterUiType {
        unsafe { sys::hidGetAppletFooterUiTypes(id.raw()) }
    }

    /// Returns the lager type for `id`.
    pub fn lager_type(&self, id: NpadId) -> sys::HidNpadLagerType {
        unsafe { sys::hidGetNpadLagerType(id.raw()) }
    }

    /// Reads full key Npad states into `out` and returns the total count.
    pub fn full_key_states(&self, id: NpadId, out: &mut [sys::HidNpadFullKeyState]) -> usize {
        unsafe { sys::hidGetNpadStatesFullKey(id.raw(), out.as_mut_ptr(), out.len()) }
    }

    /// Reads handheld Npad states into `out` and returns the total count.
    pub fn handheld_states(&self, id: NpadId, out: &mut [sys::HidNpadHandheldState]) -> usize {
        unsafe { sys::hidGetNpadStatesHandheld(id.raw(), out.as_mut_ptr(), out.len()) }
    }

    /// Reads Joy-Con dual states into `out` and returns the total count.
    pub fn joy_dual_states(&self, id: NpadId, out: &mut [sys::HidNpadJoyDualState]) -> usize {
        unsafe { sys::hidGetNpadStatesJoyDual(id.raw(), out.as_mut_ptr(), out.len()) }
    }

    /// Reads left Joy-Con states into `out` and returns the total count.
    pub fn joy_left_states(&self, id: NpadId, out: &mut [sys::HidNpadJoyLeftState]) -> usize {
        unsafe { sys::hidGetNpadStatesJoyLeft(id.raw(), out.as_mut_ptr(), out.len()) }
    }

    /// Reads right Joy-Con states into `out` and returns the total count.
    pub fn joy_right_states(&self, id: NpadId, out: &mut [sys::HidNpadJoyRightState]) -> usize {
        unsafe { sys::hidGetNpadStatesJoyRight(id.raw(), out.as_mut_ptr(), out.len()) }
    }

    /// Reads GameCube controller states into `out` and returns the total count.
    pub fn gc_states(&self, id: NpadId, out: &mut [sys::HidNpadGcState]) -> usize {
        unsafe { sys::hidGetNpadStatesGc(id.raw(), out.as_mut_ptr(), out.len()) }
    }

    /// Reads system extended Npad states into `out` and returns the total count.
    pub fn system_ext_states(&self, id: NpadId, out: &mut [sys::HidNpadSystemExtState]) -> usize {
        unsafe { sys::hidGetNpadStatesSystemExt(id.raw(), out.as_mut_ptr(), out.len()) }
    }

    /// Reads system Npad states into `out` and returns the total count.
    pub fn system_states(&self, id: NpadId, out: &mut [sys::HidNpadSystemState]) -> usize {
        unsafe { sys::hidGetNpadStatesSystem(id.raw(), out.as_mut_ptr(), out.len()) }
    }

    /// Gets and initializes six-axis sensor handles into `out`.
    ///
    /// # Panics
    ///
    /// Panics if `out` does not have 1 or 2 entries.
    pub fn six_axis_handles(
        &self,
        id: NpadId,
        style: u32,
        out: &mut [sys::HidSixAxisSensorHandle],
    ) -> crate::Result<()> {
        assert!(
            (1..=2).contains(&out.len()),
            "six-axis handles need 1 or 2 entries"
        );
        let res = unsafe {
            sys::hidGetSixAxisSensorHandles(
                out.as_mut_ptr(),
                out.len() as sys::s32,
                id.raw(),
                style,
            )
        };
        crate::result::check(res)
    }

    /// Reads six-axis states for `handle` into `out` and returns the total
    /// count.
    pub fn six_axis_states(
        &self,
        handle: sys::HidSixAxisSensorHandle,
        out: &mut [sys::HidSixAxisSensorState],
    ) -> usize {
        unsafe { sys::hidGetSixAxisSensorStates(handle, out.as_mut_ptr(), out.len()) }
    }

    /// Starts the six-axis sensor for `handle`.
    pub fn start_six_axis(&self, handle: sys::HidSixAxisSensorHandle) -> crate::Result<()> {
        let res = unsafe { sys::hidStartSixAxisSensor(handle) };
        crate::result::check(res)
    }

    /// Stops the six-axis sensor for `handle`.
    pub fn stop_six_axis(&self, handle: sys::HidSixAxisSensorHandle) -> crate::Result<()> {
        let res = unsafe { sys::hidStopSixAxisSensor(handle) };
        crate::result::check(res)
    }

    /// Returns `true` when six-axis fusion is enabled for `handle`.
    pub fn is_six_axis_fusion_enabled(
        &self,
        handle: sys::HidSixAxisSensorHandle,
    ) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::hidIsSixAxisSensorFusionEnabled(handle, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Enables or disables six-axis fusion for `handle`.
    pub fn enable_six_axis_fusion(
        &self,
        handle: sys::HidSixAxisSensorHandle,
        flag: bool,
    ) -> crate::Result<()> {
        let res = unsafe { sys::hidEnableSixAxisSensorFusion(handle, flag) };
        crate::result::check(res)
    }

    /// Sets six-axis fusion parameters for `handle`.
    pub fn set_six_axis_fusion_parameters(
        &self,
        handle: sys::HidSixAxisSensorHandle,
        unk0: f32,
        unk1: f32,
    ) -> crate::Result<()> {
        let res = unsafe { sys::hidSetSixAxisSensorFusionParameters(handle, unk0, unk1) };
        crate::result::check(res)
    }

    /// Returns six-axis fusion parameters for `handle`.
    pub fn six_axis_fusion_parameters(
        &self,
        handle: sys::HidSixAxisSensorHandle,
    ) -> crate::Result<(f32, f32)> {
        let mut unk0 = 0.0;
        let mut unk1 = 0.0;
        let res = unsafe { sys::hidGetSixAxisSensorFusionParameters(handle, &mut unk0, &mut unk1) };
        crate::result::check(res)?;
        Ok((unk0, unk1))
    }

    /// Resets six-axis fusion parameters for `handle`.
    pub fn reset_six_axis_fusion_parameters(
        &self,
        handle: sys::HidSixAxisSensorHandle,
    ) -> crate::Result<()> {
        let res = unsafe { sys::hidResetSixAxisSensorFusionParameters(handle) };
        crate::result::check(res)
    }

    /// Sets the gyroscope zero drift mode for `handle`.
    pub fn set_gyroscope_zero_drift_mode(
        &self,
        handle: sys::HidSixAxisSensorHandle,
        mode: sys::HidGyroscopeZeroDriftMode,
    ) -> crate::Result<()> {
        let res = unsafe { sys::hidSetGyroscopeZeroDriftMode(handle, mode) };
        crate::result::check(res)
    }

    /// Returns the gyroscope zero drift mode for `handle`.
    pub fn gyroscope_zero_drift_mode(
        &self,
        handle: sys::HidSixAxisSensorHandle,
    ) -> crate::Result<sys::HidGyroscopeZeroDriftMode> {
        let mut mode: sys::HidGyroscopeZeroDriftMode = 0;
        let res = unsafe { sys::hidGetGyroscopeZeroDriftMode(handle, &mut mode) };
        crate::result::check(res)?;
        Ok(mode)
    }

    /// Resets the gyroscope zero drift mode for `handle`.
    pub fn reset_gyroscope_zero_drift_mode(
        &self,
        handle: sys::HidSixAxisSensorHandle,
    ) -> crate::Result<()> {
        let res = unsafe { sys::hidResetGyroscopeZeroDriftMode(handle) };
        crate::result::check(res)
    }

    /// Returns `true` when the six-axis sensor is at rest.
    pub fn is_six_axis_at_rest(&self, handle: sys::HidSixAxisSensorHandle) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::hidIsSixAxisSensorAtRest(handle, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns `true` when a six-axis firmware update is available.
    pub fn is_firmware_update_available_for_six_axis(
        &self,
        handle: sys::HidSixAxisSensorHandle,
    ) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::hidIsFirmwareUpdateAvailableForSixAxisSensor(handle, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns `true` when the USB full key controller is enabled.
    pub fn is_usb_full_key_controller_enabled(&self) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::hidIsUsbFullKeyControllerEnabled(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Enables or disables the USB full key controller.
    pub fn enable_usb_full_key_controller(&self, flag: bool) -> crate::Result<()> {
        let res = unsafe { sys::hidEnableUsbFullKeyController(flag) };
        crate::result::check(res)
    }

    /// Returns `true` when the USB full key controller is connected.
    pub fn is_usb_full_key_controller_connected(&self, id: NpadId) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::hidIsUsbFullKeyControllerConnected(id.raw(), &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns the Npad interface type for `id`.
    pub fn npad_interface_type(&self, id: NpadId) -> crate::Result<u8> {
        let mut out: u8 = 0;
        let res = unsafe { sys::hidGetNpadInterfaceType(id.raw(), &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns the Npad in `ids` with the highest battery level.
    ///
    /// # Panics
    ///
    /// Panics if `ids` is empty.
    pub fn highest_battery_level_npad(&self, ids: &[NpadId]) -> crate::Result<NpadId> {
        assert!(!ids.is_empty(), "Npad id list must not be empty");
        let mut out: sys::HidNpadIdType = 0;
        // SAFETY: `NpadId` is `#[repr(transparent)]` around the libnx id,
        // `ids` is readable for its length, and `out` is writable.
        let res = unsafe {
            sys::hidGetNpadOfHighestBatteryLevel(
                ids.as_ptr().cast::<sys::HidNpadIdType>(),
                ids.len(),
                &mut out,
            )
        };
        crate::result::check(res)?;
        Ok(NpadId(out))
    }

    /// Sets the Npad communication mode.
    pub fn set_npad_communication_mode(
        &self,
        mode: sys::HidNpadCommunicationMode,
    ) -> crate::Result<()> {
        // SAFETY: `mode` is a plain enum value passed to libnx.
        let res = unsafe { sys::hidSetNpadCommunicationMode(mode) };
        crate::result::check(res)
    }

    /// Returns the Npad communication mode.
    pub fn npad_communication_mode(&self) -> crate::Result<sys::HidNpadCommunicationMode> {
        let mut out: sys::HidNpadCommunicationMode = 0;
        let res = unsafe { sys::hidGetNpadCommunicationMode(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Sets the touch screen configuration.
    pub fn set_touch_screen_configuration(
        &self,
        config: &sys::HidTouchScreenConfigurationForNx,
    ) -> crate::Result<()> {
        // SAFETY: `config` is a valid libnx struct.
        let res = unsafe { sys::hidSetTouchScreenConfiguration(config) };
        crate::result::check(res)
    }

    /// Returns `true` when a firmware update notification is needed.
    pub fn is_firmware_update_needed_for_notification(&self) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::hidIsFirmwareUpdateNeededForNotification(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Sets the supported Npad id types.
    pub fn set_supported_id_types(&self, ids: &[NpadId]) -> crate::Result<()> {
        // SAFETY: `NpadId` is `#[repr(transparent)]` around the libnx id and
        // `ids` is readable for its length.
        let res = unsafe {
            sys::hidSetSupportedNpadIdType(ids.as_ptr().cast::<sys::HidNpadIdType>(), ids.len())
        };
        crate::result::check(res)
    }

    /// Disconnects the Npad with id `id`.
    pub fn disconnect(&self, id: NpadId) -> crate::Result<()> {
        let res = unsafe { sys::hidDisconnectNpad(id.raw()) };
        crate::result::check(res)
    }

    /// Returns the player LED pattern for `id`.
    pub fn player_led_pattern(&self, id: NpadId) -> crate::Result<u8> {
        let mut out: u8 = 0;
        let res = unsafe { sys::hidGetPlayerLedPattern(id.raw(), &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Sets the Npad Joy hold type.
    pub fn set_joy_hold_type(&self, kind: sys::HidNpadJoyHoldType) -> crate::Result<()> {
        // SAFETY: `kind` is a plain enum value passed to libnx.
        let res = unsafe { sys::hidSetNpadJoyHoldType(kind) };
        crate::result::check(res)
    }

    /// Returns the Npad Joy hold type.
    pub fn joy_hold_type(&self) -> crate::Result<sys::HidNpadJoyHoldType> {
        let mut out: sys::HidNpadJoyHoldType = 0;
        let res = unsafe { sys::hidGetNpadJoyHoldType(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Sets single Joy assignment with the default device type.
    pub fn set_joy_assignment_single_by_default(&self, id: NpadId) -> crate::Result<()> {
        let res = unsafe { sys::hidSetNpadJoyAssignmentModeSingleByDefault(id.raw()) };
        crate::result::check(res)
    }

    /// Sets single Joy assignment for `id`.
    pub fn set_joy_assignment_single(
        &self,
        id: NpadId,
        dev_type: sys::HidNpadJoyDeviceType,
    ) -> crate::Result<()> {
        let res = unsafe { sys::hidSetNpadJoyAssignmentModeSingle(id.raw(), dev_type) };
        crate::result::check(res)
    }

    /// Sets dual Joy assignment for `id`.
    pub fn set_joy_assignment_dual(&self, id: NpadId) -> crate::Result<()> {
        let res = unsafe { sys::hidSetNpadJoyAssignmentModeDual(id.raw()) };
        crate::result::check(res)
    }

    /// Merges two single Joy-Cons into one dual controller.
    pub fn merge_single_joy_as_dual_joy(&self, id0: NpadId, id1: NpadId) -> crate::Result<()> {
        let res = unsafe { sys::hidMergeSingleJoyAsDualJoy(id0.raw(), id1.raw()) };
        crate::result::check(res)
    }

    /// Starts LR assignment mode.
    pub fn start_lr_assignment_mode(&self) -> crate::Result<()> {
        let res = unsafe { sys::hidStartLrAssignmentMode() };
        crate::result::check(res)
    }

    /// Stops LR assignment mode.
    pub fn stop_lr_assignment_mode(&self) -> crate::Result<()> {
        let res = unsafe { sys::hidStopLrAssignmentMode() };
        crate::result::check(res)
    }

    /// Sets the handheld activation mode.
    pub fn set_handheld_activation_mode(
        &self,
        mode: sys::HidNpadHandheldActivationMode,
    ) -> crate::Result<()> {
        // SAFETY: `mode` is a plain enum value passed to libnx.
        let res = unsafe { sys::hidSetNpadHandheldActivationMode(mode) };
        crate::result::check(res)
    }

    /// Returns the handheld activation mode.
    pub fn handheld_activation_mode(&self) -> crate::Result<sys::HidNpadHandheldActivationMode> {
        let mut out: sys::HidNpadHandheldActivationMode = 0;
        let res = unsafe { sys::hidGetNpadHandheldActivationMode(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Swaps the assignments of `id0` and `id1`.
    pub fn swap_assignment(&self, id0: NpadId, id1: NpadId) -> crate::Result<()> {
        let res = unsafe { sys::hidSwapNpadAssignment(id0.raw(), id1.raw()) };
        crate::result::check(res)
    }

    /// Enables or disables unintended home button input protection.
    pub fn enable_unintended_home_button_input_protection(
        &self,
        id: NpadId,
        flag: bool,
    ) -> crate::Result<()> {
        let res = unsafe { sys::hidEnableUnintendedHomeButtonInputProtection(id.raw(), flag) };
        crate::result::check(res)
    }

    /// Sets single Joy assignment and returns the destination id if set.
    pub fn set_joy_assignment_single_with_destination(
        &self,
        id: NpadId,
        dev_type: sys::HidNpadJoyDeviceType,
    ) -> crate::Result<Option<NpadId>> {
        let mut flag = false;
        let mut dest: sys::HidNpadIdType = 0;
        let res = unsafe {
            sys::hidSetNpadJoyAssignmentModeSingleWithDestination(
                id.raw(),
                dev_type,
                &mut flag,
                &mut dest,
            )
        };
        crate::result::check(res)?;
        Ok(if flag { Some(NpadId(dest)) } else { None })
    }

    /// Enables or disables analog stick center clamp.
    pub fn set_analog_stick_use_center_clamp(&self, flag: bool) -> crate::Result<()> {
        let res = unsafe { sys::hidSetNpadAnalogStickUseCenterClamp(flag) };
        crate::result::check(res)
    }

    /// Assigns capture button trigger buttons for `style`.
    pub fn set_capture_button_assignment(&self, style: u32, buttons: u64) -> crate::Result<()> {
        let res = unsafe { sys::hidSetNpadCaptureButtonAssignment(style, buttons) };
        crate::result::check(res)
    }

    /// Clears the capture button assignment.
    pub fn clear_capture_button_assignment(&self) -> crate::Result<()> {
        let res = unsafe { sys::hidClearNpadCaptureButtonAssignment() };
        crate::result::check(res)
    }

    /// Gets and initializes vibration device handles into `out`.
    ///
    /// # Panics
    ///
    /// Panics if `out` does not have 1 or 2 entries.
    pub fn initialize_vibration_devices(
        &self,
        id: NpadId,
        style: u32,
        out: &mut [sys::HidVibrationDeviceHandle],
    ) -> crate::Result<()> {
        assert!(
            (1..=2).contains(&out.len()),
            "vibration handles need 1 or 2 entries"
        );
        let res = unsafe {
            sys::hidInitializeVibrationDevices(
                out.as_mut_ptr(),
                out.len() as sys::s32,
                id.raw(),
                style,
            )
        };
        crate::result::check(res)
    }

    /// Returns the vibration device info for `handle`.
    pub fn vibration_device_info(
        &self,
        handle: sys::HidVibrationDeviceHandle,
    ) -> crate::Result<sys::HidVibrationDeviceInfo> {
        let mut out: sys::HidVibrationDeviceInfo = unsafe { mem::zeroed() };
        let res = unsafe { sys::hidGetVibrationDeviceInfo(handle, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Sends a vibration value to `handle`.
    pub fn send_vibration_value(
        &self,
        handle: sys::HidVibrationDeviceHandle,
        value: &sys::HidVibrationValue,
    ) -> crate::Result<()> {
        let res = unsafe { sys::hidSendVibrationValue(handle, value) };
        crate::result::check(res)
    }

    /// Returns the actual vibration value for `handle`.
    pub fn actual_vibration_value(
        &self,
        handle: sys::HidVibrationDeviceHandle,
    ) -> crate::Result<sys::HidVibrationValue> {
        let mut out: sys::HidVibrationValue = unsafe { mem::zeroed() };
        let res = unsafe { sys::hidGetActualVibrationValue(handle, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Sets whether vibration is permitted.
    pub fn permit_vibration(&self, flag: bool) -> crate::Result<()> {
        let res = unsafe { sys::hidPermitVibration(flag) };
        crate::result::check(res)
    }

    /// Returns `true` when vibration is permitted.
    pub fn is_vibration_permitted(&self) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::hidIsVibrationPermitted(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Sends corresponding vibration values to vibration handles.
    ///
    /// # Panics
    ///
    /// Panics if the slice lengths differ.
    pub fn send_vibration_values(
        &self,
        handles: &[sys::HidVibrationDeviceHandle],
        values: &[sys::HidVibrationValue],
    ) -> crate::Result<()> {
        assert_eq!(
            handles.len(),
            values.len(),
            "handle and value counts differ"
        );
        assert!(
            handles.len() <= i32::MAX as usize,
            "vibration entry count is too large"
        );
        // SAFETY: both slices are readable for their lengths and the count is
        // passed to libnx.
        let res = unsafe {
            sys::hidSendVibrationValues(
                handles.as_ptr(),
                values.as_ptr(),
                handles.len() as sys::s32,
            )
        };
        crate::result::check(res)
    }

    /// Sends a GameCube ERM vibration command to `handle`.
    pub fn send_vibration_gc_erm_command(
        &self,
        handle: sys::HidVibrationDeviceHandle,
        cmd: sys::HidVibrationGcErmCommand,
    ) -> crate::Result<()> {
        let res = unsafe { sys::hidSendVibrationGcErmCommand(handle, cmd) };
        crate::result::check(res)
    }

    /// Returns the actual GameCube ERM vibration command for `handle`.
    pub fn actual_vibration_gc_erm_command(
        &self,
        handle: sys::HidVibrationDeviceHandle,
    ) -> crate::Result<sys::HidVibrationGcErmCommand> {
        let mut out: sys::HidVibrationGcErmCommand = 0;
        let res = unsafe { sys::hidGetActualVibrationGcErmCommand(handle, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Begins a forced-permitted vibration session.
    pub fn begin_permit_vibration_session(&self) -> crate::Result<()> {
        let res = unsafe { sys::hidBeginPermitVibrationSession() };
        crate::result::check(res)
    }

    /// Ends the forced-permitted vibration session.
    pub fn end_permit_vibration_session(&self) -> crate::Result<()> {
        let res = unsafe { sys::hidEndPermitVibrationSession() };
        crate::result::check(res)
    }

    /// Returns `true` when vibration is mounted on `handle`.
    pub fn is_vibration_device_mounted(
        &self,
        handle: sys::HidVibrationDeviceHandle,
    ) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::hidIsVibrationDeviceMounted(handle, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }
}

/// Gets an Event which is signaled when the `hidGetNpadStyleSet` output is updated for the
/// specified controller.
///
/// Calls `hidAcquireNpadStyleSetUpdateEventHandle`.
pub fn acquire_npad_style_set_update_event_handle(
    id: sys::HidNpadIdType,
    out_event: &mut sys::Event,
    autoclear: bool,
) -> crate::Result<()> {
    let res = unsafe { sys::hidAcquireNpadStyleSetUpdateEventHandle(id, out_event, autoclear) };
    crate::result::check(res)
}

/// Gets an Event which is signaled when data is available with `hidGetPalmaOperationInfo`.
///
/// Only available on 5.0.0+.
///
/// Calls `hidAcquirePalmaOperationCompleteEvent`.
pub fn acquire_palma_operation_complete_event(
    handle: sys::HidPalmaConnectionHandle,
    autoclear: bool,
) -> crate::Result<crate::sync::Event> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
    let res =
        unsafe { sys::hidAcquirePalmaOperationCompleteEvent(handle, &mut out_event, autoclear) };
    crate::result::check(res)?;
    // SAFETY: libnx filled in the event and this is its only owner.
    Ok(unsafe { crate::sync::Event::from_raw(out_event) })
}

/// Cancels the write palma wave entry.
///
/// Only available on 7.0.0+.
///
/// Calls `hidCancelWritePalmaWaveEntry`.
pub fn cancel_write_palma_wave_entry(handle: sys::HidPalmaConnectionHandle) -> crate::Result<()> {
    let res = unsafe { sys::hidCancelWritePalmaWaveEntry(handle) };
    crate::result::check(res)
}

/// Enables the palma boost mode.
///
/// Only available on 5.1.0+. Uses cmd EnablePalmaBoostMode on 8.0.0+, otherwise cmd
/// `SetPalmaBoostMode` is used.
///
/// Calls `hidEnablePalmaBoostMode`.
pub fn enable_palma_boost_mode(flag: bool) -> crate::Result<()> {
    let res = unsafe { sys::hidEnablePalmaBoostMode(flag) };
    crate::result::check(res)
}

/// Enables the palma step.
///
/// Only available on 5.0.0+.
///
/// Calls `hidEnablePalmaStep`.
pub fn enable_palma_step(handle: sys::HidPalmaConnectionHandle, flag: bool) -> crate::Result<()> {
    let res = unsafe { sys::hidEnablePalmaStep(handle, flag) };
    crate::result::check(res)
}

/// Exit hid. Called automatically during app exit.
///
/// Calls `hidExit`.
pub fn exit() {
    unsafe { sys::hidExit() };
}

/// Finalizes the SevenSixAxisSensor.
///
/// This must be called before `hidExit`.
///
/// Only available on 5.0.0+.
///
/// Calls `hidFinalizeSevenSixAxisSensor`.
pub fn finalize_seven_six_axis_sensor() -> crate::Result<()> {
    let res = unsafe { sys::hidFinalizeSevenSixAxisSensor() };
    crate::result::check(res)
}

/// Gets `HidCaptureButtonState`.
///
/// Capture button shmem must be activated with `hidsysActivateCaptureButton`.
///
/// Calls `hidGetCaptureButtonStates`.
pub fn capture_button_states(states: &mut [sys::HidCaptureButtonState]) -> usize {
    // SAFETY: the count passed to libnx is the length of the slice it is paired with.
    unsafe { sys::hidGetCaptureButtonStates(states.as_mut_ptr(), states.len()) }
}

/// Gets `HidGestureState`.
///
/// Calls `hidGetGestureStates`.
pub fn gesture_states(states: &mut [sys::HidGestureState]) -> usize {
    // SAFETY: the count passed to libnx is the length of the slice it is paired with.
    unsafe { sys::hidGetGestureStates(states.as_mut_ptr(), states.len()) }
}

/// Gets the gyro bias.
///
/// Only available when `hidInitializeSevenSixAxisSensor` was previously used.
///
/// Calls `hidGetGyroBias`.
pub fn gyro_bias() -> crate::Result<sys::UtilFloat3> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out: sys::UtilFloat3 = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::hidGetGyroBias(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Gets `HidHomeButtonState`.
///
/// Home button shmem must be activated with `hidsysActivateHomeButton`.
///
/// Calls `hidGetHomeButtonStates`.
pub fn home_button_states(states: &mut [sys::HidHomeButtonState]) -> usize {
    // SAFETY: the count passed to libnx is the length of the slice it is paired with.
    unsafe { sys::hidGetHomeButtonStates(states.as_mut_ptr(), states.len()) }
}

/// Gets `HidNpadHandheldLarkState`.
///
/// Calls `hidGetNpadStatesHandheldLark`.
pub fn npad_states_handheld_lark(
    id: sys::HidNpadIdType,
    states: &mut [sys::HidNpadHandheldLarkState],
) -> usize {
    // SAFETY: the count passed to libnx is the length of the slice it is paired with.
    unsafe { sys::hidGetNpadStatesHandheldLark(id, states.as_mut_ptr(), states.len()) }
}

/// Gets `HidNpadLagerState`.
///
/// Calls `hidGetNpadStatesLager`.
pub fn npad_states_lager(id: sys::HidNpadIdType, states: &mut [sys::HidNpadLagerState]) -> usize {
    // SAFETY: the count passed to libnx is the length of the slice it is paired with.
    unsafe { sys::hidGetNpadStatesLager(id, states.as_mut_ptr(), states.len()) }
}

/// Gets `HidNpadLarkState`.
///
/// Calls `hidGetNpadStatesLark`.
pub fn npad_states_lark(id: sys::HidNpadIdType, states: &mut [sys::HidNpadLarkState]) -> usize {
    // SAFETY: the count passed to libnx is the length of the slice it is paired with.
    unsafe { sys::hidGetNpadStatesLark(id, states.as_mut_ptr(), states.len()) }
}

/// Gets `HidNpadLuciaState`.
///
/// Calls `hidGetNpadStatesLucia`.
pub fn npad_states_lucia(id: sys::HidNpadIdType, states: &mut [sys::HidNpadLuciaState]) -> usize {
    // SAFETY: the count passed to libnx is the length of the slice it is paired with.
    unsafe { sys::hidGetNpadStatesLucia(id, states.as_mut_ptr(), states.len()) }
}

/// Gets `HidNpadPalmaState`.
///
/// Calls `hidGetNpadStatesPalma`.
pub fn npad_states_palma(id: sys::HidNpadIdType, states: &mut [sys::HidNpadPalmaState]) -> usize {
    // SAFETY: the count passed to libnx is the length of the slice it is paired with.
    unsafe { sys::hidGetNpadStatesPalma(id, states.as_mut_ptr(), states.len()) }
}

/// Gets the palma bluetooth address.
///
/// Only available on 8.0.0+.
///
/// Calls `hidGetPalmaBluetoothAddress`.
pub fn palma_bluetooth_address(
    handle: sys::HidPalmaConnectionHandle,
) -> crate::Result<sys::BtdrvAddress> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out: sys::BtdrvAddress = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::hidGetPalmaBluetoothAddress(handle, &mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Gets the palma connection handle.
///
/// Only available on 5.0.0+.
///
/// Calls `hidGetPalmaConnectionHandle`.
pub fn palma_connection_handle(
    id: sys::HidNpadIdType,
) -> crate::Result<sys::HidPalmaConnectionHandle> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out: sys::HidPalmaConnectionHandle = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::hidGetPalmaConnectionHandle(id, &mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Gets the palma data base identification version.
///
/// Only available on 5.0.0+.
///
/// Calls `hidGetPalmaDataBaseIdentificationVersion`.
pub fn get_palma_data_base_identification_version(
    handle: sys::HidPalmaConnectionHandle,
) -> crate::Result<()> {
    let res = unsafe { sys::hidGetPalmaDataBaseIdentificationVersion(handle) };
    crate::result::check(res)
}

/// Gets `HidPalmaOperationInfo` for a completed operation.
///
/// This must be used at some point following using any of the other Palma cmds which trigger
/// an Operation, once the Event from `hidAcquirePalmaOperationCompleteEvent` is signaled. Up
/// to 4 Operations can be queued at once, the other cmds will throw an error once there's too
/// many operations.
///
/// Only available on 5.0.0+.
///
/// Calls `hidGetPalmaOperationInfo`.
pub fn palma_operation_info(
    handle: sys::HidPalmaConnectionHandle,
) -> crate::Result<sys::HidPalmaOperationInfo> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out: sys::HidPalmaOperationInfo = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::hidGetPalmaOperationInfo(handle, &mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Gets the sensor fusion error.
///
/// Only available when `hidInitializeSevenSixAxisSensor` was previously used.
///
/// Calls `hidGetSensorFusionError`.
pub fn sensor_fusion_error() -> crate::Result<f32> {
    let mut out: f32 = 0.0;
    let res = unsafe { sys::hidGetSensorFusionError(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Gets the Service object for the actual hid service session.
///
/// Calls `hidGetServiceSession`.
pub fn service_session() -> *mut sys::Service {
    unsafe { sys::hidGetServiceSession() }
}

/// Gets the SevenSixAxisSensor FusionStrength.
///
/// Only available on 5.0.0+.
///
/// Calls `hidGetSevenSixAxisSensorFusionStrength`.
pub fn seven_six_axis_sensor_fusion_strength() -> crate::Result<f32> {
    let mut strength: f32 = 0.0;
    let res = unsafe { sys::hidGetSevenSixAxisSensorFusionStrength(&mut strength) };
    crate::result::check(res)?;
    Ok(strength)
}

/// Gets the seven six axis sensor states.
///
/// Only available when `hidInitializeSevenSixAxisSensor` was previously used.
///
/// Calls `hidGetSevenSixAxisSensorStates`.
pub fn seven_six_axis_sensor_states(
    states: &mut [sys::HidSevenSixAxisSensorState],
) -> crate::Result<usize> {
    let mut total: usize = 0;
    // SAFETY: the count passed to libnx is the length of the slice it is paired with.
    let res = unsafe {
        sys::hidGetSevenSixAxisSensorStates(states.as_mut_ptr(), states.len(), &mut total)
    };
    crate::result::check(res)?;
    Ok(total as usize)
}

/// Gets the address of the SharedMemory.
///
/// Calls `hidGetSharedmemAddr`.
pub fn sharedmem_addr() -> *mut core::ffi::c_void {
    unsafe { sys::hidGetSharedmemAddr() }
}

/// Initialize TouchScreen. Must be called when TouchScreen is being used. Used automatically
/// by `hidScanInput` when required.
///
/// Calls `hidInitializeTouchScreen`.
pub fn initialize_touch_screen() {
    unsafe {
        sys::hidInitializeTouchScreen();
    }
}

/// Gets `HidSleepButtonState`.
///
/// Sleep button shmem must be activated with `hidsysActivateSleepButton`.
///
/// Calls `hidGetSleepButtonStates`.
pub fn sleep_button_states(states: &mut [sys::HidSleepButtonState]) -> usize {
    // SAFETY: the count passed to libnx is the length of the slice it is paired with.
    unsafe { sys::hidGetSleepButtonStates(states.as_mut_ptr(), states.len()) }
}

/// Initialize hid. Called automatically during app startup.
///
/// Calls `hidInitialize`.
pub fn initialize() -> crate::Result<()> {
    let res = unsafe { sys::hidInitialize() };
    crate::result::check(res)
}

/// Initialize Gesture. Must be called when Gesture is being used.
///
/// Calls `hidInitializeGesture`.
pub fn initialize_gesture() {
    unsafe { sys::hidInitializeGesture() };
}

/// Initializes palma.
///
/// Only available on 5.0.0+.
///
/// Calls `hidInitializePalma`.
pub fn initialize_palma(handle: sys::HidPalmaConnectionHandle) -> crate::Result<()> {
    let res = unsafe { sys::hidInitializePalma(handle) };
    crate::result::check(res)
}

/// Initializes the SevenSixAxisSensor.
///
/// Only available on 5.0.0+.
///
/// Calls `hidInitializeSevenSixAxisSensor`.
pub fn initialize_seven_six_axis_sensor() -> crate::Result<()> {
    let res = unsafe { sys::hidInitializeSevenSixAxisSensor() };
    crate::result::check(res)
}

/// Returns whether it is seven six axis sensor at rest.
///
/// Only available when `hidInitializeSevenSixAxisSensor` was previously used.
///
/// Calls `hidIsSevenSixAxisSensorAtRest`.
pub fn is_seven_six_axis_sensor_at_rest() -> crate::Result<bool> {
    let mut out: bool = false;
    let res = unsafe { sys::hidIsSevenSixAxisSensorAtRest(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Pairs palma.
///
/// Only available on 5.1.0+.
///
/// Calls `hidPairPalma`.
pub fn pair_palma(handle: sys::HidPalmaConnectionHandle) -> crate::Result<()> {
    let res = unsafe { sys::hidPairPalma(handle) };
    crate::result::check(res)
}

/// Plays palma activity.
///
/// Only available on 5.0.0+.
///
/// Calls `hidPlayPalmaActivity`.
pub fn play_palma_activity(
    handle: sys::HidPalmaConnectionHandle,
    activity: sys::u16_,
) -> crate::Result<()> {
    let res = unsafe { sys::hidPlayPalmaActivity(handle, activity) };
    crate::result::check(res)
}

/// Reads the palma application section.
///
/// Only available on 5.0.0+.
///
/// Calls `hidReadPalmaApplicationSection`.
///
/// libnx does not know what `unknown` means.
pub fn read_palma_application_section(
    handle: sys::HidPalmaConnectionHandle,
    unknown: sys::s32,
    size: sys::u64_,
) -> crate::Result<()> {
    let res = unsafe { sys::hidReadPalmaApplicationSection(handle, unknown, size) };
    crate::result::check(res)
}

/// Reads the palma play log.
///
/// Only available on 5.1.0+.
///
/// Calls `hidReadPalmaPlayLog`.
///
/// libnx does not know what `unknown` means.
pub fn read_palma_play_log(
    handle: sys::HidPalmaConnectionHandle,
    unknown: sys::u16_,
) -> crate::Result<()> {
    let res = unsafe { sys::hidReadPalmaPlayLog(handle, unknown) };
    crate::result::check(res)
}

/// Reads the palma step.
///
/// Only available on 5.0.0+.
///
/// Calls `hidReadPalmaStep`.
pub fn read_palma_step(handle: sys::HidPalmaConnectionHandle) -> crate::Result<()> {
    let res = unsafe { sys::hidReadPalmaStep(handle) };
    crate::result::check(res)
}

/// Reads the palma unique code.
///
/// Only available on 5.0.0+.
///
/// Calls `hidReadPalmaUniqueCode`.
pub fn read_palma_unique_code(handle: sys::HidPalmaConnectionHandle) -> crate::Result<()> {
    let res = unsafe { sys::hidReadPalmaUniqueCode(handle) };
    crate::result::check(res)
}

/// Resets the palma play log.
///
/// Only available on 5.1.0+.
///
/// Calls `hidResetPalmaPlayLog`.
///
/// libnx does not know what `unknown` means.
pub fn reset_palma_play_log(
    handle: sys::HidPalmaConnectionHandle,
    unknown: sys::u16_,
) -> crate::Result<()> {
    let res = unsafe { sys::hidResetPalmaPlayLog(handle, unknown) };
    crate::result::check(res)
}

/// Resets the palma step.
///
/// Only available on 5.0.0+.
///
/// Calls `hidResetPalmaStep`.
pub fn reset_palma_step(handle: sys::HidPalmaConnectionHandle) -> crate::Result<()> {
    let res = unsafe { sys::hidResetPalmaStep(handle) };
    crate::result::check(res)
}

/// Resets the timestamp for the SevenSixAxisSensor.
///
/// Only available on 6.0.0+.
///
/// Calls `hidResetSevenSixAxisSensorTimestamp`.
pub fn reset_seven_six_axis_sensor_timestamp() -> crate::Result<()> {
    let res = unsafe { sys::hidResetSevenSixAxisSensorTimestamp() };
    crate::result::check(res)
}

/// Sends keyboard lock key event.
///
/// Only available on 6.0.0+.
///
/// Calls `hidSendKeyboardLockKeyEvent`.
pub fn send_keyboard_lock_key_event(events: sys::u32_) -> crate::Result<()> {
    let res = unsafe { sys::hidSendKeyboardLockKeyEvent(events) };
    crate::result::check(res)
}

/// `SetDisallowedPalmaConnection`.
///
/// Only available on 8.0.0+.
///
/// Calls `hidSetDisallowedPalmaConnection`.
pub fn set_disallowed_palma_connection(addrs: &[sys::BtdrvAddress]) -> crate::Result<()> {
    // SAFETY: the count passed to libnx is the length of the slice it is paired with.
    let res =
        unsafe { sys::hidSetDisallowedPalmaConnection(addrs.as_ptr(), crate::slice_len(addrs)) };
    crate::result::check(res)
}

/// Sets whether any Palma can connect.
///
/// Only available on 5.1.0+.
///
/// Calls `hidSetIsPalmaAllConnectable`.
pub fn set_is_palma_all_connectable(flag: bool) -> crate::Result<()> {
    let res = unsafe { sys::hidSetIsPalmaAllConnectable(flag) };
    crate::result::check(res)
}

/// Sets whether paired Palma can connect.
///
/// Only available on 5.1.0+.
///
/// Calls `hidSetIsPalmaPairedConnectable`.
pub fn set_is_palma_paired_connectable(flag: bool) -> crate::Result<()> {
    let res = unsafe { sys::hidSetIsPalmaPairedConnectable(flag) };
    crate::result::check(res)
}

/// `SetPalmaDataBaseIdentificationVersion`.
///
/// Only available on 5.0.0+.
///
/// Calls `hidSetPalmaDataBaseIdentificationVersion`.
pub fn set_palma_data_base_identification_version(
    handle: sys::HidPalmaConnectionHandle,
    version: sys::s32,
) -> crate::Result<()> {
    let res = unsafe { sys::hidSetPalmaDataBaseIdentificationVersion(handle, version) };
    crate::result::check(res)
}

/// `SetPalmaFrModeType`.
///
/// Only available on 5.0.0+.
///
/// Calls `hidSetPalmaFrModeType`.
pub fn set_palma_fr_mode_type(
    handle: sys::HidPalmaConnectionHandle,
    type_: sys::HidPalmaFrModeType,
) -> crate::Result<()> {
    let res = unsafe { sys::hidSetPalmaFrModeType(handle, type_) };
    crate::result::check(res)
}

/// `SetPalmaUniqueCodeInvalid`.
///
/// Only available on 5.0.0+.
///
/// Calls `hidSetPalmaUniqueCodeInvalid`.
pub fn set_palma_unique_code_invalid(handle: sys::HidPalmaConnectionHandle) -> crate::Result<()> {
    let res = unsafe { sys::hidSetPalmaUniqueCodeInvalid(handle) };
    crate::result::check(res)
}

/// Sets the SevenSixAxisSensor FusionStrength.
///
/// Only available on 5.0.0+.
///
/// Calls `hidSetSevenSixAxisSensorFusionStrength`.
pub fn set_seven_six_axis_sensor_fusion_strength(strength: f32) -> crate::Result<()> {
    let res = unsafe { sys::hidSetSevenSixAxisSensorFusionStrength(strength) };
    crate::result::check(res)
}

/// Starts the SevenSixAxisSensor.
///
/// Only available on 5.0.0+.
///
/// Calls `hidStartSevenSixAxisSensor`.
pub fn start_seven_six_axis_sensor() -> crate::Result<()> {
    let res = unsafe { sys::hidStartSevenSixAxisSensor() };
    crate::result::check(res)
}

/// Stops the SevenSixAxisSensor.
///
/// Only available on 5.0.0+.
///
/// Calls `hidStopSevenSixAxisSensor`.
pub fn stop_seven_six_axis_sensor() -> crate::Result<()> {
    let res = unsafe { sys::hidStopSevenSixAxisSensor() };
    crate::result::check(res)
}

/// Suspends palma feature.
///
/// Only available on 5.0.0+.
///
/// Calls `hidSuspendPalmaFeature`.
pub fn suspend_palma_feature(
    handle: sys::HidPalmaConnectionHandle,
    features: sys::u32_,
) -> crate::Result<()> {
    let res = unsafe { sys::hidSuspendPalmaFeature(handle, features) };
    crate::result::check(res)
}

/// Writes the palma activity entry.
///
/// Only available on 5.0.0+.
///
/// Calls `hidWritePalmaActivityEntry`.
///
/// libnx does not know what `unknown` means.
pub fn write_palma_activity_entry(
    handle: sys::HidPalmaConnectionHandle,
    unknown: sys::u16_,
    entry: &sys::HidPalmaActivityEntry,
) -> crate::Result<()> {
    let res = unsafe { sys::hidWritePalmaActivityEntry(handle, unknown, entry) };
    crate::result::check(res)
}

/// Writes the palma application section.
///
/// Only available on 5.0.0+.
///
/// Calls `hidWritePalmaApplicationSection`.
///
/// libnx does not know what `unknown` means.
pub fn write_palma_application_section(
    handle: sys::HidPalmaConnectionHandle,
    unknown: sys::s32,
    size: sys::u64_,
    buf: &sys::HidPalmaApplicationSectionAccessBuffer,
) -> crate::Result<()> {
    let res = unsafe { sys::hidWritePalmaApplicationSection(handle, unknown, size, buf) };
    crate::result::check(res)
}
/// Writes a Palma RGB LED pattern entry.
///
/// Calls `hidWritePalmaRgbLedPatternEntry`. libnx copies the input
/// buffer while it builds the request.
///
/// libnx does not know what `unknown` means.
pub fn write_palma_rgb_led_pattern_entry(
    handle: sys::HidPalmaConnectionHandle,
    unknown: sys::u16_,
    buffer: &[u8],
) -> crate::Result<()> {
    let res = unsafe {
        sys::hidWritePalmaRgbLedPatternEntry(handle, unknown, buffer.as_ptr().cast(), buffer.len())
    };
    crate::result::check(res)
}
/// Writes a Palma wave entry from a TransferMemory buffer.
///
/// # Safety
///
/// `buffer` must be valid, 0x1000-byte aligned, and point to at least
/// `tmem_size` writable bytes. `tmem_size` must be a non-zero multiple of
/// 0x1000, and `size` must not exceed it. The operation is asynchronous:
/// `buffer` must stay alive until `hidGetPalmaOperationInfo` reports
/// completion, and the buffer must be the same TransferMemory for the whole
/// operation or already registered as required by libnx.
///
/// libnx does not know what `unknown` means.
pub unsafe fn write_palma_wave_entry(
    handle: sys::HidPalmaConnectionHandle,
    wave_set: sys::HidPalmaWaveSet,
    unknown: sys::u16_,
    buffer: *mut core::ffi::c_void,
    tmem_size: usize,
    size: usize,
) -> crate::Result<()> {
    // SAFETY: the caller guarantees the TransferMemory buffer, alignment,
    // size, and lifetime requirements.
    let res =
        unsafe { sys::hidWritePalmaWaveEntry(handle, wave_set, unknown, buffer, tmem_size, size) };
    crate::result::check(res)
}

impl HidSys {
    /// Gets an Event which is signaled when `HidCaptureButtonState` is updated.
    ///
    /// Calls `hidsysAcquireCaptureButtonEventHandle`.
    pub fn acquire_capture_button_event_handle(
        &self,
        autoclear: bool,
    ) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::hidsysAcquireCaptureButtonEventHandle(&mut out_event, autoclear) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out_event) })
    }

    /// Gets an Event which is signaled when `HidHomeButtonState` is updated.
    ///
    /// Calls `hidsysAcquireHomeButtonEventHandle`.
    pub fn acquire_home_button_event_handle(
        &self,
        autoclear: bool,
    ) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::hidsysAcquireHomeButtonEventHandle(&mut out_event, autoclear) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out_event) })
    }

    /// Acquires the joy detach on bluetooth off event handle.
    ///
    /// Calls `hidsysAcquireJoyDetachOnBluetoothOffEventHandle`.
    pub fn acquire_joy_detach_on_bluetooth_off_event_handle(
        &self,
        autoclear: bool,
    ) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe {
            sys::hidsysAcquireJoyDetachOnBluetoothOffEventHandle(&mut out_event, autoclear)
        };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out_event) })
    }

    /// Gets an Event which is signaled when `HidSleepButtonState` is updated.
    ///
    /// Calls `hidsysAcquireSleepButtonEventHandle`.
    pub fn acquire_sleep_button_event_handle(
        &self,
        autoclear: bool,
    ) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::hidsysAcquireSleepButtonEventHandle(&mut out_event, autoclear) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out_event) })
    }

    /// Acquires the unique pad connection event handle.
    ///
    /// Calls `hidsysAcquireUniquePadConnectionEventHandle`.
    pub fn acquire_unique_pad_connection_event_handle(&self) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::hidsysAcquireUniquePadConnectionEventHandle(&mut out_event) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out_event) })
    }

    /// Deletes the button config.
    ///
    /// Only available on 11.0.0-17.0.1. On 10.0.0-10.2.0, use
    /// `hidsysLegacyDeleteButtonConfig` instead.
    ///
    /// Calls `hidsysDeleteButtonConfig`.
    pub fn delete_button_config(&self, addr: sys::BtdrvAddress) -> crate::Result<()> {
        let res = unsafe { sys::hidsysDeleteButtonConfig(addr) };
        crate::result::check(res)
    }

    /// Deletes the button config embedded.
    ///
    /// Only available on 11.0.0-17.0.1.
    ///
    /// Calls `hidsysDeleteButtonConfigEmbedded`.
    pub fn delete_button_config_embedded(&self) -> crate::Result<()> {
        let res = unsafe { sys::hidsysDeleteButtonConfigEmbedded() };
        crate::result::check(res)
    }

    /// Deletes the button config storage embedded.
    ///
    /// Only available on 10.0.0+.
    ///
    /// Calls `hidsysDeleteButtonConfigStorageEmbedded`.
    pub fn delete_button_config_storage_embedded(&self, index: sys::s32) -> crate::Result<()> {
        let res = unsafe { sys::hidsysDeleteButtonConfigStorageEmbedded(index) };
        crate::result::check(res)
    }

    /// Deletes the button config storage full.
    ///
    /// Only available on 10.0.0+.
    ///
    /// Calls `hidsysDeleteButtonConfigStorageFull`.
    pub fn delete_button_config_storage_full(&self, index: sys::s32) -> crate::Result<()> {
        let res = unsafe { sys::hidsysDeleteButtonConfigStorageFull(index) };
        crate::result::check(res)
    }

    /// Deletes the button config storage left.
    ///
    /// Only available on 10.0.0+.
    ///
    /// Calls `hidsysDeleteButtonConfigStorageLeft`.
    pub fn delete_button_config_storage_left(&self, index: sys::s32) -> crate::Result<()> {
        let res = unsafe { sys::hidsysDeleteButtonConfigStorageLeft(index) };
        crate::result::check(res)
    }

    /// Deletes the button config storage right.
    ///
    /// Only available on 10.0.0+.
    ///
    /// Calls `hidsysDeleteButtonConfigStorageRight`.
    pub fn delete_button_config_storage_right(&self, index: sys::s32) -> crate::Result<()> {
        let res = unsafe { sys::hidsysDeleteButtonConfigStorageRight(index) };
        crate::result::check(res)
    }

    /// Gets the button config embedded.
    ///
    /// Only available on 11.0.0-17.0.1. On 10.0.0-10.2.0, use
    /// `hidsysLegacyGetButtonConfigEmbedded` instead.
    ///
    /// Calls `hidsysGetButtonConfigEmbedded`.
    pub fn button_config_embedded(&self) -> crate::Result<sys::HidsysButtonConfigEmbedded> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut config: sys::HidsysButtonConfigEmbedded = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::hidsysGetButtonConfigEmbedded(&mut config) };
        crate::result::check(res)?;
        Ok(config)
    }

    /// Gets the button config full.
    ///
    /// Only available on 11.0.0-17.0.1. On 10.0.0-10.2.0, use
    /// `hidsysLegacyGetButtonConfigFull` instead.
    ///
    /// Calls `hidsysGetButtonConfigFull`.
    pub fn button_config_full(
        &self,
        addr: sys::BtdrvAddress,
    ) -> crate::Result<sys::HidsysButtonConfigFull> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut config: sys::HidsysButtonConfigFull = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::hidsysGetButtonConfigFull(addr, &mut config) };
        crate::result::check(res)?;
        Ok(config)
    }

    /// Gets the button config left.
    ///
    /// Only available on 11.0.0-17.0.1. On 10.0.0-10.2.0, use
    /// `hidsysLegacyGetButtonConfigLeft` instead.
    ///
    /// Calls `hidsysGetButtonConfigLeft`.
    pub fn button_config_left(
        &self,
        addr: sys::BtdrvAddress,
    ) -> crate::Result<sys::HidsysButtonConfigLeft> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut config: sys::HidsysButtonConfigLeft = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::hidsysGetButtonConfigLeft(addr, &mut config) };
        crate::result::check(res)?;
        Ok(config)
    }

    /// Gets the button config right.
    ///
    /// Only available on 11.0.0-17.0.1. On 10.0.0-10.2.0, use
    /// `hidsysLegacyGetButtonConfigRight` instead.
    ///
    /// Calls `hidsysGetButtonConfigRight`.
    pub fn button_config_right(
        &self,
        addr: sys::BtdrvAddress,
    ) -> crate::Result<sys::HidsysButtonConfigRight> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut config: sys::HidsysButtonConfigRight = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::hidsysGetButtonConfigRight(addr, &mut config) };
        crate::result::check(res)?;
        Ok(config)
    }

    /// Gets the button config storage embedded.
    ///
    /// Only available on 11.0.0+.
    ///
    /// Calls `hidsysGetButtonConfigStorageEmbedded`.
    pub fn button_config_storage_embedded(
        &self,
        index: sys::s32,
    ) -> crate::Result<(sys::HidcfgButtonConfigEmbedded, sys::HidcfgStorageName)> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut config: sys::HidcfgButtonConfigEmbedded = unsafe { core::mem::zeroed() };
        // SAFETY: zero is a valid value for this plain struct.
        let mut name: sys::HidcfgStorageName = unsafe { core::mem::zeroed() };
        let res =
            unsafe { sys::hidsysGetButtonConfigStorageEmbedded(index, &mut config, &mut name) };
        crate::result::check(res)?;
        Ok((config, name))
    }

    /// Gets the button config storage embedded deprecated.
    ///
    /// Only available on 10.0.0-12.1.0.
    ///
    /// Calls `hidsysGetButtonConfigStorageEmbeddedDeprecated`.
    pub fn button_config_storage_embedded_deprecated(
        &self,
        index: sys::s32,
    ) -> crate::Result<sys::HidcfgButtonConfigEmbedded> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut config: sys::HidcfgButtonConfigEmbedded = unsafe { core::mem::zeroed() };
        let res =
            unsafe { sys::hidsysGetButtonConfigStorageEmbeddedDeprecated(index, &mut config) };
        crate::result::check(res)?;
        Ok(config)
    }

    /// Gets the button config storage full.
    ///
    /// Only available on 11.0.0+.
    ///
    /// Calls `hidsysGetButtonConfigStorageFull`.
    pub fn button_config_storage_full(
        &self,
        index: sys::s32,
    ) -> crate::Result<(sys::HidcfgButtonConfigFull, sys::HidcfgStorageName)> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut config: sys::HidcfgButtonConfigFull = unsafe { core::mem::zeroed() };
        // SAFETY: zero is a valid value for this plain struct.
        let mut name: sys::HidcfgStorageName = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::hidsysGetButtonConfigStorageFull(index, &mut config, &mut name) };
        crate::result::check(res)?;
        Ok((config, name))
    }

    /// Gets the button config storage full deprecated.
    ///
    /// Only available on 10.0.0-12.1.0.
    ///
    /// Calls `hidsysGetButtonConfigStorageFullDeprecated`.
    pub fn button_config_storage_full_deprecated(
        &self,
        index: sys::s32,
    ) -> crate::Result<sys::HidcfgButtonConfigFull> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut config: sys::HidcfgButtonConfigFull = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::hidsysGetButtonConfigStorageFullDeprecated(index, &mut config) };
        crate::result::check(res)?;
        Ok(config)
    }

    /// Gets the button config storage left.
    ///
    /// Only available on 11.0.0+.
    ///
    /// Calls `hidsysGetButtonConfigStorageLeft`.
    pub fn button_config_storage_left(
        &self,
        index: sys::s32,
    ) -> crate::Result<(sys::HidcfgButtonConfigLeft, sys::HidcfgStorageName)> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut config: sys::HidcfgButtonConfigLeft = unsafe { core::mem::zeroed() };
        // SAFETY: zero is a valid value for this plain struct.
        let mut name: sys::HidcfgStorageName = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::hidsysGetButtonConfigStorageLeft(index, &mut config, &mut name) };
        crate::result::check(res)?;
        Ok((config, name))
    }

    /// Gets the button config storage left deprecated.
    ///
    /// Only available on 10.0.0-12.1.0.
    ///
    /// Calls `hidsysGetButtonConfigStorageLeftDeprecated`.
    pub fn button_config_storage_left_deprecated(
        &self,
        index: sys::s32,
    ) -> crate::Result<sys::HidcfgButtonConfigLeft> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut config: sys::HidcfgButtonConfigLeft = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::hidsysGetButtonConfigStorageLeftDeprecated(index, &mut config) };
        crate::result::check(res)?;
        Ok(config)
    }

    /// Gets the button config storage right.
    ///
    /// Only available on 11.0.0+.
    ///
    /// Calls `hidsysGetButtonConfigStorageRight`.
    pub fn button_config_storage_right(
        &self,
        index: sys::s32,
    ) -> crate::Result<(sys::HidcfgButtonConfigRight, sys::HidcfgStorageName)> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut config: sys::HidcfgButtonConfigRight = unsafe { core::mem::zeroed() };
        // SAFETY: zero is a valid value for this plain struct.
        let mut name: sys::HidcfgStorageName = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::hidsysGetButtonConfigStorageRight(index, &mut config, &mut name) };
        crate::result::check(res)?;
        Ok((config, name))
    }

    /// Gets the button config storage right deprecated.
    ///
    /// Only available on 10.0.0-12.1.0.
    ///
    /// Calls `hidsysGetButtonConfigStorageRightDeprecated`.
    pub fn button_config_storage_right_deprecated(
        &self,
        index: sys::s32,
    ) -> crate::Result<sys::HidcfgButtonConfigRight> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut config: sys::HidcfgButtonConfigRight = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::hidsysGetButtonConfigStorageRightDeprecated(index, &mut config) };
        crate::result::check(res)?;
        Ok(config)
    }

    /// Gets the hid button config embedded.
    ///
    /// Only available on 10.0.0+.
    ///
    /// Calls `hidsysGetHidButtonConfigEmbedded`.
    pub fn hid_button_config_embedded(
        &self,
        unique_pad_id: sys::HidsysUniquePadId,
    ) -> crate::Result<sys::HidcfgButtonConfigEmbedded> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut config: sys::HidcfgButtonConfigEmbedded = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::hidsysGetHidButtonConfigEmbedded(unique_pad_id, &mut config) };
        crate::result::check(res)?;
        Ok(config)
    }

    /// Gets the hid button config full.
    ///
    /// Only available on 10.0.0+.
    ///
    /// Calls `hidsysGetHidButtonConfigFull`.
    pub fn hid_button_config_full(
        &self,
        unique_pad_id: sys::HidsysUniquePadId,
    ) -> crate::Result<sys::HidcfgButtonConfigFull> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut config: sys::HidcfgButtonConfigFull = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::hidsysGetHidButtonConfigFull(unique_pad_id, &mut config) };
        crate::result::check(res)?;
        Ok(config)
    }

    /// Gets the hid button config left.
    ///
    /// Only available on 10.0.0+.
    ///
    /// Calls `hidsysGetHidButtonConfigLeft`.
    pub fn hid_button_config_left(
        &self,
        unique_pad_id: sys::HidsysUniquePadId,
    ) -> crate::Result<sys::HidcfgButtonConfigLeft> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut config: sys::HidcfgButtonConfigLeft = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::hidsysGetHidButtonConfigLeft(unique_pad_id, &mut config) };
        crate::result::check(res)?;
        Ok(config)
    }

    /// Gets the hid button config right.
    ///
    /// Only available on 10.0.0+.
    ///
    /// Calls `hidsysGetHidButtonConfigRight`.
    pub fn hid_button_config_right(
        &self,
        unique_pad_id: sys::HidsysUniquePadId,
    ) -> crate::Result<sys::HidcfgButtonConfigRight> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut config: sys::HidcfgButtonConfigRight = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::hidsysGetHidButtonConfigRight(unique_pad_id, &mut config) };
        crate::result::check(res)?;
        Ok(config)
    }

    /// Gets the Service object for the actual hidsys service session.
    ///
    /// Calls `hidsysGetServiceSession`.
    pub fn service_session(&self) -> *mut sys::Service {
        unsafe { sys::hidsysGetServiceSession() }
    }

    /// Returns whether it is any custom button config enabled.
    ///
    /// Only available on 10.0.0+.
    ///
    /// Calls `hidsysIsAnyCustomButtonConfigEnabled`.
    pub fn is_any_custom_button_config_enabled(&self) -> crate::Result<bool> {
        let mut out: bool = false;
        let res = unsafe { sys::hidsysIsAnyCustomButtonConfigEnabled(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns whether it is button config embedded enabled.
    ///
    /// Only available on 11.0.0-17.0.1.
    ///
    /// Calls `hidsysIsButtonConfigEmbeddedEnabled`.
    pub fn is_button_config_embedded_enabled(&self) -> crate::Result<bool> {
        let mut out: bool = false;
        let res = unsafe { sys::hidsysIsButtonConfigEmbeddedEnabled(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns whether it is button config embedded supported.
    ///
    /// Only available on 11.0.0-17.0.1.
    ///
    /// Calls `hidsysIsButtonConfigEmbeddedSupported`.
    pub fn is_button_config_embedded_supported(&self) -> crate::Result<bool> {
        let mut out: bool = false;
        let res = unsafe { sys::hidsysIsButtonConfigEmbeddedSupported(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns whether it is button config enabled.
    ///
    /// Only available on 11.0.0-17.0.1. On 10.0.0-10.2.0, use
    /// `hidsysLegacyIsButtonConfigEnabled` instead.
    ///
    /// Calls `hidsysIsButtonConfigEnabled`.
    pub fn is_button_config_enabled(&self, addr: sys::BtdrvAddress) -> crate::Result<bool> {
        let mut out: bool = false;
        let res = unsafe { sys::hidsysIsButtonConfigEnabled(addr, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns whether it is button config storage embedded empty.
    ///
    /// Only available on 10.0.0+.
    ///
    /// Calls `hidsysIsButtonConfigStorageEmbeddedEmpty`.
    pub fn is_button_config_storage_embedded_empty(&self, index: sys::s32) -> crate::Result<bool> {
        let mut out: bool = false;
        let res = unsafe { sys::hidsysIsButtonConfigStorageEmbeddedEmpty(index, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns whether it is button config storage full empty.
    ///
    /// Only available on 10.0.0+.
    ///
    /// Calls `hidsysIsButtonConfigStorageFullEmpty`.
    pub fn is_button_config_storage_full_empty(&self, index: sys::s32) -> crate::Result<bool> {
        let mut out: bool = false;
        let res = unsafe { sys::hidsysIsButtonConfigStorageFullEmpty(index, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns whether it is button config storage left empty.
    ///
    /// Only available on 10.0.0+.
    ///
    /// Calls `hidsysIsButtonConfigStorageLeftEmpty`.
    pub fn is_button_config_storage_left_empty(&self, index: sys::s32) -> crate::Result<bool> {
        let mut out: bool = false;
        let res = unsafe { sys::hidsysIsButtonConfigStorageLeftEmpty(index, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns whether it is button config storage right empty.
    ///
    /// Only available on 10.0.0+.
    ///
    /// Calls `hidsysIsButtonConfigStorageRightEmpty`.
    pub fn is_button_config_storage_right_empty(&self, index: sys::s32) -> crate::Result<bool> {
        let mut out: bool = false;
        let res = unsafe { sys::hidsysIsButtonConfigStorageRightEmpty(index, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns whether it is button config supported.
    ///
    /// Only available on 11.0.0-17.0.1. On 10.0.0-10.2.0, use
    /// `hidsysLegacyIsButtonConfigSupported` instead.
    ///
    /// Calls `hidsysIsButtonConfigSupported`.
    pub fn is_button_config_supported(&self, addr: sys::BtdrvAddress) -> crate::Result<bool> {
        let mut out: bool = false;
        let res = unsafe { sys::hidsysIsButtonConfigSupported(addr, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns whether it is custom button config supported.
    ///
    /// Only available on 10.0.0+.
    ///
    /// Calls `hidsysIsCustomButtonConfigSupported`.
    pub fn is_custom_button_config_supported(
        &self,
        unique_pad_id: sys::HidsysUniquePadId,
    ) -> crate::Result<bool> {
        let mut out: bool = false;
        let res = unsafe { sys::hidsysIsCustomButtonConfigSupported(unique_pad_id, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns whether it is default button config embedded.
    ///
    /// Only available on 10.0.0+.
    ///
    /// Calls `hidsysIsDefaultButtonConfigEmbedded`.
    pub fn is_default_button_config_embedded(
        &self,
        config: &sys::HidcfgButtonConfigEmbedded,
    ) -> crate::Result<bool> {
        let mut out: bool = false;
        let res = unsafe { sys::hidsysIsDefaultButtonConfigEmbedded(config, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns whether it is default button config full.
    ///
    /// Only available on 10.0.0+.
    ///
    /// Calls `hidsysIsDefaultButtonConfigFull`.
    pub fn is_default_button_config_full(
        &self,
        config: &sys::HidcfgButtonConfigFull,
    ) -> crate::Result<bool> {
        let mut out: bool = false;
        let res = unsafe { sys::hidsysIsDefaultButtonConfigFull(config, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns whether it is default button config left.
    ///
    /// Only available on 10.0.0+.
    ///
    /// Calls `hidsysIsDefaultButtonConfigLeft`.
    pub fn is_default_button_config_left(
        &self,
        config: &sys::HidcfgButtonConfigLeft,
    ) -> crate::Result<bool> {
        let mut out: bool = false;
        let res = unsafe { sys::hidsysIsDefaultButtonConfigLeft(config, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns whether it is default button config right.
    ///
    /// Only available on 10.0.0+.
    ///
    /// Calls `hidsysIsDefaultButtonConfigRight`.
    pub fn is_default_button_config_right(
        &self,
        config: &sys::HidcfgButtonConfigRight,
    ) -> crate::Result<bool> {
        let mut out: bool = false;
        let res = unsafe { sys::hidsysIsDefaultButtonConfigRight(config, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns whether it is using custom button config.
    ///
    /// Only available on 10.0.0+.
    ///
    /// Calls `hidsysIsUsingCustomButtonConfig`.
    pub fn is_using_custom_button_config(
        &self,
        unique_pad_id: sys::HidsysUniquePadId,
    ) -> crate::Result<bool> {
        let mut out: bool = false;
        let res = unsafe { sys::hidsysIsUsingCustomButtonConfig(unique_pad_id, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Legacy DeleteButtonConfig.
    ///
    /// Only available on 10.0.0-10.2.0. On 11.0.0-17.0.1, use `hidsysDeleteButtonConfig`
    /// instead.
    ///
    /// Calls `hidsysLegacyDeleteButtonConfig`.
    pub fn legacy_delete_button_config(
        &self,
        unique_pad_id: sys::HidsysUniquePadId,
    ) -> crate::Result<()> {
        let res = unsafe { sys::hidsysLegacyDeleteButtonConfig(unique_pad_id) };
        crate::result::check(res)
    }

    /// Legacy GetButtonConfigEmbedded.
    ///
    /// Only available on 10.0.0-10.2.0. On 11.0.0-17.0.1, use `hidsysGetButtonConfigEmbedded`
    /// instead.
    ///
    /// Calls `hidsysLegacyGetButtonConfigEmbedded`.
    pub fn legacy_button_config_embedded(
        &self,
        unique_pad_id: sys::HidsysUniquePadId,
    ) -> crate::Result<sys::HidsysButtonConfigEmbedded> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut config: sys::HidsysButtonConfigEmbedded = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::hidsysLegacyGetButtonConfigEmbedded(unique_pad_id, &mut config) };
        crate::result::check(res)?;
        Ok(config)
    }

    /// Legacy GetButtonConfigFull.
    ///
    /// Only available on 10.0.0-10.2.0. On 11.0.0-17.0.1, use `hidsysGetButtonConfigFull`
    /// instead.
    ///
    /// Calls `hidsysLegacyGetButtonConfigFull`.
    pub fn legacy_button_config_full(
        &self,
        unique_pad_id: sys::HidsysUniquePadId,
    ) -> crate::Result<sys::HidsysButtonConfigFull> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut config: sys::HidsysButtonConfigFull = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::hidsysLegacyGetButtonConfigFull(unique_pad_id, &mut config) };
        crate::result::check(res)?;
        Ok(config)
    }

    /// Legacy GetButtonConfigLeft.
    ///
    /// Only available on 10.0.0-10.2.0. On 11.0.0-17.0.1, use `hidsysGetButtonConfigLeft`
    /// instead.
    ///
    /// Calls `hidsysLegacyGetButtonConfigLeft`.
    pub fn legacy_button_config_left(
        &self,
        unique_pad_id: sys::HidsysUniquePadId,
    ) -> crate::Result<sys::HidsysButtonConfigLeft> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut config: sys::HidsysButtonConfigLeft = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::hidsysLegacyGetButtonConfigLeft(unique_pad_id, &mut config) };
        crate::result::check(res)?;
        Ok(config)
    }

    /// Legacy GetButtonConfigRight.
    ///
    /// Only available on 10.0.0-10.2.0. On 11.0.0-17.0.1, use `hidsysGetButtonConfigRight`
    /// instead.
    ///
    /// Calls `hidsysLegacyGetButtonConfigRight`.
    pub fn legacy_button_config_right(
        &self,
        unique_pad_id: sys::HidsysUniquePadId,
    ) -> crate::Result<sys::HidsysButtonConfigRight> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut config: sys::HidsysButtonConfigRight = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::hidsysLegacyGetButtonConfigRight(unique_pad_id, &mut config) };
        crate::result::check(res)?;
        Ok(config)
    }

    /// Legacy IsButtonConfigEnabled.
    ///
    /// Only available on 10.0.0-10.2.0. On 11.0.0-17.0.1, use `hidsysIsButtonConfigEnabled`
    /// instead.
    ///
    /// Calls `hidsysLegacyIsButtonConfigEnabled`.
    pub fn legacy_is_button_config_enabled(
        &self,
        unique_pad_id: sys::HidsysUniquePadId,
    ) -> crate::Result<bool> {
        let mut out: bool = false;
        let res = unsafe { sys::hidsysLegacyIsButtonConfigEnabled(unique_pad_id, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Legacy IsButtonConfigSupported.
    ///
    /// Only available on 10.0.0-10.2.0. On 11.0.0-17.0.1, use `hidsysIsButtonConfigSupported`
    /// instead.
    ///
    /// Calls `hidsysLegacyIsButtonConfigSupported`.
    pub fn legacy_is_button_config_supported(
        &self,
        unique_pad_id: sys::HidsysUniquePadId,
    ) -> crate::Result<bool> {
        let mut out: bool = false;
        let res = unsafe { sys::hidsysLegacyIsButtonConfigSupported(unique_pad_id, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Legacy `SetButtonConfigEmbedded`.
    ///
    /// Only available on 10.0.0-10.2.0. On 11.0.0-17.0.1, use `hidsysSetButtonConfigEmbedded`
    /// instead.
    ///
    /// Calls `hidsysLegacySetButtonConfigEmbedded`.
    pub fn legacy_set_button_config_embedded(
        &self,
        unique_pad_id: sys::HidsysUniquePadId,
        config: &sys::HidsysButtonConfigEmbedded,
    ) -> crate::Result<()> {
        let res = unsafe { sys::hidsysLegacySetButtonConfigEmbedded(unique_pad_id, config) };
        crate::result::check(res)
    }

    /// Legacy `SetButtonConfigEnabled`.
    ///
    /// Only available on 10.0.0-10.2.0. On 11.0.0-17.0.1, use `hidsysSetButtonConfigEnabled`
    /// instead.
    ///
    /// Calls `hidsysLegacySetButtonConfigEnabled`.
    pub fn legacy_set_button_config_enabled(
        &self,
        unique_pad_id: sys::HidsysUniquePadId,
        flag: bool,
    ) -> crate::Result<()> {
        let res = unsafe { sys::hidsysLegacySetButtonConfigEnabled(unique_pad_id, flag) };
        crate::result::check(res)
    }

    /// Legacy `SetButtonConfigFull`.
    ///
    /// Only available on 10.0.0-10.2.0. On 11.0.0-17.0.1, use `hidsysSetButtonConfigFull`
    /// instead.
    ///
    /// Calls `hidsysLegacySetButtonConfigFull`.
    pub fn legacy_set_button_config_full(
        &self,
        unique_pad_id: sys::HidsysUniquePadId,
        config: &sys::HidsysButtonConfigFull,
    ) -> crate::Result<()> {
        let res = unsafe { sys::hidsysLegacySetButtonConfigFull(unique_pad_id, config) };
        crate::result::check(res)
    }

    /// Legacy `SetButtonConfigLeft`.
    ///
    /// Only available on 10.0.0-10.2.0. On 11.0.0-17.0.1, use `hidsysSetButtonConfigLeft`
    /// instead.
    ///
    /// Calls `hidsysLegacySetButtonConfigLeft`.
    pub fn legacy_set_button_config_left(
        &self,
        unique_pad_id: sys::HidsysUniquePadId,
        config: &sys::HidsysButtonConfigLeft,
    ) -> crate::Result<()> {
        let res = unsafe { sys::hidsysLegacySetButtonConfigLeft(unique_pad_id, config) };
        crate::result::check(res)
    }

    /// Legacy `SetButtonConfigRight`.
    ///
    /// Only available on 10.0.0-10.2.0. On 11.0.0-17.0.1, use `hidsysSetButtonConfigRight`
    /// instead.
    ///
    /// Calls `hidsysLegacySetButtonConfigRight`.
    pub fn legacy_set_button_config_right(
        &self,
        unique_pad_id: sys::HidsysUniquePadId,
        config: &sys::HidsysButtonConfigRight,
    ) -> crate::Result<()> {
        let res = unsafe { sys::hidsysLegacySetButtonConfigRight(unique_pad_id, config) };
        crate::result::check(res)
    }

    /// `SetAllCustomButtonConfigEnabled`.
    ///
    /// Only available on 10.0.0+.
    ///
    /// Calls `hidsysSetAllCustomButtonConfigEnabled`.
    pub fn set_all_custom_button_config_enabled(
        &self,
        applet_resource_user_id: sys::u64_,
        flag: bool,
    ) -> crate::Result<()> {
        let res =
            unsafe { sys::hidsysSetAllCustomButtonConfigEnabled(applet_resource_user_id, flag) };
        crate::result::check(res)
    }

    /// `SetAllDefaultButtonConfig`.
    ///
    /// Only available on 10.0.0+.
    ///
    /// Calls `hidsysSetAllDefaultButtonConfig`.
    pub fn set_all_default_button_config(&self) -> crate::Result<()> {
        let res = unsafe { sys::hidsysSetAllDefaultButtonConfig() };
        crate::result::check(res)
    }

    /// `SetButtonConfigEmbedded`.
    ///
    /// Only available on 11.0.0-17.0.1. On 10.0.0-10.2.0, use
    /// `hidsysLegacySetButtonConfigEmbedded` instead.
    ///
    /// Calls `hidsysSetButtonConfigEmbedded`.
    pub fn set_button_config_embedded(
        &self,
        config: &sys::HidsysButtonConfigEmbedded,
    ) -> crate::Result<()> {
        let res = unsafe { sys::hidsysSetButtonConfigEmbedded(config) };
        crate::result::check(res)
    }

    /// `SetButtonConfigEmbeddedEnabled`.
    ///
    /// Only available on 11.0.0-17.0.1.
    ///
    /// Calls `hidsysSetButtonConfigEmbeddedEnabled`.
    pub fn set_button_config_embedded_enabled(&self, flag: bool) -> crate::Result<()> {
        let res = unsafe { sys::hidsysSetButtonConfigEmbeddedEnabled(flag) };
        crate::result::check(res)
    }

    /// `SetButtonConfigEnabled`.
    ///
    /// Only available on 11.0.0-17.0.1. On 10.0.0-10.2.0, use
    /// `hidsysLegacySetButtonConfigEnabled` instead.
    ///
    /// Calls `hidsysSetButtonConfigEnabled`.
    pub fn set_button_config_enabled(
        &self,
        addr: sys::BtdrvAddress,
        flag: bool,
    ) -> crate::Result<()> {
        let res = unsafe { sys::hidsysSetButtonConfigEnabled(addr, flag) };
        crate::result::check(res)
    }

    /// `SetButtonConfigFull`.
    ///
    /// Only available on 11.0.0-17.0.1. On 10.0.0-10.2.0, use
    /// `hidsysLegacySetButtonConfigFull` instead.
    ///
    /// Calls `hidsysSetButtonConfigFull`.
    pub fn set_button_config_full(
        &self,
        addr: sys::BtdrvAddress,
        config: &sys::HidsysButtonConfigFull,
    ) -> crate::Result<()> {
        let res = unsafe { sys::hidsysSetButtonConfigFull(addr, config) };
        crate::result::check(res)
    }

    /// `SetButtonConfigLeft`.
    ///
    /// Only available on 11.0.0-17.0.1. On 10.0.0-10.2.0, use
    /// `hidsysLegacySetButtonConfigLeft` instead.
    ///
    /// Calls `hidsysSetButtonConfigLeft`.
    pub fn set_button_config_left(
        &self,
        addr: sys::BtdrvAddress,
        config: &sys::HidsysButtonConfigLeft,
    ) -> crate::Result<()> {
        let res = unsafe { sys::hidsysSetButtonConfigLeft(addr, config) };
        crate::result::check(res)
    }

    /// `SetButtonConfigRight`.
    ///
    /// Only available on 11.0.0-17.0.1. On 10.0.0-10.2.0, use
    /// `hidsysLegacySetButtonConfigRight` instead.
    ///
    /// Calls `hidsysSetButtonConfigRight`.
    pub fn set_button_config_right(
        &self,
        addr: sys::BtdrvAddress,
        config: &sys::HidsysButtonConfigRight,
    ) -> crate::Result<()> {
        let res = unsafe { sys::hidsysSetButtonConfigRight(addr, config) };
        crate::result::check(res)
    }

    /// `SetButtonConfigStorageEmbedded`.
    ///
    /// Only available on 11.0.0+.
    ///
    /// Calls `hidsysSetButtonConfigStorageEmbedded`.
    pub fn set_button_config_storage_embedded(
        &self,
        index: sys::s32,
        config: &sys::HidcfgButtonConfigEmbedded,
        name: &sys::HidcfgStorageName,
    ) -> crate::Result<()> {
        let res = unsafe { sys::hidsysSetButtonConfigStorageEmbedded(index, config, name) };
        crate::result::check(res)
    }

    /// `SetButtonConfigStorageEmbeddedDeprecated`.
    ///
    /// Only available on 10.0.0-12.1.0.
    ///
    /// Calls `hidsysSetButtonConfigStorageEmbeddedDeprecated`.
    pub fn set_button_config_storage_embedded_deprecated(
        &self,
        index: sys::s32,
        config: &sys::HidcfgButtonConfigEmbedded,
    ) -> crate::Result<()> {
        let res = unsafe { sys::hidsysSetButtonConfigStorageEmbeddedDeprecated(index, config) };
        crate::result::check(res)
    }

    /// `SetButtonConfigStorageFull`.
    ///
    /// Only available on 11.0.0+.
    ///
    /// Calls `hidsysSetButtonConfigStorageFull`.
    pub fn set_button_config_storage_full(
        &self,
        index: sys::s32,
        config: &sys::HidcfgButtonConfigFull,
        name: &sys::HidcfgStorageName,
    ) -> crate::Result<()> {
        let res = unsafe { sys::hidsysSetButtonConfigStorageFull(index, config, name) };
        crate::result::check(res)
    }

    /// `SetButtonConfigStorageFullDeprecated`.
    ///
    /// Only available on 10.0.0-12.1.0.
    ///
    /// Calls `hidsysSetButtonConfigStorageFullDeprecated`.
    pub fn set_button_config_storage_full_deprecated(
        &self,
        index: sys::s32,
        config: &sys::HidcfgButtonConfigFull,
    ) -> crate::Result<()> {
        let res = unsafe { sys::hidsysSetButtonConfigStorageFullDeprecated(index, config) };
        crate::result::check(res)
    }

    /// `SetButtonConfigStorageLeft`.
    ///
    /// Only available on 11.0.0+.
    ///
    /// Calls `hidsysSetButtonConfigStorageLeft`.
    pub fn set_button_config_storage_left(
        &self,
        index: sys::s32,
        config: &sys::HidcfgButtonConfigLeft,
        name: &sys::HidcfgStorageName,
    ) -> crate::Result<()> {
        let res = unsafe { sys::hidsysSetButtonConfigStorageLeft(index, config, name) };
        crate::result::check(res)
    }

    /// `SetButtonConfigStorageLeftDeprecated`.
    ///
    /// Only available on 10.0.0-12.1.0.
    ///
    /// Calls `hidsysSetButtonConfigStorageLeftDeprecated`.
    pub fn set_button_config_storage_left_deprecated(
        &self,
        index: sys::s32,
        config: &sys::HidcfgButtonConfigLeft,
    ) -> crate::Result<()> {
        let res = unsafe { sys::hidsysSetButtonConfigStorageLeftDeprecated(index, config) };
        crate::result::check(res)
    }

    /// `SetButtonConfigStorageRight`.
    ///
    /// Only available on 11.0.0+.
    ///
    /// Calls `hidsysSetButtonConfigStorageRight`.
    pub fn set_button_config_storage_right(
        &self,
        index: sys::s32,
        config: &sys::HidcfgButtonConfigRight,
        name: &sys::HidcfgStorageName,
    ) -> crate::Result<()> {
        let res = unsafe { sys::hidsysSetButtonConfigStorageRight(index, config, name) };
        crate::result::check(res)
    }

    /// `SetButtonConfigStorageRightDeprecated`.
    ///
    /// Only available on 10.0.0-12.1.0.
    ///
    /// Calls `hidsysSetButtonConfigStorageRightDeprecated`.
    pub fn set_button_config_storage_right_deprecated(
        &self,
        index: sys::s32,
        config: &sys::HidcfgButtonConfigRight,
    ) -> crate::Result<()> {
        let res = unsafe { sys::hidsysSetButtonConfigStorageRightDeprecated(index, config) };
        crate::result::check(res)
    }

    /// `SetHidButtonConfigEmbedded`.
    ///
    /// Only available on 10.0.0+.
    ///
    /// Calls `hidsysSetHidButtonConfigEmbedded`.
    pub fn set_hid_button_config_embedded(
        &self,
        unique_pad_id: sys::HidsysUniquePadId,
        config: &sys::HidcfgButtonConfigEmbedded,
    ) -> crate::Result<()> {
        let res = unsafe { sys::hidsysSetHidButtonConfigEmbedded(unique_pad_id, config) };
        crate::result::check(res)
    }

    /// `SetHidButtonConfigFull`.
    ///
    /// Only available on 10.0.0+.
    ///
    /// Calls `hidsysSetHidButtonConfigFull`.
    pub fn set_hid_button_config_full(
        &self,
        unique_pad_id: sys::HidsysUniquePadId,
        config: &sys::HidcfgButtonConfigFull,
    ) -> crate::Result<()> {
        let res = unsafe { sys::hidsysSetHidButtonConfigFull(unique_pad_id, config) };
        crate::result::check(res)
    }

    /// `SetHidButtonConfigLeft`.
    ///
    /// Only available on 10.0.0+.
    ///
    /// Calls `hidsysSetHidButtonConfigLeft`.
    pub fn set_hid_button_config_left(
        &self,
        unique_pad_id: sys::HidsysUniquePadId,
        config: &sys::HidcfgButtonConfigLeft,
    ) -> crate::Result<()> {
        let res = unsafe { sys::hidsysSetHidButtonConfigLeft(unique_pad_id, config) };
        crate::result::check(res)
    }

    /// `SetHidButtonConfigRight`.
    ///
    /// Only available on 10.0.0+.
    ///
    /// Calls `hidsysSetHidButtonConfigRight`.
    pub fn set_hid_button_config_right(
        &self,
        unique_pad_id: sys::HidsysUniquePadId,
        config: &sys::HidcfgButtonConfigRight,
    ) -> crate::Result<()> {
        let res = unsafe { sys::hidsysSetHidButtonConfigRight(unique_pad_id, config) };
        crate::result::check(res)
    }
}
