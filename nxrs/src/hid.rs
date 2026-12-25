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

use core::mem;
use crate::guard::Guard;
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
        if !HIDSYS_OPEN.acquire()
        {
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
        let res = unsafe {
            sys::hidsysGetUniquePadsFromNpad(id.0, out.as_mut_ptr(), count, &mut total)
        };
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
    pub fn disconnect_unique_pad(&self, unique_pad_id: sys::HidsysUniquePadId) -> crate::Result<()> {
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
        let res = unsafe {
            sys::hidsysIsFirmwareUpdateNeededForNotification(unique_pad_id, &mut out)
        };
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
pub fn keyboard_state_get_key(
    state: &sys::HidKeyboardState,
    key: sys::HidKeyboardKey,
) -> bool {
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
        // errors from unsupported styles.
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
        let res = unsafe {
            sys::hidGetSixAxisSensorFusionParameters(handle, &mut unk0, &mut unk1)
        };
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
    pub fn is_six_axis_at_rest(
        &self,
        handle: sys::HidSixAxisSensorHandle,
    ) -> crate::Result<bool> {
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
        let res = unsafe {
            sys::hidIsFirmwareUpdateAvailableForSixAxisSensor(handle, &mut out)
        };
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
            sys::hidSetSupportedNpadIdType(
                ids.as_ptr().cast::<sys::HidNpadIdType>(),
                ids.len(),
            )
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
    pub fn handheld_activation_mode(
        &self,
    ) -> crate::Result<sys::HidNpadHandheldActivationMode> {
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
        // unsupported styles as an error.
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
        assert_eq!(handles.len(), values.len(), "handle and value counts differ");
        assert!(
            handles.len() <= i32::MAX as usize,
            "vibration entry count is too large"
        );
        // SAFETY: both slices are readable for their lengths and the count is
        // passed to libnx.
        let res = unsafe {
            sys::hidSendVibrationValues(handles.as_ptr(), values.as_ptr(), handles.len() as sys::s32)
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
pub fn hid_acquire_npad_style_set_update_event_handle(id: sys::HidNpadIdType, out_event: &mut sys::Event, autoclear: bool) -> crate::Result<()> {
    let res = unsafe { sys::hidAcquireNpadStyleSetUpdateEventHandle(id, out_event, autoclear) };
    crate::result::check(res)
}
pub fn hid_acquire_palma_operation_complete_event(handle: sys::HidPalmaConnectionHandle, out_event: &mut sys::Event, autoclear: bool) -> crate::Result<()> {
    let res = unsafe { sys::hidAcquirePalmaOperationCompleteEvent(handle, out_event, autoclear) };
    crate::result::check(res)
}
pub fn hid_cancel_write_palma_wave_entry(handle: sys::HidPalmaConnectionHandle) -> crate::Result<()> {
    let res = unsafe { sys::hidCancelWritePalmaWaveEntry(handle) };
    crate::result::check(res)
}
pub fn hid_enable_palma_boost_mode(flag: bool) -> crate::Result<()> {
    let res = unsafe { sys::hidEnablePalmaBoostMode(flag) };
    crate::result::check(res)
}
pub fn hid_enable_palma_step(handle: sys::HidPalmaConnectionHandle, flag: bool) -> crate::Result<()> {
    let res = unsafe { sys::hidEnablePalmaStep(handle, flag) };
    crate::result::check(res)
}
pub fn hid_exit() {
    unsafe { sys::hidExit() };
}
pub fn hid_finalize_seven_six_axis_sensor() -> crate::Result<()> {
    let res = unsafe { sys::hidFinalizeSevenSixAxisSensor() };
    crate::result::check(res)
}
pub fn hid_get_capture_button_states(states: &mut sys::HidCaptureButtonState, count: usize) -> usize {
    unsafe { sys::hidGetCaptureButtonStates(states, count) }
}
pub fn hid_get_gesture_states(states: &mut sys::HidGestureState, count: usize) -> usize {
    unsafe { sys::hidGetGestureStates(states, count) }
}
pub fn hid_get_gyro_bias(out: &mut sys::UtilFloat3) -> crate::Result<()> {
    let res = unsafe { sys::hidGetGyroBias(out) };
    crate::result::check(res)
}
pub fn hid_get_home_button_states(states: &mut sys::HidHomeButtonState, count: usize) -> usize {
    unsafe { sys::hidGetHomeButtonStates(states, count) }
}
pub fn hid_get_npad_states_handheld_lark(id: sys::HidNpadIdType, states: &mut sys::HidNpadHandheldLarkState, count: usize) -> usize {
    unsafe { sys::hidGetNpadStatesHandheldLark(id, states, count) }
}
pub fn hid_get_npad_states_lager(id: sys::HidNpadIdType, states: &mut sys::HidNpadLagerState, count: usize) -> usize {
    unsafe { sys::hidGetNpadStatesLager(id, states, count) }
}
pub fn hid_get_npad_states_lark(id: sys::HidNpadIdType, states: &mut sys::HidNpadLarkState, count: usize) -> usize {
    unsafe { sys::hidGetNpadStatesLark(id, states, count) }
}
pub fn hid_get_npad_states_lucia(id: sys::HidNpadIdType, states: &mut sys::HidNpadLuciaState, count: usize) -> usize {
    unsafe { sys::hidGetNpadStatesLucia(id, states, count) }
}
pub fn hid_get_npad_states_palma(id: sys::HidNpadIdType, states: &mut sys::HidNpadPalmaState, count: usize) -> usize {
    unsafe { sys::hidGetNpadStatesPalma(id, states, count) }
}
pub fn hid_get_palma_bluetooth_address(handle: sys::HidPalmaConnectionHandle, out: &mut sys::BtdrvAddress) -> crate::Result<()> {
    let res = unsafe { sys::hidGetPalmaBluetoothAddress(handle, out) };
    crate::result::check(res)
}
pub fn hid_get_palma_connection_handle(id: sys::HidNpadIdType, out: &mut sys::HidPalmaConnectionHandle) -> crate::Result<()> {
    let res = unsafe { sys::hidGetPalmaConnectionHandle(id, out) };
    crate::result::check(res)
}
pub fn hid_get_palma_data_base_identification_version(handle: sys::HidPalmaConnectionHandle) -> crate::Result<()> {
    let res = unsafe { sys::hidGetPalmaDataBaseIdentificationVersion(handle) };
    crate::result::check(res)
}
pub fn hid_get_palma_operation_info(handle: sys::HidPalmaConnectionHandle, out: &mut sys::HidPalmaOperationInfo) -> crate::Result<()> {
    let res = unsafe { sys::hidGetPalmaOperationInfo(handle, out) };
    crate::result::check(res)
}
pub fn hid_get_sensor_fusion_error(out: &mut f32) -> crate::Result<()> {
    let res = unsafe { sys::hidGetSensorFusionError(out) };
    crate::result::check(res)
}
pub fn hid_get_service_session() -> *mut sys::Service {
    unsafe { sys::hidGetServiceSession() }
}
pub fn hid_get_seven_six_axis_sensor_fusion_strength(strength: &mut f32) -> crate::Result<()> {
    let res = unsafe { sys::hidGetSevenSixAxisSensorFusionStrength(strength) };
    crate::result::check(res)
}
pub fn hid_get_seven_six_axis_sensor_states(states: &mut sys::HidSevenSixAxisSensorState, count: usize, total_out: &mut usize) -> crate::Result<()> {
    let res = unsafe { sys::hidGetSevenSixAxisSensorStates(states, count, total_out) };
    crate::result::check(res)
}
pub fn hid_get_sharedmem_addr() -> *mut core::ffi::c_void {
    unsafe { sys::hidGetSharedmemAddr() }
}

pub fn hid_initialize_touch_screen() {
    unsafe { sys::hidInitializeTouchScreen(); }
}
pub fn hid_get_sleep_button_states(states: &mut sys::HidSleepButtonState, count: usize) -> usize {
    unsafe { sys::hidGetSleepButtonStates(states, count) }
}
pub fn hid_initialize() -> crate::Result<()> {
    let res = unsafe { sys::hidInitialize() };
    crate::result::check(res)
}
pub fn hid_initialize_gesture() {
    unsafe { sys::hidInitializeGesture() };
}
pub fn hid_initialize_palma(handle: sys::HidPalmaConnectionHandle) -> crate::Result<()> {
    let res = unsafe { sys::hidInitializePalma(handle) };
    crate::result::check(res)
}
pub fn hid_initialize_seven_six_axis_sensor() -> crate::Result<()> {
    let res = unsafe { sys::hidInitializeSevenSixAxisSensor() };
    crate::result::check(res)
}
pub fn hid_is_seven_six_axis_sensor_at_rest(out: &mut bool) -> crate::Result<()> {
    let res = unsafe { sys::hidIsSevenSixAxisSensorAtRest(out) };
    crate::result::check(res)
}
pub fn hid_pair_palma(handle: sys::HidPalmaConnectionHandle) -> crate::Result<()> {
    let res = unsafe { sys::hidPairPalma(handle) };
    crate::result::check(res)
}
pub fn hid_play_palma_activity(handle: sys::HidPalmaConnectionHandle, val: sys::u16_) -> crate::Result<()> {
    let res = unsafe { sys::hidPlayPalmaActivity(handle, val) };
    crate::result::check(res)
}
pub fn hid_read_palma_application_section(handle: sys::HidPalmaConnectionHandle, inval0: sys::s32, size: sys::u64_) -> crate::Result<()> {
    let res = unsafe { sys::hidReadPalmaApplicationSection(handle, inval0, size) };
    crate::result::check(res)
}
pub fn hid_read_palma_play_log(handle: sys::HidPalmaConnectionHandle, unk: sys::u16_) -> crate::Result<()> {
    let res = unsafe { sys::hidReadPalmaPlayLog(handle, unk) };
    crate::result::check(res)
}
pub fn hid_read_palma_step(handle: sys::HidPalmaConnectionHandle) -> crate::Result<()> {
    let res = unsafe { sys::hidReadPalmaStep(handle) };
    crate::result::check(res)
}
pub fn hid_read_palma_unique_code(handle: sys::HidPalmaConnectionHandle) -> crate::Result<()> {
    let res = unsafe { sys::hidReadPalmaUniqueCode(handle) };
    crate::result::check(res)
}
pub fn hid_reset_palma_play_log(handle: sys::HidPalmaConnectionHandle, unk: sys::u16_) -> crate::Result<()> {
    let res = unsafe { sys::hidResetPalmaPlayLog(handle, unk) };
    crate::result::check(res)
}
pub fn hid_reset_palma_step(handle: sys::HidPalmaConnectionHandle) -> crate::Result<()> {
    let res = unsafe { sys::hidResetPalmaStep(handle) };
    crate::result::check(res)
}
pub fn hid_reset_seven_six_axis_sensor_timestamp() -> crate::Result<()> {
    let res = unsafe { sys::hidResetSevenSixAxisSensorTimestamp() };
    crate::result::check(res)
}
pub fn hid_send_keyboard_lock_key_event(events: sys::u32_) -> crate::Result<()> {
    let res = unsafe { sys::hidSendKeyboardLockKeyEvent(events) };
    crate::result::check(res)
}
pub fn hid_set_disallowed_palma_connection(addrs: &sys::BtdrvAddress, count: sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::hidSetDisallowedPalmaConnection(addrs, count) };
    crate::result::check(res)
}
pub fn hid_set_is_palma_all_connectable(flag: bool) -> crate::Result<()> {
    let res = unsafe { sys::hidSetIsPalmaAllConnectable(flag) };
    crate::result::check(res)
}
pub fn hid_set_is_palma_paired_connectable(flag: bool) -> crate::Result<()> {
    let res = unsafe { sys::hidSetIsPalmaPairedConnectable(flag) };
    crate::result::check(res)
}
pub fn hid_set_palma_data_base_identification_version(handle: sys::HidPalmaConnectionHandle, version: sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::hidSetPalmaDataBaseIdentificationVersion(handle, version) };
    crate::result::check(res)
}
pub fn hid_set_palma_fr_mode_type(handle: sys::HidPalmaConnectionHandle, type_: sys::HidPalmaFrModeType) -> crate::Result<()> {
    let res = unsafe { sys::hidSetPalmaFrModeType(handle, type_) };
    crate::result::check(res)
}
pub fn hid_set_palma_unique_code_invalid(handle: sys::HidPalmaConnectionHandle) -> crate::Result<()> {
    let res = unsafe { sys::hidSetPalmaUniqueCodeInvalid(handle) };
    crate::result::check(res)
}
pub fn hid_set_seven_six_axis_sensor_fusion_strength(strength: f32) -> crate::Result<()> {
    let res = unsafe { sys::hidSetSevenSixAxisSensorFusionStrength(strength) };
    crate::result::check(res)
}
pub fn hid_start_seven_six_axis_sensor() -> crate::Result<()> {
    let res = unsafe { sys::hidStartSevenSixAxisSensor() };
    crate::result::check(res)
}
pub fn hid_stop_seven_six_axis_sensor() -> crate::Result<()> {
    let res = unsafe { sys::hidStopSevenSixAxisSensor() };
    crate::result::check(res)
}
pub fn hid_suspend_palma_feature(handle: sys::HidPalmaConnectionHandle, features: sys::u32_) -> crate::Result<()> {
    let res = unsafe { sys::hidSuspendPalmaFeature(handle, features) };
    crate::result::check(res)
}
pub fn hid_write_palma_activity_entry(handle: sys::HidPalmaConnectionHandle, unk: sys::u16_, entry: &sys::HidPalmaActivityEntry) -> crate::Result<()> {
    let res = unsafe { sys::hidWritePalmaActivityEntry(handle, unk, entry) };
    crate::result::check(res)
}
pub fn hid_write_palma_application_section(handle: sys::HidPalmaConnectionHandle, inval0: sys::s32, size: sys::u64_, buf: &sys::HidPalmaApplicationSectionAccessBuffer) -> crate::Result<()> {
    let res = unsafe { sys::hidWritePalmaApplicationSection(handle, inval0, size, buf) };
    crate::result::check(res)
}
/// Writes a Palma RGB LED pattern entry.
///
/// Calls `hidWritePalmaRgbLedPatternEntry`. libnx copies the input
/// buffer while it builds the request.
pub fn hid_write_palma_rgb_led_pattern_entry(
    handle: sys::HidPalmaConnectionHandle,
    unk: sys::u16_,
    buffer: &[u8],
) -> crate::Result<()> {
    let res = unsafe {
        sys::hidWritePalmaRgbLedPatternEntry(handle, unk, buffer.as_ptr().cast(), buffer.len())
    };
    crate::result::check(res)
}
/// Writes a Palma wave entry from a TransferMemory buffer.
///
///
/// # Safety
///
/// `buffer` must be valid, 0x1000-byte aligned, and point to at least
/// `tmem_size` writable bytes. `tmem_size` must be a non-zero multiple of
/// 0x1000, and `size` must not exceed it. The operation is asynchronous:
/// `buffer` must stay alive until `hidGetPalmaOperationInfo` reports
/// completion, and the buffer must be the same TransferMemory for the whole
/// operation or already registered as required by libnx.
pub unsafe fn hid_write_palma_wave_entry(
    handle: sys::HidPalmaConnectionHandle,
    wave_set: sys::HidPalmaWaveSet,
    unk: sys::u16_,
    buffer: *mut core::ffi::c_void,
    tmem_size: usize,
    size: usize,
) -> crate::Result<()> {
    // SAFETY: the caller guarantees the TransferMemory buffer, alignment,
    // size, and lifetime requirements.
    let res = unsafe {
        sys::hidWritePalmaWaveEntry(handle, wave_set, unk, buffer, tmem_size, size)
    };
    crate::result::check(res)
}
pub fn hidsys_acquire_capture_button_event_handle(out_event: &mut sys::Event, autoclear: bool) -> crate::Result<()> {
    let res = unsafe { sys::hidsysAcquireCaptureButtonEventHandle(out_event, autoclear) };
    crate::result::check(res)
}
pub fn hidsys_acquire_home_button_event_handle(out_event: &mut sys::Event, autoclear: bool) -> crate::Result<()> {
    let res = unsafe { sys::hidsysAcquireHomeButtonEventHandle(out_event, autoclear) };
    crate::result::check(res)
}
pub fn hidsys_acquire_joy_detach_on_bluetooth_off_event_handle(out_event: &mut sys::Event, autoclear: bool) -> crate::Result<()> {
    let res = unsafe { sys::hidsysAcquireJoyDetachOnBluetoothOffEventHandle(out_event, autoclear) };
    crate::result::check(res)
}
pub fn hidsys_acquire_sleep_button_event_handle(out_event: &mut sys::Event, autoclear: bool) -> crate::Result<()> {
    let res = unsafe { sys::hidsysAcquireSleepButtonEventHandle(out_event, autoclear) };
    crate::result::check(res)
}
pub fn hidsys_acquire_unique_pad_connection_event_handle(out_event: &mut sys::Event) -> crate::Result<()> {
    let res = unsafe { sys::hidsysAcquireUniquePadConnectionEventHandle(out_event) };
    crate::result::check(res)
}
pub fn hidsys_delete_button_config(addr: sys::BtdrvAddress) -> crate::Result<()> {
    let res = unsafe { sys::hidsysDeleteButtonConfig(addr) };
    crate::result::check(res)
}
pub fn hidsys_delete_button_config_embedded() -> crate::Result<()> {
    let res = unsafe { sys::hidsysDeleteButtonConfigEmbedded() };
    crate::result::check(res)
}
pub fn hidsys_delete_button_config_storage_embedded(index: sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::hidsysDeleteButtonConfigStorageEmbedded(index) };
    crate::result::check(res)
}
pub fn hidsys_delete_button_config_storage_full(index: sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::hidsysDeleteButtonConfigStorageFull(index) };
    crate::result::check(res)
}
pub fn hidsys_delete_button_config_storage_left(index: sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::hidsysDeleteButtonConfigStorageLeft(index) };
    crate::result::check(res)
}
pub fn hidsys_delete_button_config_storage_right(index: sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::hidsysDeleteButtonConfigStorageRight(index) };
    crate::result::check(res)
}
pub fn hidsys_get_button_config_embedded(config: &mut sys::HidsysButtonConfigEmbedded) -> crate::Result<()> {
    let res = unsafe { sys::hidsysGetButtonConfigEmbedded(config) };
    crate::result::check(res)
}
pub fn hidsys_get_button_config_full(addr: sys::BtdrvAddress, config: &mut sys::HidsysButtonConfigFull) -> crate::Result<()> {
    let res = unsafe { sys::hidsysGetButtonConfigFull(addr, config) };
    crate::result::check(res)
}
pub fn hidsys_get_button_config_left(addr: sys::BtdrvAddress, config: &mut sys::HidsysButtonConfigLeft) -> crate::Result<()> {
    let res = unsafe { sys::hidsysGetButtonConfigLeft(addr, config) };
    crate::result::check(res)
}
pub fn hidsys_get_button_config_right(addr: sys::BtdrvAddress, config: &mut sys::HidsysButtonConfigRight) -> crate::Result<()> {
    let res = unsafe { sys::hidsysGetButtonConfigRight(addr, config) };
    crate::result::check(res)
}
pub fn hidsys_get_button_config_storage_embedded(index: sys::s32, config: &mut sys::HidcfgButtonConfigEmbedded, name: &mut sys::HidcfgStorageName) -> crate::Result<()> {
    let res = unsafe { sys::hidsysGetButtonConfigStorageEmbedded(index, config, name) };
    crate::result::check(res)
}
pub fn hidsys_get_button_config_storage_embedded_deprecated(index: sys::s32, config: &mut sys::HidcfgButtonConfigEmbedded) -> crate::Result<()> {
    let res = unsafe { sys::hidsysGetButtonConfigStorageEmbeddedDeprecated(index, config) };
    crate::result::check(res)
}
pub fn hidsys_get_button_config_storage_full(index: sys::s32, config: &mut sys::HidcfgButtonConfigFull, name: &mut sys::HidcfgStorageName) -> crate::Result<()> {
    let res = unsafe { sys::hidsysGetButtonConfigStorageFull(index, config, name) };
    crate::result::check(res)
}
pub fn hidsys_get_button_config_storage_full_deprecated(index: sys::s32, config: &mut sys::HidcfgButtonConfigFull) -> crate::Result<()> {
    let res = unsafe { sys::hidsysGetButtonConfigStorageFullDeprecated(index, config) };
    crate::result::check(res)
}
pub fn hidsys_get_button_config_storage_left(index: sys::s32, config: &mut sys::HidcfgButtonConfigLeft, name: &mut sys::HidcfgStorageName) -> crate::Result<()> {
    let res = unsafe { sys::hidsysGetButtonConfigStorageLeft(index, config, name) };
    crate::result::check(res)
}
pub fn hidsys_get_button_config_storage_left_deprecated(index: sys::s32, config: &mut sys::HidcfgButtonConfigLeft) -> crate::Result<()> {
    let res = unsafe { sys::hidsysGetButtonConfigStorageLeftDeprecated(index, config) };
    crate::result::check(res)
}
pub fn hidsys_get_button_config_storage_right(index: sys::s32, config: &mut sys::HidcfgButtonConfigRight, name: &mut sys::HidcfgStorageName) -> crate::Result<()> {
    let res = unsafe { sys::hidsysGetButtonConfigStorageRight(index, config, name) };
    crate::result::check(res)
}
pub fn hidsys_get_button_config_storage_right_deprecated(index: sys::s32, config: &mut sys::HidcfgButtonConfigRight) -> crate::Result<()> {
    let res = unsafe { sys::hidsysGetButtonConfigStorageRightDeprecated(index, config) };
    crate::result::check(res)
}
pub fn hidsys_get_hid_button_config_embedded(unique_pad_id: sys::HidsysUniquePadId, config: &mut sys::HidcfgButtonConfigEmbedded) -> crate::Result<()> {
    let res = unsafe { sys::hidsysGetHidButtonConfigEmbedded(unique_pad_id, config) };
    crate::result::check(res)
}
pub fn hidsys_get_hid_button_config_full(unique_pad_id: sys::HidsysUniquePadId, config: &mut sys::HidcfgButtonConfigFull) -> crate::Result<()> {
    let res = unsafe { sys::hidsysGetHidButtonConfigFull(unique_pad_id, config) };
    crate::result::check(res)
}
pub fn hidsys_get_hid_button_config_left(unique_pad_id: sys::HidsysUniquePadId, config: &mut sys::HidcfgButtonConfigLeft) -> crate::Result<()> {
    let res = unsafe { sys::hidsysGetHidButtonConfigLeft(unique_pad_id, config) };
    crate::result::check(res)
}
pub fn hidsys_get_hid_button_config_right(unique_pad_id: sys::HidsysUniquePadId, config: &mut sys::HidcfgButtonConfigRight) -> crate::Result<()> {
    let res = unsafe { sys::hidsysGetHidButtonConfigRight(unique_pad_id, config) };
    crate::result::check(res)
}
pub fn hidsys_get_service_session() -> *mut sys::Service {
    unsafe { sys::hidsysGetServiceSession() }
}
pub fn hidsys_is_any_custom_button_config_enabled(out: &mut bool) -> crate::Result<()> {
    let res = unsafe { sys::hidsysIsAnyCustomButtonConfigEnabled(out) };
    crate::result::check(res)
}
pub fn hidsys_is_button_config_embedded_enabled(out: &mut bool) -> crate::Result<()> {
    let res = unsafe { sys::hidsysIsButtonConfigEmbeddedEnabled(out) };
    crate::result::check(res)
}
pub fn hidsys_is_button_config_embedded_supported(out: &mut bool) -> crate::Result<()> {
    let res = unsafe { sys::hidsysIsButtonConfigEmbeddedSupported(out) };
    crate::result::check(res)
}
pub fn hidsys_is_button_config_enabled(addr: sys::BtdrvAddress, out: &mut bool) -> crate::Result<()> {
    let res = unsafe { sys::hidsysIsButtonConfigEnabled(addr, out) };
    crate::result::check(res)
}
pub fn hidsys_is_button_config_storage_embedded_empty(index: sys::s32, out: &mut bool) -> crate::Result<()> {
    let res = unsafe { sys::hidsysIsButtonConfigStorageEmbeddedEmpty(index, out) };
    crate::result::check(res)
}
pub fn hidsys_is_button_config_storage_full_empty(index: sys::s32, out: &mut bool) -> crate::Result<()> {
    let res = unsafe { sys::hidsysIsButtonConfigStorageFullEmpty(index, out) };
    crate::result::check(res)
}
pub fn hidsys_is_button_config_storage_left_empty(index: sys::s32, out: &mut bool) -> crate::Result<()> {
    let res = unsafe { sys::hidsysIsButtonConfigStorageLeftEmpty(index, out) };
    crate::result::check(res)
}
pub fn hidsys_is_button_config_storage_right_empty(index: sys::s32, out: &mut bool) -> crate::Result<()> {
    let res = unsafe { sys::hidsysIsButtonConfigStorageRightEmpty(index, out) };
    crate::result::check(res)
}
pub fn hidsys_is_button_config_supported(addr: sys::BtdrvAddress, out: &mut bool) -> crate::Result<()> {
    let res = unsafe { sys::hidsysIsButtonConfigSupported(addr, out) };
    crate::result::check(res)
}
pub fn hidsys_is_custom_button_config_supported(unique_pad_id: sys::HidsysUniquePadId, out: &mut bool) -> crate::Result<()> {
    let res = unsafe { sys::hidsysIsCustomButtonConfigSupported(unique_pad_id, out) };
    crate::result::check(res)
}
pub fn hidsys_is_default_button_config_embedded(config: &sys::HidcfgButtonConfigEmbedded, out: &mut bool) -> crate::Result<()> {
    let res = unsafe { sys::hidsysIsDefaultButtonConfigEmbedded(config, out) };
    crate::result::check(res)
}
pub fn hidsys_is_default_button_config_full(config: &sys::HidcfgButtonConfigFull, out: &mut bool) -> crate::Result<()> {
    let res = unsafe { sys::hidsysIsDefaultButtonConfigFull(config, out) };
    crate::result::check(res)
}
pub fn hidsys_is_default_button_config_left(config: &sys::HidcfgButtonConfigLeft, out: &mut bool) -> crate::Result<()> {
    let res = unsafe { sys::hidsysIsDefaultButtonConfigLeft(config, out) };
    crate::result::check(res)
}
pub fn hidsys_is_default_button_config_right(config: &sys::HidcfgButtonConfigRight, out: &mut bool) -> crate::Result<()> {
    let res = unsafe { sys::hidsysIsDefaultButtonConfigRight(config, out) };
    crate::result::check(res)
}
pub fn hidsys_is_using_custom_button_config(unique_pad_id: sys::HidsysUniquePadId, out: &mut bool) -> crate::Result<()> {
    let res = unsafe { sys::hidsysIsUsingCustomButtonConfig(unique_pad_id, out) };
    crate::result::check(res)
}
pub fn hidsys_legacy_delete_button_config(unique_pad_id: sys::HidsysUniquePadId) -> crate::Result<()> {
    let res = unsafe { sys::hidsysLegacyDeleteButtonConfig(unique_pad_id) };
    crate::result::check(res)
}
pub fn hidsys_legacy_get_button_config_embedded(unique_pad_id: sys::HidsysUniquePadId, config: &mut sys::HidsysButtonConfigEmbedded) -> crate::Result<()> {
    let res = unsafe { sys::hidsysLegacyGetButtonConfigEmbedded(unique_pad_id, config) };
    crate::result::check(res)
}
pub fn hidsys_legacy_get_button_config_full(unique_pad_id: sys::HidsysUniquePadId, config: &mut sys::HidsysButtonConfigFull) -> crate::Result<()> {
    let res = unsafe { sys::hidsysLegacyGetButtonConfigFull(unique_pad_id, config) };
    crate::result::check(res)
}
pub fn hidsys_legacy_get_button_config_left(unique_pad_id: sys::HidsysUniquePadId, config: &mut sys::HidsysButtonConfigLeft) -> crate::Result<()> {
    let res = unsafe { sys::hidsysLegacyGetButtonConfigLeft(unique_pad_id, config) };
    crate::result::check(res)
}
pub fn hidsys_legacy_get_button_config_right(unique_pad_id: sys::HidsysUniquePadId, config: &mut sys::HidsysButtonConfigRight) -> crate::Result<()> {
    let res = unsafe { sys::hidsysLegacyGetButtonConfigRight(unique_pad_id, config) };
    crate::result::check(res)
}
pub fn hidsys_legacy_is_button_config_enabled(unique_pad_id: sys::HidsysUniquePadId, out: &mut bool) -> crate::Result<()> {
    let res = unsafe { sys::hidsysLegacyIsButtonConfigEnabled(unique_pad_id, out) };
    crate::result::check(res)
}
pub fn hidsys_legacy_is_button_config_supported(unique_pad_id: sys::HidsysUniquePadId, out: &mut bool) -> crate::Result<()> {
    let res = unsafe { sys::hidsysLegacyIsButtonConfigSupported(unique_pad_id, out) };
    crate::result::check(res)
}
pub fn hidsys_legacy_set_button_config_embedded(unique_pad_id: sys::HidsysUniquePadId, config: &sys::HidsysButtonConfigEmbedded) -> crate::Result<()> {
    let res = unsafe { sys::hidsysLegacySetButtonConfigEmbedded(unique_pad_id, config) };
    crate::result::check(res)
}
pub fn hidsys_legacy_set_button_config_enabled(unique_pad_id: sys::HidsysUniquePadId, flag: bool) -> crate::Result<()> {
    let res = unsafe { sys::hidsysLegacySetButtonConfigEnabled(unique_pad_id, flag) };
    crate::result::check(res)
}
pub fn hidsys_legacy_set_button_config_full(unique_pad_id: sys::HidsysUniquePadId, config: &sys::HidsysButtonConfigFull) -> crate::Result<()> {
    let res = unsafe { sys::hidsysLegacySetButtonConfigFull(unique_pad_id, config) };
    crate::result::check(res)
}
pub fn hidsys_legacy_set_button_config_left(unique_pad_id: sys::HidsysUniquePadId, config: &sys::HidsysButtonConfigLeft) -> crate::Result<()> {
    let res = unsafe { sys::hidsysLegacySetButtonConfigLeft(unique_pad_id, config) };
    crate::result::check(res)
}
pub fn hidsys_legacy_set_button_config_right(unique_pad_id: sys::HidsysUniquePadId, config: &sys::HidsysButtonConfigRight) -> crate::Result<()> {
    let res = unsafe { sys::hidsysLegacySetButtonConfigRight(unique_pad_id, config) };
    crate::result::check(res)
}
pub fn hidsys_set_all_custom_button_config_enabled(_applet_resource_user_id: sys::u64_, flag: bool) -> crate::Result<()> {
    let res = unsafe { sys::hidsysSetAllCustomButtonConfigEnabled(_applet_resource_user_id, flag) };
    crate::result::check(res)
}
pub fn hidsys_set_all_default_button_config() -> crate::Result<()> {
    let res = unsafe { sys::hidsysSetAllDefaultButtonConfig() };
    crate::result::check(res)
}
pub fn hidsys_set_button_config_embedded(config: &sys::HidsysButtonConfigEmbedded) -> crate::Result<()> {
    let res = unsafe { sys::hidsysSetButtonConfigEmbedded(config) };
    crate::result::check(res)
}
pub fn hidsys_set_button_config_embedded_enabled(flag: bool) -> crate::Result<()> {
    let res = unsafe { sys::hidsysSetButtonConfigEmbeddedEnabled(flag) };
    crate::result::check(res)
}
pub fn hidsys_set_button_config_enabled(addr: sys::BtdrvAddress, flag: bool) -> crate::Result<()> {
    let res = unsafe { sys::hidsysSetButtonConfigEnabled(addr, flag) };
    crate::result::check(res)
}
pub fn hidsys_set_button_config_full(addr: sys::BtdrvAddress, config: &sys::HidsysButtonConfigFull) -> crate::Result<()> {
    let res = unsafe { sys::hidsysSetButtonConfigFull(addr, config) };
    crate::result::check(res)
}
pub fn hidsys_set_button_config_left(addr: sys::BtdrvAddress, config: &sys::HidsysButtonConfigLeft) -> crate::Result<()> {
    let res = unsafe { sys::hidsysSetButtonConfigLeft(addr, config) };
    crate::result::check(res)
}
pub fn hidsys_set_button_config_right(addr: sys::BtdrvAddress, config: &sys::HidsysButtonConfigRight) -> crate::Result<()> {
    let res = unsafe { sys::hidsysSetButtonConfigRight(addr, config) };
    crate::result::check(res)
}
pub fn hidsys_set_button_config_storage_embedded(index: sys::s32, config: &sys::HidcfgButtonConfigEmbedded, name: &sys::HidcfgStorageName) -> crate::Result<()> {
    let res = unsafe { sys::hidsysSetButtonConfigStorageEmbedded(index, config, name) };
    crate::result::check(res)
}
pub fn hidsys_set_button_config_storage_embedded_deprecated(index: sys::s32, config: &sys::HidcfgButtonConfigEmbedded) -> crate::Result<()> {
    let res = unsafe { sys::hidsysSetButtonConfigStorageEmbeddedDeprecated(index, config) };
    crate::result::check(res)
}
pub fn hidsys_set_button_config_storage_full(index: sys::s32, config: &sys::HidcfgButtonConfigFull, name: &sys::HidcfgStorageName) -> crate::Result<()> {
    let res = unsafe { sys::hidsysSetButtonConfigStorageFull(index, config, name) };
    crate::result::check(res)
}
pub fn hidsys_set_button_config_storage_full_deprecated(index: sys::s32, config: &sys::HidcfgButtonConfigFull) -> crate::Result<()> {
    let res = unsafe { sys::hidsysSetButtonConfigStorageFullDeprecated(index, config) };
    crate::result::check(res)
}
pub fn hidsys_set_button_config_storage_left(index: sys::s32, config: &sys::HidcfgButtonConfigLeft, name: &sys::HidcfgStorageName) -> crate::Result<()> {
    let res = unsafe { sys::hidsysSetButtonConfigStorageLeft(index, config, name) };
    crate::result::check(res)
}
pub fn hidsys_set_button_config_storage_left_deprecated(index: sys::s32, config: &sys::HidcfgButtonConfigLeft) -> crate::Result<()> {
    let res = unsafe { sys::hidsysSetButtonConfigStorageLeftDeprecated(index, config) };
    crate::result::check(res)
}
pub fn hidsys_set_button_config_storage_right(index: sys::s32, config: &sys::HidcfgButtonConfigRight, name: &sys::HidcfgStorageName) -> crate::Result<()> {
    let res = unsafe { sys::hidsysSetButtonConfigStorageRight(index, config, name) };
    crate::result::check(res)
}
pub fn hidsys_set_button_config_storage_right_deprecated(index: sys::s32, config: &sys::HidcfgButtonConfigRight) -> crate::Result<()> {
    let res = unsafe { sys::hidsysSetButtonConfigStorageRightDeprecated(index, config) };
    crate::result::check(res)
}
pub fn hidsys_set_hid_button_config_embedded(unique_pad_id: sys::HidsysUniquePadId, config: &sys::HidcfgButtonConfigEmbedded) -> crate::Result<()> {
    let res = unsafe { sys::hidsysSetHidButtonConfigEmbedded(unique_pad_id, config) };
    crate::result::check(res)
}
pub fn hidsys_set_hid_button_config_full(unique_pad_id: sys::HidsysUniquePadId, config: &sys::HidcfgButtonConfigFull) -> crate::Result<()> {
    let res = unsafe { sys::hidsysSetHidButtonConfigFull(unique_pad_id, config) };
    crate::result::check(res)
}
pub fn hidsys_set_hid_button_config_left(unique_pad_id: sys::HidsysUniquePadId, config: &sys::HidcfgButtonConfigLeft) -> crate::Result<()> {
    let res = unsafe { sys::hidsysSetHidButtonConfigLeft(unique_pad_id, config) };
    crate::result::check(res)
}
pub fn hidsys_set_hid_button_config_right(unique_pad_id: sys::HidsysUniquePadId, config: &sys::HidcfgButtonConfigRight) -> crate::Result<()> {
    let res = unsafe { sys::hidsysSetHidButtonConfigRight(unique_pad_id, config) };
    crate::result::check(res)
}
