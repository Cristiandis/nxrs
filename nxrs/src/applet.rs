//! Applet lifecycle and state.
//!
//! libnx initializes the applet service before `main` runs. This module wraps
//! the applet main loop and the applet state queries from
//! `switch/services/applet.h`. A typical homebrew program loops while
//! [`main_loop`] returns `true` and exits when it returns `false`.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::applet;
//!
//! while applet::main_loop() {
//!     // Update and draw your application here.
//! }
//! ```
//!
//! # Errors
//!
//! The wrapped libnx functions return no result codes. They read state that
//! `appletMainLoop` keeps current. If you need error handling for other applet
//! commands, the raw functions are in `nxrs-sys`, and their libnx result codes
//! can be converted with [`crate::result::check`].

use core::ffi::c_char;
use core::ops::{Deref, DerefMut};
use core::mem;
use nxrs_sys as sys;

/// Returns `true` while the applet should keep running.
///
/// Calls `appletMainLoop`. It processes applet messages, including
/// exit requests and operation mode changes, and returns `false` when the
/// applet must terminate, for example when the user requests exit from the
/// Home menu or presses the home button. Return from `main` soon after this
/// function returns `false`.
///
/// Call this once per main loop iteration so that input, display updates,
/// and applet messages keep flowing.
///
/// # Examples
///
/// ```rust,ignore
/// use nxrs::applet;
///
/// let mut frames = 0u32;
/// while applet::main_loop() {
///     frames += 1;
/// }
/// ```
pub fn main_loop() -> bool {
    // SAFETY: `appletMainLoop` takes no pointers and only uses applet state
    // initialized by libnx before `main`.
    unsafe { sys::appletMainLoop() }
}

/// The current operation mode of the console.
///
/// This reports whether the Switch is in handheld mode or docked (console)
/// mode. libnx updates this state from messages processed by
/// [`main_loop`].
///
/// # Examples
///
/// ```rust,ignore
/// use nxrs::applet::{self, OperationMode};
///
/// let label = match applet::operation_mode() {
///     OperationMode::Handheld => "handheld",
///     OperationMode::Console => "console",
/// };
/// ```
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum OperationMode {
    /// Handheld mode, with the Joy-Con controllers attached or a handheld
    /// controller in use.
    Handheld,
    /// Console (docked) mode, with output on a TV.
    Console,
}

/// Returns the current operation mode.
///
/// Calls `appletGetOperationMode`. The value is refreshed by
/// [`main_loop`]. If libnx returns an unexpected value, this function reports
/// [`OperationMode::Handheld`].
///
/// # Examples
///
/// ```rust,ignore
/// use nxrs::applet;
///
/// let mode = applet::operation_mode();
/// ```
pub fn operation_mode() -> OperationMode {
    // SAFETY: `appletGetOperationMode` takes no pointers and reads applet
    // state initialized by libnx before `main`.
    let raw = unsafe { sys::appletGetOperationMode() };
    if raw == sys::AppletOperationMode_AppletOperationMode_Console {
        OperationMode::Console
    } else {
        OperationMode::Handheld
    }
}

/// The type of the running applet.
///
/// A homebrew `.nro` normally runs as [`AppletType::Application`] (or as
/// [`AppletType::SystemApplication`] with some loaders). Library applets and
/// overlay applets use the other values.
///
/// # Examples
///
/// ```rust,ignore
/// use nxrs::applet::{self, AppletType};
///
/// let is_application = matches!(
///     applet::applet_type(),
///     AppletType::Application | AppletType::SystemApplication
/// );
/// ```
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum AppletType {
    /// A normal application (`AppletType_Application`).
    Application,
    /// A system applet (`AppletType_SystemApplet`).
    SystemApplet,
    /// A library applet (`AppletType_LibraryApplet`).
    LibraryApplet,
    /// An overlay applet (`AppletType_OverlayApplet`).
    OverlayApplet,
    /// A system application (`AppletType_SystemApplication`).
    SystemApplication,
    /// A value that is none of the named types, or an unknown future value.
    /// The field holds the raw libnx `AppletType` value.
    Other(i32),
}

/// Returns the type of the running applet.
///
/// Calls `appletGetAppletType`. It does not change state, does not
/// return an error, and does not panic. Unrecognized libnx values are
/// returned as [`AppletType::Other`].
///
/// # Examples
///
/// ```rust,ignore
/// use nxrs::applet;
///
/// let kind = applet::applet_type();
/// ```
pub fn applet_type() -> AppletType {
    // state initialized by libnx before `main`.
    let raw = unsafe { sys::appletGetAppletType() };
    match raw {
        sys::AppletType_AppletType_Application => AppletType::Application,
        sys::AppletType_AppletType_SystemApplet => AppletType::SystemApplet,
        sys::AppletType_AppletType_LibraryApplet => AppletType::LibraryApplet,
        sys::AppletType_AppletType_OverlayApplet => AppletType::OverlayApplet,
        sys::AppletType_AppletType_SystemApplication => AppletType::SystemApplication,
        other => AppletType::Other(other),
    }
}

/// Returns the raw `ApmPerformanceMode` value kept by the applet loop.
///
/// Calls `appletGetPerformanceMode`. The value is refreshed by
/// [`main_loop`].
pub fn performance_mode() -> sys::ApmPerformanceMode {
    // SAFETY: `appletGetPerformanceMode` takes no pointers and reads state
    // updated by `main_loop`.
    unsafe { sys::appletGetPerformanceMode() }
}

/// Returns the cradle status reported by the applet service.
pub fn cradle_status() -> crate::Result<u8> {
    let mut status: u8 = 0;
    let res = unsafe { sys::appletGetCradleStatus(&mut status) };
    crate::result::check(res)?;
    Ok(status)
}

/// Returns the system wakeup count.
pub fn wakeup_count() -> crate::Result<u64> {
    let mut count: u64 = 0;
    let res = unsafe { sys::appletGetWakeupCount(&mut count) };
    crate::result::check(res)?;
    Ok(count)
}

/// Returns `true` when VR mode is enabled.
pub fn is_vr_mode_enabled() -> crate::Result<bool> {
    let mut enabled = false;
    let res = unsafe { sys::appletIsVrModeEnabled(&mut enabled) };
    crate::result::check(res)?;
    Ok(enabled)
}

/// Enables or disables VR mode.
pub fn set_vr_mode_enabled(enabled: bool) -> crate::Result<()> {
    let res = unsafe { sys::appletSetVrModeEnabled(enabled) };
    crate::result::check(res)
}

/// Returns the default display width and height in pixels.
pub fn default_display_resolution() -> crate::Result<(i32, i32)> {
    let mut width: i32 = 0;
    let mut height: i32 = 0;
    // SAFETY: both output pointers are writable and libnx fills them.
    let res = unsafe { sys::appletGetDefaultDisplayResolution(&mut width, &mut height) };
    crate::result::check(res)?;
    Ok((width, height))
}

/// Screenshot permission values for [`set_screenshot_permission`].
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ScreenshotPermission {
    /// Keep the current permission.
    Inherit,
    /// Allow screenshots.
    Enable,
    /// Block screenshots.
    Disable,
}

/// Sets the screenshot permission.
pub fn set_screenshot_permission(permission: ScreenshotPermission) -> crate::Result<()> {
    let raw = match permission {
        ScreenshotPermission::Inherit => {
            sys::AppletScreenShotPermission_AppletScreenShotPermission_Inherit
        }
        ScreenshotPermission::Enable => {
            sys::AppletScreenShotPermission_AppletScreenShotPermission_Enable
        }
        ScreenshotPermission::Disable => {
            sys::AppletScreenShotPermission_AppletScreenShotPermission_Disable
        }
    };
    // SAFETY: the permission is a plain enum value passed to libnx.
    let res = unsafe { sys::appletSetScreenShotPermission(raw) };
    crate::result::check(res)
}

/// CPU boost modes for [`set_cpu_boost_mode`].
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum CpuBoostMode {
    /// Normal CPU mode.
    Normal,
    /// Fast load CPU mode.
    FastLoad,
    /// Type 2 CPU mode.
    Type2,
}

/// Sets the CPU boost mode.
pub fn set_cpu_boost_mode(mode: CpuBoostMode) -> crate::Result<()> {
    let raw = match mode {
        CpuBoostMode::Normal => sys::ApmCpuBoostMode_ApmCpuBoostMode_Normal,
        CpuBoostMode::FastLoad => sys::ApmCpuBoostMode_ApmCpuBoostMode_FastLoad,
        CpuBoostMode::Type2 => sys::ApmCpuBoostMode_ApmCpuBoostMode_Type2,
    };
    // SAFETY: the mode is a plain enum value passed to libnx.
    let res = unsafe { sys::appletSetCpuBoostMode(raw) };
    crate::result::check(res)
}

/// Cancels an active CPU boost mode.
pub fn cancel_cpu_boost_mode() -> crate::Result<()> {
    // SAFETY: `appletCancelCpuBoostMode` takes no pointer arguments.
    let res = unsafe { sys::appletCancelCpuBoostMode() };
    crate::result::check(res)
}

/// Requests a sleep lock.
pub fn acquire_sleep_lock() -> crate::Result<()> {
    let res = unsafe { sys::appletRequestToAcquireSleepLock() };
    crate::result::check(res)
}

/// Releases a sleep lock.
pub fn release_sleep_lock() -> crate::Result<()> {
    let res = unsafe { sys::appletReleaseSleepLock() };
    crate::result::check(res)
}

/// Releases a sleep lock temporarily.
pub fn release_sleep_lock_transiently() -> crate::Result<()> {
    let res = unsafe { sys::appletReleaseSleepLockTransiently() };
    crate::result::check(res)
}

/// Returns the cradle firmware version as four raw values.
pub fn cradle_fw_version() -> crate::Result<[u32; 4]> {
    let mut a = 0;
    let mut b = 0;
    let mut c = 0;
    let mut d = 0;
    // SAFETY: all four output pointers are writable and libnx fills them on
    // success.
    let res = unsafe { sys::appletGetCradleFwVersion(&mut a, &mut b, &mut c, &mut d) };
    crate::result::check(res)?;
    Ok([a, b, c, d])
}

/// Returns `true` when in the controller firmware update section.
pub fn is_in_controller_firmware_update_section() -> crate::Result<bool> {
    let mut out = false;
    let res = unsafe { sys::appletIsInControllerFirmwareUpdateSection(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Returns the application id for a content action name.
pub fn application_id_by_content_action_name(name: &core::ffi::CStr) -> crate::Result<u64> {
    let mut id = 0;
    let res = unsafe { sys::appletGetApplicationIdByContentActionName(&mut id, name.as_ptr()) };
    crate::result::check(res)?;
    Ok(id)
}

/// Sets the VR position for debug.
pub fn set_vr_position_for_debug(x: i32, y: i32, width: i32, height: i32) -> crate::Result<()> {
    let res = unsafe {
        sys::appletSetVrPositionForDebug(
            x as sys::s32,
            y as sys::s32,
            width as sys::s32,
            height as sys::s32,
        )
    };
    crate::result::check(res)
}

/// Enables or disables the performance configuration change notification.
pub fn set_performance_configuration_changed_notification(enabled: bool) -> crate::Result<()> {
    let res = unsafe { sys::appletSetPerformanceConfigurationChangedNotification(enabled) };
    crate::result::check(res)
}

/// Disables sleep until shutdown.
pub fn disable_sleep_till_shutdown() -> crate::Result<()> {
    let res = unsafe { sys::appletDisableSleepTillShutdown() };
    crate::result::check(res)
}

/// Suppresses sleep disabling temporarily with value `val`.
pub fn suppress_disabling_sleep_temporarily(val: u64) -> crate::Result<()> {
    // SAFETY: `val` is a plain integer.
    let res = unsafe { sys::appletSuppressDisablingSleepTemporarily(val) };
    crate::result::check(res)
}

/// Activates the migration service.
pub fn activate_migration_service() -> crate::Result<()> {
    let res = unsafe { sys::appletActivateMigrationService() };
    crate::result::check(res)
}

/// Deactivates the migration service.
pub fn deactivate_migration_service() -> crate::Result<()> {
    let res = unsafe { sys::appletDeactivateMigrationService() };
    crate::result::check(res)
}

/// Requests exit to a library applet at the next program execution.
pub fn set_request_exit_to_library_applet_at_execute_next_program_enabled()
    -> crate::Result<()>
{
    let res = unsafe {
        sys::appletSetRequestExitToLibraryAppletAtExecuteNextProgramEnabled()
    };
    crate::result::check(res)
}

/// Enables or disables turning off the LCD backlight.
pub fn set_lcd_backlight_off_enabled(enabled: bool) -> crate::Result<()> {
    let res = unsafe { sys::appletSetLcdBacklightOffEnabled(enabled) };
    crate::result::check(res)
}

/// Returns the HDCP authentication state.
pub fn hdcp_authentication_state() -> crate::Result<i32> {
    let mut state = 0;
    let res = unsafe { sys::appletGetHdcpAuthenticationState(&mut state) };
    crate::result::check(res)?;
    Ok(state)
}

/// Returns the built-in display type.
pub fn built_in_display_type() -> crate::Result<i32> {
    let mut out = 0;
    let res = unsafe { sys::appletGetBuiltInDisplayType(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Returns the current performance configuration value.
pub fn current_performance_configuration() -> crate::Result<u32> {
    let mut out = 0;
    let res = unsafe { sys::appletGetCurrentPerformanceConfiguration(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Returns the operation mode system info value.
pub fn operation_mode_system_info() -> crate::Result<u32> {
    let mut out = 0;
    let res = unsafe { sys::appletGetOperationModeSystemInfo(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Locks applet exit.
pub fn lock_exit() -> crate::Result<()> {
    let res = unsafe { sys::appletLockExit() };
    crate::result::check(res)
}

/// Unlocks applet exit.
pub fn unlock_exit() -> crate::Result<()> {
    let res = unsafe { sys::appletUnlockExit() };
    crate::result::check(res)
}

/// Enters a fatal section.
pub fn enter_fatal_section() -> crate::Result<()> {
    let res = unsafe { sys::appletEnterFatalSection() };
    crate::result::check(res)
}

/// Leaves a fatal section.
pub fn leave_fatal_section() -> crate::Result<()> {
    let res = unsafe { sys::appletLeaveFatalSection() };
    crate::result::check(res)
}

/// Enables or disables the restart message.
pub fn set_restart_message_enabled(enabled: bool) -> crate::Result<()> {
    let res = unsafe { sys::appletSetRestartMessageEnabled(enabled) };
    crate::result::check(res)
}

/// Enables or disables the controller firmware update section.
pub fn set_controller_firmware_update_section(enabled: bool) -> crate::Result<()> {
    let res = unsafe { sys::appletSetControllerFirmwareUpdateSection(enabled) };
    crate::result::check(res)
}

/// Enables or disables the capture button short press message.
pub fn set_requires_capture_button_short_pressed_message(
    enabled: bool,
) -> crate::Result<()> {
    let res = unsafe { sys::appletSetRequiresCaptureButtonShortPressedMessage(enabled) };
    crate::result::check(res)
}

/// Returns the cached applet resource user id.
pub fn applet_resource_user_id() -> u64 {
    unsafe { sys::appletGetAppletResourceUserId() }
}

/// Returns the applet resource user id of the caller applet.
pub fn caller_applet_resource_user_id() -> crate::Result<u64> {
    let mut out: u64 = 0;
    let res = unsafe { sys::appletGetAppletResourceUserIdOfCallerApplet(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Returns the cached theme color type.
pub fn theme_color_type() -> sys::AppletThemeColorType {
    unsafe { sys::appletGetThemeColorType() }
}

/// Sets the cached theme color type.
pub fn set_theme_color_type(theme: sys::AppletThemeColorType) {
    // SAFETY: `theme` is a plain enum value.
    unsafe {
        sys::appletSetThemeColorType(theme);
    }
}

/// Returns the boot mode.
pub fn boot_mode() -> crate::Result<sys::PmBootMode> {
    let mut mode: sys::PmBootMode = 0;
    let res = unsafe { sys::appletGetBootMode(&mut mode) };
    crate::result::check(res)?;
    Ok(mode)
}

/// Sets the TV power state matching mode.
pub fn set_tv_power_state_matching_mode(
    mode: sys::AppletTvPowerStateMatchingMode,
) -> crate::Result<()> {
    // SAFETY: `mode` is a plain enum value passed to libnx.
    let res = unsafe { sys::appletSetTvPowerStateMatchingMode(mode) };
    crate::result::check(res)
}

/// Performs a system button press if the applet is in focus.
pub fn perform_system_button_pressing_if_in_focus(
    button: sys::AppletSystemButtonType,
) -> crate::Result<()> {
    // SAFETY: `button` is a plain enum value passed to libnx.
    let res = unsafe { sys::appletPerformSystemButtonPressingIfInFocus(button) };
    crate::result::check(res)
}

/// Returns the settings platform region.
pub fn settings_platform_region() -> crate::Result<sys::SetSysPlatformRegion> {
    let mut out: sys::SetSysPlatformRegion = 0;
    let res = unsafe { sys::appletGetSettingsPlatformRegion(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Returns the desired language code.
pub fn desired_language() -> crate::Result<u64> {
    let mut code: u64 = 0;
    let res = unsafe { sys::appletGetDesiredLanguage(&mut code) };
    crate::result::check(res)?;
    Ok(code)
}

/// Returns the display version string as 16 bytes.
///
/// Calls `appletGetDisplayVersion`. The returned bytes are NUL
/// terminated and zero padded.
pub fn display_version() -> crate::Result<[u8; 16]> {
    let mut buf = [0 as c_char; 16];
    // SAFETY: `buf` is 16 writable bytes, the minimum size libnx requires.
    let res = unsafe { sys::appletGetDisplayVersion(buf.as_mut_ptr()) };
    crate::result::check(res)?;
    let mut out = [0u8; 16];
    for (dst, src) in out.iter_mut().zip(buf.iter()) {
        *dst = *src as u8;
    }
    Ok(out)
}

/// Blocks short and long home button presses.
pub fn begin_blocking_home_button_short_and_long_pressed(val: i64) -> crate::Result<()> {
    let res = unsafe {
        sys::appletBeginBlockingHomeButtonShortAndLongPressed(val as sys::s64)
    };
    crate::result::check(res)
}

/// Ends blocking short and long home button presses.
pub fn end_blocking_home_button_short_and_long_pressed() -> crate::Result<()> {
    let res = unsafe { sys::appletEndBlockingHomeButtonShortAndLongPressed() };
    crate::result::check(res)
}

/// Blocks short home button presses.
pub fn begin_blocking_home_button(val: i64) -> crate::Result<()> {
    let res = unsafe { sys::appletBeginBlockingHomeButton(val as sys::s64) };
    crate::result::check(res)
}

/// Ends blocking short home button presses.
pub fn end_blocking_home_button() -> crate::Result<()> {
    let res = unsafe { sys::appletEndBlockingHomeButton() };
    crate::result::check(res)
}

/// Notifies that the application is running and returns the output flag.
///
/// Calls `appletNotifyRunning`. libnx reports failures as a fatal
/// error, so this function returns no `Result`.
pub fn notify_running() -> bool {
    let mut out = false;
    unsafe {
        sys::appletNotifyRunning(&mut out);
    }
    out
}

/// Returns the pseudo device id.
pub fn pseudo_device_id() -> crate::Result<[u8; 16]> {
    let mut out: sys::Uuid = unsafe { mem::zeroed() };
    let res = unsafe { sys::appletGetPseudoDeviceId(&mut out) };
    crate::result::check(res)?;
    Ok(out.uuid)
}

/// Sets the media playback state.
///
/// Calls `appletSetMediaPlaybackState`. When `state` is `true`, screen
/// dimming and auto sleep are disabled.
pub fn set_media_playback_state(state: bool) -> crate::Result<()> {
    let res = unsafe { sys::appletSetMediaPlaybackState(state) };
    crate::result::check(res)
}

/// Requests shutdown.
pub fn request_shutdown() -> crate::Result<()> {
    let res = unsafe { sys::appletRequestToShutdown() };
    crate::result::check(res)
}

/// Requests reboot.
pub fn request_reboot() -> crate::Result<()> {
    let res = unsafe { sys::appletRequestToReboot() };
    crate::result::check(res)
}

/// Requests sleep.
pub fn request_sleep() -> crate::Result<()> {
    let res = unsafe { sys::appletRequestToSleep() };
    crate::result::check(res)
}

/// Requests to get the foreground.
pub fn request_to_get_foreground() -> crate::Result<()> {
    let res = unsafe { sys::appletRequestToGetForeground() };
    crate::result::check(res)
}

/// Requests exit to the current applet.
pub fn request_exit_to_self() -> crate::Result<()> {
    let res = unsafe { sys::appletRequestExitToSelf() };
    crate::result::check(res)
}

/// Sets the delay time before aborting on a GPU error.
pub fn set_delay_time_to_abort_on_gpu_error(val: u64) -> crate::Result<()> {
    let res = unsafe { sys::appletSetDelayTimeToAbortOnGpuError(val) };
    crate::result::check(res)
}

/// Returns the indirect layer producer handle.
pub fn indirect_layer_producer_handle() -> crate::Result<u64> {
    let mut out: u64 = 0;
    let res = unsafe { sys::appletGetIndirectLayerProducerHandle(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Returns the desired language code of the main applet application.
pub fn main_applet_application_desired_language() -> crate::Result<u64> {
    let mut code: u64 = 0;
    let res = unsafe { sys::appletGetMainAppletApplicationDesiredLanguage(&mut code) };
    crate::result::check(res)?;
    Ok(code)
}

/// Returns the application id of the currently running application.
pub fn current_application_id() -> crate::Result<u64> {
    let mut id: u64 = 0;
    let res = unsafe { sys::appletGetCurrentApplicationId(&mut id) };
    crate::result::check(res)?;
    Ok(id)
}

/// An applet storage object.
///
/// `Drop` closes the storage with `appletStorageClose`.
pub struct Storage {
    raw: sys::AppletStorage,
    has_tmem: bool,
}

impl Storage {
    /// Creates a storage of `size` bytes.
    pub fn new(size: i64) -> crate::Result<Self> {
        let mut raw: sys::AppletStorage = unsafe { mem::zeroed() };
        let res = unsafe { sys::appletCreateStorage(&mut raw, size as sys::s64) };
        crate::result::check(res)?;
        Ok(Self { raw, has_tmem: false })
    }

    /// Returns the storage size in bytes.
    pub fn size(&mut self) -> crate::Result<i64> {
        let mut size: sys::s64 = 0;
        let res = unsafe { sys::appletStorageGetSize(&mut self.raw, &mut size) };
        crate::result::check(res)?;
        Ok(size as i64)
    }

    /// Writes `data` at `offset`.
    pub fn write(&mut self, offset: i64, data: &[u8]) -> crate::Result<()> {
        // length.
        let res = unsafe {
            sys::appletStorageWrite(
                &mut self.raw,
                offset as sys::s64,
                data.as_ptr().cast(),
                data.len(),
            )
        };
        crate::result::check(res)
    }

    /// Reads `out.len()` bytes at `offset` into `out`.
    pub fn read(&mut self, offset: i64, out: &mut [u8]) -> crate::Result<()> {
        // length.
        let res = unsafe {
            sys::appletStorageRead(
                &mut self.raw,
                offset as sys::s64,
                out.as_mut_ptr().cast(),
                out.len(),
            )
        };
        crate::result::check(res)
    }
}

impl Drop for Storage {
    fn drop(&mut self) {
        if self.has_tmem {
            // SAFETY: this value owns the storage TransferMemory.
            unsafe { sys::appletStorageCloseTmem(&mut self.raw) }
        }
        // SAFETY: this value owns the open storage.
        unsafe {
            sys::appletStorageClose(&mut self.raw);
        }
    }
}

/// A mapped view of a [`Storage`] TransferMemory.
///
/// `Drop` unmaps the TransferMemory with `appletStorageCloseTmem`.
pub struct StorageMap<'a> {
    storage: &'a mut Storage,
    data: &'a mut [u8],
}

impl Deref for StorageMap<'_> {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        self.data
    }
}

impl DerefMut for StorageMap<'_> {
    fn deref_mut(&mut self) -> &mut [u8] {
        self.data
    }
}

impl StorageMap<'_> {
    /// Returns the mapped bytes.
    pub fn as_slice(&self) -> &[u8] {
        self.data
    }

    /// Returns the mapped bytes mutably.
    pub fn as_mut_slice(&mut self) -> &mut [u8] {
        self.data
    }
}

impl Drop for StorageMap<'_> {
    fn drop(&mut self) {
        // SAFETY: the mapping came from `appletStorageMap` and is closed with
        // `appletStorageCloseTmem` as documented by libnx.
        unsafe { sys::appletStorageCloseTmem(&mut self.storage.raw) }
        self.storage.has_tmem = false;
    }
}
pub fn applet_acquire_caller_applet_capture_shared_buffer(flag: &mut bool, id: &mut sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::appletAcquireCallerAppletCaptureSharedBuffer(flag, id) };
    crate::result::check(res)
}
pub fn applet_acquire_last_application_capture_shared_buffer(flag: &mut bool, id: &mut sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::appletAcquireLastApplicationCaptureSharedBuffer(flag, id) };
    crate::result::check(res)
}
pub fn applet_acquire_last_foreground_capture_shared_buffer(flag: &mut bool, id: &mut sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::appletAcquireLastForegroundCaptureSharedBuffer(flag, id) };
    crate::result::check(res)
}
pub fn applet_alarm_setting_notification_disable_app_event_reserve() -> crate::Result<()> {
    let res = unsafe { sys::appletAlarmSettingNotificationDisableAppEventReserve() };
    crate::result::check(res)
}
pub fn applet_alarm_setting_notification_enable_app_event_reserve(s: &mut sys::AppletStorage, application_id: sys::u64_) -> crate::Result<()> {
    let res = unsafe { sys::appletAlarmSettingNotificationEnableAppEventReserve(s, application_id) };
    crate::result::check(res)
}
/// Pushes an app event notify buffer.
pub fn applet_alarm_setting_notification_push_app_event_notify(
    buffer: &[u8],
) -> crate::Result<()> {
    let res = unsafe {
        sys::appletAlarmSettingNotificationPushAppEventNotify(
            buffer.as_ptr().cast(),
            buffer.len() as u64,
        )
    };
    crate::result::check(res)
}
pub fn applet_application_active(a: &mut sys::AppletApplication) -> bool {
    unsafe { sys::appletApplicationActive(a) }
}
pub fn applet_application_are_any_library_applets_left(a: &mut sys::AppletApplication, out: &mut bool) -> crate::Result<()> {
    let res = unsafe { sys::appletApplicationAreAnyLibraryAppletsLeft(a, out) };
    crate::result::check(res)
}
pub fn applet_application_check_finished(a: &mut sys::AppletApplication) -> bool {
    unsafe { sys::appletApplicationCheckFinished(a) }
}
pub fn applet_application_check_rights_environment_available(a: &mut sys::AppletApplication, out: &mut bool) -> crate::Result<()> {
    let res = unsafe { sys::appletApplicationCheckRightsEnvironmentAvailable(a, out) };
    crate::result::check(res)
}
pub fn applet_application_close(a: &mut sys::AppletApplication) {
    unsafe { sys::appletApplicationClose(a) };
}
pub fn applet_application_get_application_control_property(a: &mut sys::AppletApplication, nacp: &mut sys::NacpStruct) -> crate::Result<()> {
    let res = unsafe { sys::appletApplicationGetApplicationControlProperty(a, nacp) };
    crate::result::check(res)
}
pub fn applet_application_get_application_id(a: &mut sys::AppletApplication, application_id: &mut sys::u64_) -> crate::Result<()> {
    let res = unsafe { sys::appletApplicationGetApplicationId(a, application_id) };
    crate::result::check(res)
}
pub fn applet_application_get_application_launch_property(a: &mut sys::AppletApplication, out: &mut sys::AppletApplicationLaunchProperty) -> crate::Result<()> {
    let res = unsafe { sys::appletApplicationGetApplicationLaunchProperty(a, out) };
    crate::result::check(res)
}
pub fn applet_application_get_application_launch_request_info(a: &mut sys::AppletApplication, out: &mut sys::AppletApplicationLaunchRequestInfo) -> crate::Result<()> {
    let res = unsafe { sys::appletApplicationGetApplicationLaunchRequestInfo(a, out) };
    crate::result::check(res)
}
pub fn applet_application_get_desirable_uids(a: &mut sys::AppletApplication, uids: &mut sys::AccountUid, count: sys::s32, total_out: &mut sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::appletApplicationGetDesirableUids(a, uids, count, total_out) };
    crate::result::check(res)
}
pub fn applet_application_get_exit_reason(a: &mut sys::AppletApplication) -> sys::AppletApplicationExitReason {
    unsafe { sys::appletApplicationGetExitReason(a) }
}
pub fn applet_application_get_ns_rights_environment_handle(a: &mut sys::AppletApplication, handle: &mut sys::u64_) -> crate::Result<()> {
    let res = unsafe { sys::appletApplicationGetNsRightsEnvironmentHandle(a, handle) };
    crate::result::check(res)
}
pub fn applet_application_has_save_data_access_permission(a: &mut sys::AppletApplication, application_id: sys::u64_, out: &mut bool) -> crate::Result<()> {
    let res = unsafe { sys::appletApplicationHasSaveDataAccessPermission(a, application_id, out) };
    crate::result::check(res)
}
pub fn applet_application_join(a: &mut sys::AppletApplication) {
    unsafe { sys::appletApplicationJoin(a) };
}
pub fn applet_application_push_launch_parameter(a: &mut sys::AppletApplication, kind: sys::AppletLaunchParameterKind, s: &mut sys::AppletStorage) -> crate::Result<()> {
    let res = unsafe { sys::appletApplicationPushLaunchParameter(a, kind, s) };
    crate::result::check(res)
}
/// Pushes a buffer to the friend invitation storage channel.
pub fn applet_application_push_to_friend_invitation_storage_channel(
    a: &mut sys::AppletApplication,
    uid: sys::AccountUid,
    buffer: &[u8],
) -> crate::Result<()> {
    // SAFETY: `a` and `buffer` are valid for the call.
    let res = unsafe {
        sys::appletApplicationPushToFriendInvitationStorageChannel(
            a,
            uid,
            buffer.as_ptr().cast(),
            buffer.len() as u64,
        )
    };
    crate::result::check(res)
}
/// Pushes a buffer to the notification storage channel.
pub fn applet_application_push_to_notification_storage_channel(
    a: &mut sys::AppletApplication,
    buffer: &[u8],
) -> crate::Result<()> {
    // SAFETY: `a` and `buffer` are valid for the call.
    let res = unsafe {
        sys::appletApplicationPushToNotificationStorageChannel(
            a,
            buffer.as_ptr().cast(),
            buffer.len() as u64,
        )
    };
    crate::result::check(res)
}
pub fn applet_application_report_application_exit_timeout(a: &mut sys::AppletApplication) -> crate::Result<()> {
    let res = unsafe { sys::appletApplicationReportApplicationExitTimeout(a) };
    crate::result::check(res)
}
pub fn applet_application_request_application_soft_reset(a: &mut sys::AppletApplication) -> crate::Result<()> {
    let res = unsafe { sys::appletApplicationRequestApplicationSoftReset(a) };
    crate::result::check(res)
}
pub fn applet_application_request_exit(a: &mut sys::AppletApplication) -> crate::Result<()> {
    let res = unsafe { sys::appletApplicationRequestExit(a) };
    crate::result::check(res)
}
pub fn applet_application_request_exit_library_applet_or_terminate(a: &mut sys::AppletApplication, timeout: sys::u64_) -> crate::Result<()> {
    let res = unsafe { sys::appletApplicationRequestExitLibraryAppletOrTerminate(a, timeout) };
    crate::result::check(res)
}
pub fn applet_application_request_for_application_to_get_foreground(a: &mut sys::AppletApplication) -> crate::Result<()> {
    let res = unsafe { sys::appletApplicationRequestForApplicationToGetForeground(a) };
    crate::result::check(res)
}
pub fn applet_application_restart_application_timer(a: &mut sys::AppletApplication) -> crate::Result<()> {
    let res = unsafe { sys::appletApplicationRestartApplicationTimer(a) };
    crate::result::check(res)
}
pub fn applet_application_set_application_attribute(a: &mut sys::AppletApplication, attr: &sys::AppletApplicationAttribute) -> crate::Result<()> {
    let res = unsafe { sys::appletApplicationSetApplicationAttribute(a, attr) };
    crate::result::check(res)
}
pub fn applet_application_set_users(a: &mut sys::AppletApplication, uids: &sys::AccountUid, count: sys::s32, flag: bool) -> crate::Result<()> {
    let res = unsafe { sys::appletApplicationSetUsers(a, uids, count, flag) };
    crate::result::check(res)
}
pub fn applet_application_start(a: &mut sys::AppletApplication) -> crate::Result<()> {
    let res = unsafe { sys::appletApplicationStart(a) };
    crate::result::check(res)
}
pub fn applet_application_terminate(a: &mut sys::AppletApplication) -> crate::Result<()> {
    let res = unsafe { sys::appletApplicationTerminate(a) };
    crate::result::check(res)
}
pub fn applet_application_terminate_all_library_applets(a: &mut sys::AppletApplication) -> crate::Result<()> {
    let res = unsafe { sys::appletApplicationTerminateAllLibraryApplets(a) };
    crate::result::check(res)
}
pub fn applet_approve_to_display() -> crate::Result<()> {
    let res = unsafe { sys::appletApproveToDisplay() };
    crate::result::check(res)
}
pub fn applet_are_any_library_applets_left(out: &mut bool) -> crate::Result<()> {
    let res = unsafe { sys::appletAreAnyLibraryAppletsLeft(out) };
    crate::result::check(res)
}
pub fn applet_begin_to_observe_hid_input_for_develop() -> crate::Result<()> {
    let res = unsafe { sys::appletBeginToObserveHidInputForDevelop() };
    crate::result::check(res)
}
pub fn applet_begin_to_watch_short_home_button_message() -> crate::Result<()> {
    let res = unsafe { sys::appletBeginToWatchShortHomeButtonMessage() };
    crate::result::check(res)
}
pub fn applet_can_use_application_core(out: &mut bool) -> crate::Result<()> {
    let res = unsafe { sys::appletCanUseApplicationCore(out) };
    crate::result::check(res)
}
pub fn applet_change_main_applet_master_volume(volume: f32, unk: sys::u64_) -> crate::Result<()> {
    let res = unsafe { sys::appletChangeMainAppletMasterVolume(volume, unk) };
    crate::result::check(res)
}
pub fn applet_clear_applet_transition_buffer(color: sys::u32_) -> crate::Result<()> {
    let res = unsafe { sys::appletClearAppletTransitionBuffer(color) };
    crate::result::check(res)
}
pub fn applet_clear_capture_buffer(flag: bool, capture_buf: sys::AppletCaptureSharedBuffer, color: sys::u32_) -> crate::Result<()> {
    let res = unsafe { sys::appletClearCaptureBuffer(flag, capture_buf, color) };
    crate::result::check(res)
}
pub fn applet_copy_between_capture_buffers(dst_capture_buf: sys::AppletCaptureSharedBuffer, src_capture_buf: sys::AppletCaptureSharedBuffer) -> crate::Result<()> {
    let res = unsafe { sys::appletCopyBetweenCaptureBuffers(dst_capture_buf, src_capture_buf) };
    crate::result::check(res)
}
pub fn applet_create_application(a: &mut sys::AppletApplication, application_id: sys::u64_) -> crate::Result<()> {
    let res = unsafe { sys::appletCreateApplication(a, application_id) };
    crate::result::check(res)
}
pub fn applet_create_game_movie_trimmer(srv_out: &mut sys::Service, tmem: &mut sys::TransferMemory) -> crate::Result<()> {
    let res = unsafe { sys::appletCreateGameMovieTrimmer(srv_out, tmem) };
    crate::result::check(res)
}
pub fn applet_create_general_storage_for_debug(id: sys::u64_, size: sys::u64_) -> crate::Result<()> {
    let res = unsafe { sys::appletCreateGeneralStorageForDebug(id, size) };
    crate::result::check(res)
}
pub fn applet_create_handle_storage(s: &mut sys::AppletStorage, inval: sys::s64, handle: sys::Handle) -> crate::Result<()> {
    let res = unsafe { sys::appletCreateHandleStorage(s, inval, handle) };
    crate::result::check(res)
}
/// Creates a handle storage with a TransferMemory allocated by libnx.
///
/// Calls `appletCreateHandleStorageTmem` with a null buffer. `Drop`
/// closes the TransferMemory and the storage.
pub fn applet_create_handle_storage_tmem(size: i64) -> crate::Result<Storage> {
    let mut raw: sys::AppletStorage = unsafe { mem::zeroed() };
    // TransferMemory.
    let res = unsafe {
        sys::appletCreateHandleStorageTmem(&mut raw, core::ptr::null_mut(), size as sys::s64)
    };
    crate::result::check(res)?;
    Ok(Storage {
        raw,
        has_tmem: true,
    })
}
pub fn applet_create_library_applet(h: &mut sys::AppletHolder, id: sys::AppletId, mode: sys::LibAppletMode) -> crate::Result<()> {
    let res = unsafe { sys::appletCreateLibraryApplet(h, id, mode) };
    crate::result::check(res)
}
pub fn applet_create_library_applet_self(h: &mut sys::AppletHolder, id: sys::AppletId, mode: sys::LibAppletMode) -> crate::Result<()> {
    let res = unsafe { sys::appletCreateLibraryAppletSelf(h, id, mode) };
    crate::result::check(res)
}
pub fn applet_create_managed_display_layer(out: &mut sys::u64_) -> crate::Result<()> {
    let res = unsafe { sys::appletCreateManagedDisplayLayer(out) };
    crate::result::check(res)
}
pub fn applet_create_managed_display_separable_layer(display_layer: &mut sys::u64_, recording_layer: &mut sys::u64_) -> crate::Result<()> {
    let res = unsafe { sys::appletCreateManagedDisplaySeparableLayer(display_layer, recording_layer) };
    crate::result::check(res)
}
pub fn applet_create_movie_maker(srv_out: &mut sys::Service, tmem: &mut sys::TransferMemory) -> crate::Result<()> {
    let res = unsafe { sys::appletCreateMovieMaker(srv_out, tmem) };
    crate::result::check(res)
}
pub fn applet_create_system_application(a: &mut sys::AppletApplication, system_application_id: sys::u64_) -> crate::Result<()> {
    let res = unsafe { sys::appletCreateSystemApplication(a, system_application_id) };
    crate::result::check(res)
}
/// Creates a TransferMemory storage with memory allocated by libnx.
///
/// Calls `appletCreateTransferMemoryStorage` with a null buffer. `Drop`
/// closes the TransferMemory and the storage.
pub fn applet_create_transfer_memory_storage(
    size: i64,
    writable: bool,
) -> crate::Result<Storage> {
    let mut raw: sys::AppletStorage = unsafe { mem::zeroed() };
    // TransferMemory.
    let res = unsafe {
        sys::appletCreateTransferMemoryStorage(
            &mut raw,
            core::ptr::null_mut(),
            size as sys::s64,
            writable,
        )
    };
    crate::result::check(res)?;
    Ok(Storage {
        raw,
        has_tmem: true,
    })
}
pub fn applet_end_to_watch_short_home_button_message() -> crate::Result<()> {
    let res = unsafe { sys::appletEndToWatchShortHomeButtonMessage() };
    crate::result::check(res)
}
/// Executes a program with an optional storage buffer.
///
///
/// # Panics
///
/// Panics if `buffer` is longer than 0x1000 bytes.
pub fn applet_execute_program(program_index: sys::s32, buffer: &[u8]) -> crate::Result<()> {
    assert!(buffer.len() <= 0x1000, "storage buffer is longer than 0x1000 bytes");
    let ptr = if buffer.is_empty() {
        core::ptr::null()
    } else {
        buffer.as_ptr().cast()
    };
    let res = unsafe { sys::appletExecuteProgram(program_index, ptr, buffer.len()) };
    crate::result::check(res)
}
pub fn applet_exit() {
    unsafe { sys::appletExit() };
}
pub fn applet_exit_and_request_to_show_thanks_message() -> crate::Result<()> {
    let res = unsafe { sys::appletExitAndRequestToShowThanksMessage() };
    crate::result::check(res)
}
pub fn applet_friend_invitation_clear_application_parameter() -> crate::Result<()> {
    let res = unsafe { sys::appletFriendInvitationClearApplicationParameter() };
    crate::result::check(res)
}
/// Pushes a friend invitation application parameter buffer.
pub fn applet_friend_invitation_push_application_parameter(
    uid: sys::AccountUid,
    buffer: &[u8],
) -> crate::Result<()> {
    let res = unsafe {
        sys::appletFriendInvitationPushApplicationParameter(
            uid,
            buffer.as_ptr().cast(),
            buffer.len() as u64,
        )
    };
    crate::result::check(res)
}
pub fn applet_friend_invitation_set_application_parameter(s: &mut sys::AppletStorage, application_id: sys::u64_) -> crate::Result<()> {
    let res = unsafe { sys::appletFriendInvitationSetApplicationParameter(s, application_id) };
    crate::result::check(res)
}
pub fn applet_get_applet_info() -> *mut sys::AppletInfo {
    unsafe { sys::appletGetAppletInfo() }
}
pub fn applet_get_applet_resource_usage_info(info: &mut sys::AppletResourceUsageInfo) -> crate::Result<()> {
    let res = unsafe { sys::appletGetAppletResourceUsageInfo(info) };
    crate::result::check(res)
}
pub fn applet_get_application_id_for_logo(application_id: &mut sys::u64_) -> crate::Result<()> {
    let res = unsafe { sys::appletGetApplicationIdForLogo(application_id) };
    crate::result::check(res)
}
/// Gets the caller applet capture image (1280x720 RGBA8).
///
///
/// # Panics
///
/// Panics if `buffer` is not exactly 0x384000 bytes.
pub fn applet_get_caller_applet_capture_image_ex(
    buffer: &mut [u8],
    flag: &mut bool,
) -> crate::Result<()> {
    assert_eq!(buffer.len(), 0x384000, "capture image buffer must be 0x384000 bytes");
    let res = unsafe {
        sys::appletGetCallerAppletCaptureImageEx(
            buffer.as_mut_ptr().cast(),
            buffer.len(),
            flag,
        )
    };
    crate::result::check(res)
}
pub fn applet_get_caller_applet_identity_info(info: &mut sys::AppletIdentityInfo) -> crate::Result<()> {
    let res = unsafe { sys::appletGetCallerAppletIdentityInfo(info) };
    crate::result::check(res)
}
pub fn applet_get_caller_applet_identity_info_stack(stack: &mut sys::AppletIdentityInfo, count: sys::s32, total_out: &mut sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::appletGetCallerAppletIdentityInfoStack(stack, count, total_out) };
    crate::result::check(res)
}
pub fn applet_get_current_illuminance(f_lux: &mut f32) -> crate::Result<()> {
    let res = unsafe { sys::appletGetCurrentIlluminance(f_lux) };
    crate::result::check(res)
}
pub fn applet_get_current_illuminance_ex(b_over_limit: &mut bool, f_lux: &mut f32) -> crate::Result<()> {
    let res = unsafe { sys::appletGetCurrentIlluminanceEx(b_over_limit, f_lux) };
    crate::result::check(res)
}
pub fn applet_get_default_display_resolution_change_event(out_event: &mut sys::Event) -> crate::Result<()> {
    let res = unsafe { sys::appletGetDefaultDisplayResolutionChangeEvent(out_event) };
    crate::result::check(res)
}
pub fn applet_get_desirable_keyboard_layout(layout: &mut sys::SetKeyboardLayout) -> crate::Result<()> {
    let res = unsafe { sys::appletGetDesirableKeyboardLayout(layout) };
    crate::result::check(res)
}
pub fn applet_get_display_logical_resolution(width: &mut sys::s32, height: &mut sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::appletGetDisplayLogicalResolution(width, height) };
    crate::result::check(res)
}
pub fn applet_get_expected_master_volume(main_applet_volume: &mut f32, library_applet_volume: &mut f32) -> crate::Result<()> {
    let res = unsafe { sys::appletGetExpectedMasterVolume(main_applet_volume, library_applet_volume) };
    crate::result::check(res)
}
pub fn applet_get_focus_state() -> sys::AppletFocusState {
    unsafe { sys::appletGetFocusState() }
}
pub fn applet_get_friend_invitation_storage_channel_event(out_event: &mut sys::Event) -> crate::Result<()> {
    let res = unsafe { sys::appletGetFriendInvitationStorageChannelEvent(out_event) };
    crate::result::check(res)
}
pub fn applet_get_gpu_error_detected_system_event(out_event: &mut sys::Event) -> crate::Result<()> {
    let res = unsafe { sys::appletGetGpuErrorDetectedSystemEvent(out_event) };
    crate::result::check(res)
}
pub fn applet_get_hdcp_authentication_failed_event(out_event: &mut sys::Event) -> crate::Result<()> {
    let res = unsafe { sys::appletGetHdcpAuthenticationFailedEvent(out_event) };
    crate::result::check(res)
}
pub fn applet_get_hdcp_authentication_state_change_event(out_event: &mut sys::Event) -> crate::Result<()> {
    let res = unsafe { sys::appletGetHdcpAuthenticationStateChangeEvent(out_event) };
    crate::result::check(res)
}
pub fn applet_get_health_warning_disappeared_system_event(out_event: &mut sys::Event) -> crate::Result<()> {
    let res = unsafe { sys::appletGetHealthWarningDisappearedSystemEvent(out_event) };
    crate::result::check(res)
}
pub fn applet_get_home_button_double_click_enabled(out: &mut bool) -> crate::Result<()> {
    let res = unsafe { sys::appletGetHomeButtonDoubleClickEnabled(out) };
    crate::result::check(res)
}
pub fn applet_get_home_button_reader_lock_accessor(a: &mut sys::AppletLockAccessor) -> crate::Result<()> {
    let res = unsafe { sys::appletGetHomeButtonReaderLockAccessor(a) };
    crate::result::check(res)
}
pub fn applet_get_home_button_writer_lock_accessor(a: &mut sys::AppletLockAccessor) -> crate::Result<()> {
    let res = unsafe { sys::appletGetHomeButtonWriterLockAccessor(a) };
    crate::result::check(res)
}
pub fn applet_get_idle_time_detection_extension(ext: &mut sys::AppletIdleTimeDetectionExtension) -> crate::Result<()> {
    let res = unsafe { sys::appletGetIdleTimeDetectionExtension(ext) };
    crate::result::check(res)
}
/// Gets the last application capture image (1280x720 RGBA8).
///
///
/// # Panics
///
/// Panics if `buffer` is not exactly 0x384000 bytes.
pub fn applet_get_last_application_capture_image_ex(
    buffer: &mut [u8],
    flag: &mut bool,
) -> crate::Result<()> {
    assert_eq!(buffer.len(), 0x384000, "capture image buffer must be 0x384000 bytes");
    let res = unsafe {
        sys::appletGetLastApplicationCaptureImageEx(
            buffer.as_mut_ptr().cast(),
            buffer.len(),
            flag,
        )
    };
    crate::result::check(res)
}
pub fn applet_get_last_application_exit_reason(out: &mut sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::appletGetLastApplicationExitReason(out) };
    crate::result::check(res)
}
/// Gets the last foreground capture image (1280x720 RGBA8).
///
///
/// # Panics
///
/// Panics if `buffer` is not exactly 0x384000 bytes.
pub fn applet_get_last_foreground_capture_image_ex(
    buffer: &mut [u8],
    flag: &mut bool,
) -> crate::Result<()> {
    assert_eq!(buffer.len(), 0x384000, "capture image buffer must be 0x384000 bytes");
    let res = unsafe {
        sys::appletGetLastForegroundCaptureImageEx(
            buffer.as_mut_ptr().cast(),
            buffer.len(),
            flag,
        )
    };
    crate::result::check(res)
}
pub fn applet_get_launch_storage_info_for_debug(app_storage_id: &mut sys::NcmStorageId, update_storage_id: &mut sys::NcmStorageId) -> crate::Result<()> {
    let res = unsafe { sys::appletGetLaunchStorageInfoForDebug(app_storage_id, update_storage_id) };
    crate::result::check(res)
}
pub fn applet_get_library_applet_info(info: &mut sys::LibAppletInfo) -> crate::Result<()> {
    let res = unsafe { sys::appletGetLibraryAppletInfo(info) };
    crate::result::check(res)
}
pub fn applet_get_main_applet_application_control_property(nacp: &mut sys::NacpStruct) -> crate::Result<()> {
    let res = unsafe { sys::appletGetMainAppletApplicationControlProperty(nacp) };
    crate::result::check(res)
}
pub fn applet_get_main_applet_available_users(uids: &mut sys::AccountUid, count: sys::s32, flag: &mut bool, total_out: &mut sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::appletGetMainAppletAvailableUsers(uids, count, flag, total_out) };
    crate::result::check(res)
}
pub fn applet_get_main_applet_identity_info(info: &mut sys::AppletIdentityInfo) -> crate::Result<()> {
    let res = unsafe { sys::appletGetMainAppletIdentityInfo(info) };
    crate::result::check(res)
}
pub fn applet_get_main_applet_storage_id(storage_id: &mut sys::NcmStorageId) -> crate::Result<()> {
    let res = unsafe { sys::appletGetMainAppletStorageId(storage_id) };
    crate::result::check(res)
}
pub fn applet_get_message(msg: &mut sys::u32_) -> crate::Result<()> {
    let res = unsafe { sys::appletGetMessage(msg) };
    crate::result::check(res)
}
pub fn applet_get_message_event() -> *mut sys::Event {
    unsafe { sys::appletGetMessageEvent() }
}
pub fn applet_get_next_return_destination_applet_identity_info(info: &mut sys::AppletIdentityInfo) -> crate::Result<()> {
    let res = unsafe { sys::appletGetNextReturnDestinationAppletIdentityInfo(info) };
    crate::result::check(res)
}
pub fn applet_get_notification_storage_channel_event(out_event: &mut sys::Event) -> crate::Result<()> {
    let res = unsafe { sys::appletGetNotificationStorageChannelEvent(out_event) };
    crate::result::check(res)
}
pub fn applet_get_pop_extra_storage_event(out_event: &mut sys::Event) -> crate::Result<()> {
    let res = unsafe { sys::appletGetPopExtraStorageEvent(out_event) };
    crate::result::check(res)
}
pub fn applet_get_pop_from_general_channel_event(out_event: &mut sys::Event) -> crate::Result<()> {
    let res = unsafe { sys::appletGetPopFromGeneralChannelEvent(out_event) };
    crate::result::check(res)
}
pub fn applet_get_pop_in_data_event(out_event: &mut sys::Event) -> crate::Result<()> {
    let res = unsafe { sys::appletGetPopInDataEvent(out_event) };
    crate::result::check(res)
}
pub fn applet_get_pop_interactive_in_data_event(out_event: &mut sys::Event) -> crate::Result<()> {
    let res = unsafe { sys::appletGetPopInteractiveInDataEvent(out_event) };
    crate::result::check(res)
}
pub fn applet_get_previous_program_index(program_index: &mut sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::appletGetPreviousProgramIndex(program_index) };
    crate::result::check(res)
}
pub fn applet_get_program_total_active_time(active_time: &mut sys::u64_) -> crate::Result<()> {
    let res = unsafe { sys::appletGetProgramTotalActiveTime(active_time) };
    crate::result::check(res)
}
pub fn applet_get_reader_lock_accessor_ex(a: &mut sys::AppletLockAccessor, inval: sys::u32_) -> crate::Result<()> {
    let res = unsafe { sys::appletGetReaderLockAccessorEx(a, inval) };
    crate::result::check(res)
}
pub fn applet_get_service_session_applet_common_functions() -> *mut sys::Service {
    unsafe { sys::appletGetServiceSession_AppletCommonFunctions() }
}
pub fn applet_get_service_session_application_creator() -> *mut sys::Service {
    unsafe { sys::appletGetServiceSession_ApplicationCreator() }
}
pub fn applet_get_service_session_audio_controller() -> *mut sys::Service {
    unsafe { sys::appletGetServiceSession_AudioController() }
}
pub fn applet_get_service_session_common_state_getter() -> *mut sys::Service {
    unsafe { sys::appletGetServiceSession_CommonStateGetter() }
}
pub fn applet_get_service_session_debug_functions() -> *mut sys::Service {
    unsafe { sys::appletGetServiceSession_DebugFunctions() }
}
pub fn applet_get_service_session_display_controller() -> *mut sys::Service {
    unsafe { sys::appletGetServiceSession_DisplayController() }
}
pub fn applet_get_service_session_functions() -> *mut sys::Service {
    unsafe { sys::appletGetServiceSession_Functions() }
}
pub fn applet_get_service_session_global_state_controller() -> *mut sys::Service {
    unsafe { sys::appletGetServiceSession_GlobalStateController() }
}
pub fn applet_get_service_session_library_applet_creator() -> *mut sys::Service {
    unsafe { sys::appletGetServiceSession_LibraryAppletCreator() }
}
pub fn applet_get_service_session_library_applet_self_accessor() -> *mut sys::Service {
    unsafe { sys::appletGetServiceSession_LibraryAppletSelfAccessor() }
}
pub fn applet_get_service_session_process_winding_controller() -> *mut sys::Service {
    unsafe { sys::appletGetServiceSession_ProcessWindingController() }
}
pub fn applet_get_service_session_proxy() -> *mut sys::Service {
    unsafe { sys::appletGetServiceSession_Proxy() }
}
pub fn applet_get_service_session_self_controller() -> *mut sys::Service {
    unsafe { sys::appletGetServiceSession_SelfController() }
}
pub fn applet_get_service_session_window_controller() -> *mut sys::Service {
    unsafe { sys::appletGetServiceSession_WindowController() }
}
pub fn applet_get_system_shared_buffer_handle(_shared_buffer_handle: &mut sys::u64_) -> crate::Result<()> {
    let res = unsafe { sys::appletGetSystemSharedBufferHandle(_shared_buffer_handle) };
    crate::result::check(res)
}
pub fn applet_get_system_shared_layer_handle(_shared_buffer_handle: &mut sys::u64_, _shared_layer_handle: &mut sys::u64_) -> crate::Result<()> {
    let res = unsafe { sys::appletGetSystemSharedLayerHandle(_shared_buffer_handle, _shared_layer_handle) };
    crate::result::check(res)
}
pub fn applet_get_writer_lock_accessor_ex(a: &mut sys::AppletLockAccessor, inval: sys::u32_) -> crate::Result<()> {
    let res = unsafe { sys::appletGetWriterLockAccessorEx(a, inval) };
    crate::result::check(res)
}
pub fn applet_gpu_error_handler_close(g: &mut sys::AppletGpuErrorHandler) {
    unsafe { sys::appletGpuErrorHandlerClose(g) };
}
pub fn applet_gpu_error_handler_finish_manual_gpu_error_handling(g: &mut sys::AppletGpuErrorHandler) -> crate::Result<()> {
    let res = unsafe { sys::appletGpuErrorHandlerFinishManualGpuErrorHandling(g) };
    crate::result::check(res)
}
pub fn applet_gpu_error_handler_get_manual_gpu_error_detection_system_event(g: &mut sys::AppletGpuErrorHandler, out_event: &mut sys::Event) -> crate::Result<()> {
    let res = unsafe { sys::appletGpuErrorHandlerGetManualGpuErrorDetectionSystemEvent(g, out_event) };
    crate::result::check(res)
}
/// Gets manual GPU error info into `buffer` and returns the output value.
pub fn applet_gpu_error_handler_get_manual_gpu_error_info(
    g: &mut sys::AppletGpuErrorHandler,
    buffer: &mut [u8],
) -> crate::Result<u64> {
    let mut out = 0u64;
    // length.
    let res = unsafe {
        sys::appletGpuErrorHandlerGetManualGpuErrorInfo(
            g,
            buffer.as_mut_ptr().cast(),
            buffer.len(),
            &mut out,
        )
    };
    crate::result::check(res)?;
    Ok(out)
}
pub fn applet_gpu_error_handler_get_manual_gpu_error_info_size(g: &mut sys::AppletGpuErrorHandler, out: &mut sys::u64_) -> crate::Result<()> {
    let res = unsafe { sys::appletGpuErrorHandlerGetManualGpuErrorInfoSize(g, out) };
    crate::result::check(res)
}
pub fn applet_holder_active(h: &mut sys::AppletHolder) -> bool {
    unsafe { sys::appletHolderActive(h) }
}
pub fn applet_holder_check_finished(h: &mut sys::AppletHolder) -> bool {
    unsafe { sys::appletHolderCheckFinished(h) }
}
pub fn applet_holder_close(h: &mut sys::AppletHolder) {
    unsafe { sys::appletHolderClose(h) };
}
pub fn applet_holder_get_exit_reason(h: &mut sys::AppletHolder) -> sys::LibAppletExitReason {
    unsafe { sys::appletHolderGetExitReason(h) }
}
pub fn applet_holder_get_indirect_layer_consumer_handle(h: &mut sys::AppletHolder, out: &mut sys::u64_) -> crate::Result<()> {
    let res = unsafe { sys::appletHolderGetIndirectLayerConsumerHandle(h, out) };
    crate::result::check(res)
}
pub fn applet_holder_get_library_applet_info(h: &mut sys::AppletHolder, info: &mut sys::LibAppletInfo) -> crate::Result<()> {
    let res = unsafe { sys::appletHolderGetLibraryAppletInfo(h, info) };
    crate::result::check(res)
}
/// Returns a wait token for the holder pop interactive out data event.
///
/// Calls `appletHolderGetPopInteractiveOutDataEvent` and then libnx's
/// `waiterForEvent`. The token borrows the holder and returns `None` when
/// libnx has no event.
pub fn applet_holder_get_pop_interactive_out_data_event(
    h: &mut sys::AppletHolder,
) -> crate::Result<Option<crate::sync::WaitToken<'_>>> {
    let mut event: *mut sys::Event = core::ptr::null_mut();
    let res = unsafe { sys::appletHolderGetPopInteractiveOutDataEvent(h, &mut event) };
    crate::result::check(res)?;
    if event.is_null() {
        return Ok(None);
    }
    // SAFETY: the event belongs to the holder and lives while `h` is
    // borrowed.
    let raw = unsafe { sys::nxrs_inline_waiterForEvent(event) };
    Ok(Some(crate::sync::WaitToken::from_waitable(raw)))
}
pub fn applet_holder_join(h: &mut sys::AppletHolder) {
    unsafe { sys::appletHolderJoin(h) };
}
pub fn applet_holder_jump(h: &mut sys::AppletHolder) -> crate::Result<()> {
    let res = unsafe { sys::appletHolderJump(h) };
    crate::result::check(res)
}
pub fn applet_holder_pop_interactive_out_data(h: &mut sys::AppletHolder, s: &mut sys::AppletStorage) -> crate::Result<()> {
    let res = unsafe { sys::appletHolderPopInteractiveOutData(h, s) };
    crate::result::check(res)
}
pub fn applet_holder_pop_out_data(h: &mut sys::AppletHolder, s: &mut sys::AppletStorage) -> crate::Result<()> {
    let res = unsafe { sys::appletHolderPopOutData(h, s) };
    crate::result::check(res)
}
pub fn applet_holder_preset_library_applet_gpu_time_slice_zero(h: &mut sys::AppletHolder) -> crate::Result<()> {
    let res = unsafe { sys::appletHolderPresetLibraryAppletGpuTimeSliceZero(h) };
    crate::result::check(res)
}
pub fn applet_holder_push_extra_storage(h: &mut sys::AppletHolder, s: &mut sys::AppletStorage) -> crate::Result<()> {
    let res = unsafe { sys::appletHolderPushExtraStorage(h, s) };
    crate::result::check(res)
}
pub fn applet_holder_push_in_data(h: &mut sys::AppletHolder, s: &mut sys::AppletStorage) -> crate::Result<()> {
    let res = unsafe { sys::appletHolderPushInData(h, s) };
    crate::result::check(res)
}
pub fn applet_holder_push_interactive_in_data(h: &mut sys::AppletHolder, s: &mut sys::AppletStorage) -> crate::Result<()> {
    let res = unsafe { sys::appletHolderPushInteractiveInData(h, s) };
    crate::result::check(res)
}
pub fn applet_holder_request_exit(h: &mut sys::AppletHolder) -> crate::Result<()> {
    let res = unsafe { sys::appletHolderRequestExit(h) };
    crate::result::check(res)
}
pub fn applet_holder_request_exit_or_terminate(h: &mut sys::AppletHolder, timeout: sys::u64_) -> crate::Result<()> {
    let res = unsafe { sys::appletHolderRequestExitOrTerminate(h, timeout) };
    crate::result::check(res)
}
pub fn applet_holder_set_out_of_focus_application_suspending_enabled(h: &mut sys::AppletHolder, flag: bool) -> crate::Result<()> {
    let res = unsafe { sys::appletHolderSetOutOfFocusApplicationSuspendingEnabled(h, flag) };
    crate::result::check(res)
}
pub fn applet_holder_start(h: &mut sys::AppletHolder) -> crate::Result<()> {
    let res = unsafe { sys::appletHolderStart(h) };
    crate::result::check(res)
}
pub fn applet_holder_terminate(h: &mut sys::AppletHolder) -> crate::Result<()> {
    let res = unsafe { sys::appletHolderTerminate(h) };
    crate::result::check(res)
}
pub fn applet_holder_wait_interactive_out(h: &mut sys::AppletHolder) -> bool {
    unsafe { sys::appletHolderWaitInteractiveOut(h) }
}
/// Registers an applet status hook.
///
///
/// # Safety
///
/// `cookie` must stay at a fixed address until it is unhooked with
/// `applet_unhook`. `callback` must be valid while it is hooked, and `param`
/// must stay valid for the callback.
pub unsafe fn applet_hook(
    cookie: &mut sys::AppletHookCookie,
    callback: sys::AppletHookFn,
    param: *mut core::ffi::c_void,
) {
    // SAFETY: the caller guarantees lifetime and validity of the arguments.
    unsafe { sys::appletHook(cookie, callback, param) }
}
pub fn applet_initialize() -> crate::Result<()> {
    let res = unsafe { sys::appletInitialize() };
    crate::result::check(res)
}
pub fn applet_initialize_application_copyright_frame_buffer() -> crate::Result<()> {
    let res = unsafe { sys::appletInitializeApplicationCopyrightFrameBuffer() };
    crate::result::check(res)
}
pub fn applet_initialize_game_play_recording() -> crate::Result<()> {
    let res = unsafe { sys::appletInitializeGamePlayRecording() };
    crate::result::check(res)
}
pub fn applet_invalidate_transition_layer() -> crate::Result<()> {
    let res = unsafe { sys::appletInvalidateTransitionLayer() };
    crate::result::check(res)
}
pub fn applet_is_auto_power_down_requested(out: &mut bool) -> crate::Result<()> {
    let res = unsafe { sys::appletIsAutoPowerDownRequested(out) };
    crate::result::check(res)
}
pub fn applet_is_auto_sleep_disabled(out: &mut bool) -> crate::Result<()> {
    let res = unsafe { sys::appletIsAutoSleepDisabled(out) };
    crate::result::check(res)
}
pub fn applet_is_force_terminate_application_disabled_for_debug(out: &mut bool) -> crate::Result<()> {
    let res = unsafe { sys::appletIsForceTerminateApplicationDisabledForDebug(out) };
    crate::result::check(res)
}
pub fn applet_is_game_play_recording_supported(flag: &mut bool) -> crate::Result<()> {
    let res = unsafe { sys::appletIsGamePlayRecordingSupported(flag) };
    crate::result::check(res)
}
pub fn applet_is_health_warning_required(out: &mut bool) -> crate::Result<()> {
    let res = unsafe { sys::appletIsHealthWarningRequired(out) };
    crate::result::check(res)
}
pub fn applet_is_home_button_short_pressed_blocked(out: &mut bool) -> crate::Result<()> {
    let res = unsafe { sys::appletIsHomeButtonShortPressedBlocked(out) };
    crate::result::check(res)
}
pub fn applet_is_illuminance_available(out: &mut bool) -> crate::Result<()> {
    let res = unsafe { sys::appletIsIlluminanceAvailable(out) };
    crate::result::check(res)
}
pub fn applet_is_sleep_enabled(out: &mut bool) -> crate::Result<()> {
    let res = unsafe { sys::appletIsSleepEnabled(out) };
    crate::result::check(res)
}
pub fn applet_is_system_buffer_sharing_enabled() -> crate::Result<()> {
    let res = unsafe { sys::appletIsSystemBufferSharingEnabled() };
    crate::result::check(res)
}
pub fn applet_is_vr_mode_curtain_required(out: &mut bool) -> crate::Result<()> {
    let res = unsafe { sys::appletIsVrModeCurtainRequired(out) };
    crate::result::check(res)
}
/// Jumps to a sub application program for development.
///
///
/// # Panics
///
/// Panics if `buffer` is longer than 0x1000 bytes.
pub fn applet_jump_to_sub_application_program_for_development(
    application_id: sys::u64_,
    buffer: &[u8],
) -> crate::Result<()> {
    assert!(buffer.len() <= 0x1000, "storage buffer is longer than 0x1000 bytes");
    let ptr = if buffer.is_empty() {
        core::ptr::null()
    } else {
        buffer.as_ptr().cast()
    };
    let res = unsafe {
        sys::appletJumpToSubApplicationProgramForDevelopment(application_id, ptr, buffer.len())
    };
    crate::result::check(res)
}
pub fn applet_launch_dev_menu() -> crate::Result<()> {
    let res = unsafe { sys::appletLaunchDevMenu() };
    crate::result::check(res)
}
pub fn applet_load_and_apply_idle_policy_settings() -> crate::Result<()> {
    let res = unsafe { sys::appletLoadAndApplyIdlePolicySettings() };
    crate::result::check(res)
}
pub fn applet_lock_accessor_close(a: &mut sys::AppletLockAccessor) {
    unsafe { sys::appletLockAccessorClose(a) };
}
pub fn applet_lock_accessor_lock(a: &mut sys::AppletLockAccessor) -> crate::Result<()> {
    let res = unsafe { sys::appletLockAccessorLock(a) };
    crate::result::check(res)
}
pub fn applet_lock_accessor_try_lock(a: &mut sys::AppletLockAccessor, flag: &mut bool) -> crate::Result<()> {
    let res = unsafe { sys::appletLockAccessorTryLock(a, flag) };
    crate::result::check(res)
}
pub fn applet_lock_accessor_unlock(a: &mut sys::AppletLockAccessor) -> crate::Result<()> {
    let res = unsafe { sys::appletLockAccessorUnlock(a) };
    crate::result::check(res)
}
pub fn applet_lock_foreground() -> crate::Result<()> {
    let res = unsafe { sys::appletLockForeground() };
    crate::result::check(res)
}
pub fn applet_notify_cec_settings_changed() -> crate::Result<()> {
    let res = unsafe { sys::appletNotifyCecSettingsChanged() };
    crate::result::check(res)
}
pub fn applet_open_main_application(a: &mut sys::AppletApplication) -> crate::Result<()> {
    let res = unsafe { sys::appletOpenMainApplication(a) };
    crate::result::check(res)
}
pub fn applet_open_my_gpu_error_handler(g: &mut sys::AppletGpuErrorHandler) -> crate::Result<()> {
    let res = unsafe { sys::appletOpenMyGpuErrorHandler(g) };
    crate::result::check(res)
}
pub fn applet_override_auto_sleep_time_and_dimming_time(inval0: sys::s32, inval1: sys::s32, inval2: sys::s32, inval3: sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::appletOverrideAutoSleepTimeAndDimmingTime(inval0, inval1, inval2, inval3) };
    crate::result::check(res)
}
pub fn applet_perform_system_button_pressing(type_: sys::AppletSystemButtonType) -> crate::Result<()> {
    let res = unsafe { sys::appletPerformSystemButtonPressing(type_) };
    crate::result::check(res)
}
pub fn applet_pop_context(s: &mut sys::AppletStorage) -> crate::Result<()> {
    let res = unsafe { sys::appletPopContext(s) };
    crate::result::check(res)
}
pub fn applet_pop_extra_storage(s: &mut sys::AppletStorage) -> crate::Result<()> {
    let res = unsafe { sys::appletPopExtraStorage(s) };
    crate::result::check(res)
}
pub fn applet_pop_floating_application_for_development(a: &mut sys::AppletApplication) -> crate::Result<()> {
    let res = unsafe { sys::appletPopFloatingApplicationForDevelopment(a) };
    crate::result::check(res)
}
pub fn applet_pop_from_general_channel(s: &mut sys::AppletStorage) -> crate::Result<()> {
    let res = unsafe { sys::appletPopFromGeneralChannel(s) };
    crate::result::check(res)
}
pub fn applet_pop_in_data(s: &mut sys::AppletStorage) -> crate::Result<()> {
    let res = unsafe { sys::appletPopInData(s) };
    crate::result::check(res)
}
pub fn applet_pop_interactive_in_data(s: &mut sys::AppletStorage) -> crate::Result<()> {
    let res = unsafe { sys::appletPopInteractiveInData(s) };
    crate::result::check(res)
}
pub fn applet_pop_launch_parameter(s: &mut sys::AppletStorage, kind: sys::AppletLaunchParameterKind) -> crate::Result<()> {
    let res = unsafe { sys::appletPopLaunchParameter(s, kind) };
    crate::result::check(res)
}
pub fn applet_pop_launch_requested_application(a: &mut sys::AppletApplication) -> crate::Result<()> {
    let res = unsafe { sys::appletPopLaunchRequestedApplication(a) };
    crate::result::check(res)
}
pub fn applet_pop_request_launch_application_for_debug(uids: &mut sys::AccountUid, count: sys::s32, application_id: &mut sys::u64_, total_out: &mut sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::appletPopRequestLaunchApplicationForDebug(uids, count, application_id, total_out) };
    crate::result::check(res)
}
pub fn applet_prepare_for_jit() -> crate::Result<()> {
    let res = unsafe { sys::appletPrepareForJit() };
    crate::result::check(res)
}
pub fn applet_process_message(msg: sys::u32_) -> bool {
    unsafe { sys::appletProcessMessage(msg) }
}
pub fn applet_push_context(s: &mut sys::AppletStorage) -> crate::Result<()> {
    let res = unsafe { sys::appletPushContext(s) };
    crate::result::check(res)
}
pub fn applet_push_interactive_out_data(s: &mut sys::AppletStorage) -> crate::Result<()> {
    let res = unsafe { sys::appletPushInteractiveOutData(s) };
    crate::result::check(res)
}
pub fn applet_push_out_data(s: &mut sys::AppletStorage) -> crate::Result<()> {
    let res = unsafe { sys::appletPushOutData(s) };
    crate::result::check(res)
}
pub fn applet_push_to_applet_bound_channel(s: &mut sys::AppletStorage) -> crate::Result<()> {
    let res = unsafe { sys::appletPushToAppletBoundChannel(s) };
    crate::result::check(res)
}
pub fn applet_push_to_applet_bound_channel_for_debug(s: &mut sys::AppletStorage, channel: sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::appletPushToAppletBoundChannelForDebug(s, channel) };
    crate::result::check(res)
}
pub fn applet_push_to_general_channel(s: &mut sys::AppletStorage) -> crate::Result<()> {
    let res = unsafe { sys::appletPushToGeneralChannel(s) };
    crate::result::check(res)
}
pub fn applet_query_application_play_statistics(stats: &mut sys::PdmApplicationPlayStatistics, application_ids: &sys::u64_, count: sys::s32, total_out: &mut sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::appletQueryApplicationPlayStatistics(stats, application_ids, count, total_out) };
    crate::result::check(res)
}
pub fn applet_query_application_play_statistics_by_uid(uid: sys::AccountUid, stats: &mut sys::PdmApplicationPlayStatistics, application_ids: &sys::u64_, count: sys::s32, total_out: &mut sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::appletQueryApplicationPlayStatisticsByUid(uid, stats, application_ids, count, total_out) };
    crate::result::check(res)
}
/// Reads the general storage for debug into `buffer`.
pub fn applet_read_general_storage_for_debug(
    buffer: &mut [u8],
    id: sys::u64_,
    offset: sys::u64_,
    out_size: &mut sys::u64_,
) -> crate::Result<()> {
    // writable.
    let res = unsafe {
        sys::appletReadGeneralStorageForDebug(
            buffer.as_mut_ptr().cast(),
            buffer.len(),
            id,
            offset,
            out_size,
        )
    };
    crate::result::check(res)
}
/// Reads the theme storage into `buffer`.
pub fn applet_read_theme_storage(
    buffer: &mut [u8],
    offset: sys::u64_,
    transfer_size: &mut sys::u64_,
) -> crate::Result<()> {
    // writable.
    let res = unsafe {
        sys::appletReadThemeStorage(
            buffer.as_mut_ptr().cast(),
            buffer.len(),
            offset,
            transfer_size,
        )
    };
    crate::result::check(res)
}
pub fn applet_release_caller_applet_capture_shared_buffer() -> crate::Result<()> {
    let res = unsafe { sys::appletReleaseCallerAppletCaptureSharedBuffer() };
    crate::result::check(res)
}
pub fn applet_release_last_application_capture_shared_buffer() -> crate::Result<()> {
    let res = unsafe { sys::appletReleaseLastApplicationCaptureSharedBuffer() };
    crate::result::check(res)
}
pub fn applet_release_last_foreground_capture_shared_buffer() -> crate::Result<()> {
    let res = unsafe { sys::appletReleaseLastForegroundCaptureSharedBuffer() };
    crate::result::check(res)
}
pub fn applet_report_user_is_active() -> crate::Result<()> {
    let res = unsafe { sys::appletReportUserIsActive() };
    crate::result::check(res)
}
pub fn applet_request_flush_game_playing_movie_for_debug() -> crate::Result<()> {
    let res = unsafe { sys::appletRequestFlushGamePlayingMovieForDebug() };
    crate::result::check(res)
}
pub fn applet_request_launch_application(application_id: sys::u64_, s: &mut sys::AppletStorage) -> crate::Result<()> {
    let res = unsafe { sys::appletRequestLaunchApplication(application_id, s) };
    crate::result::check(res)
}
pub fn applet_request_launch_application_for_quest(application_id: sys::u64_, s: &mut sys::AppletStorage, attr: &sys::AppletApplicationAttributeForQuest) -> crate::Result<()> {
    let res = unsafe { sys::appletRequestLaunchApplicationForQuest(application_id, s, attr) };
    crate::result::check(res)
}
/// Requests to launch an application with users and an argument buffer.
///
///
/// # Panics
///
/// Panics if `uids` has more than `ACC_USER_LIST_SIZE` entries or if
/// `buffer` is longer than 0x1000 bytes.
pub fn applet_request_launch_application_with_user_and_argument_for_debug(
    application_id: sys::u64_,
    uids: &[sys::AccountUid],
    flag: bool,
    buffer: &[u8],
) -> crate::Result<()> {
    assert!(
        uids.len() <= sys::ACC_USER_LIST_SIZE as usize,
        "too many users"
    );
    assert!(buffer.len() <= 0x1000, "storage buffer is longer than 0x1000 bytes");
    let uids_ptr = if uids.is_empty() {
        core::ptr::null()
    } else {
        uids.as_ptr()
    };
    let buf_ptr = if buffer.is_empty() {
        core::ptr::null()
    } else {
        buffer.as_ptr().cast()
    };
    // `buf_ptr` is readable for `buffer.len()` bytes or null.
    let res = unsafe {
        sys::appletRequestLaunchApplicationWithUserAndArgumentForDebug(
            application_id,
            uids_ptr,
            uids.len() as sys::s32,
            flag,
            buf_ptr,
            buffer.len(),
        )
    };
    crate::result::check(res)
}
pub fn applet_reserve_resource_for_movie_operation() -> crate::Result<()> {
    let res = unsafe { sys::appletReserveResourceForMovieOperation() };
    crate::result::check(res)
}
/// Restarts the current application with an optional storage buffer.
///
///
/// # Panics
///
/// Panics if `buffer` is longer than 0x1000 bytes.
pub fn applet_restart_program(buffer: &[u8]) -> crate::Result<()> {
    assert!(buffer.len() <= 0x1000, "storage buffer is longer than 0x1000 bytes");
    let ptr = if buffer.is_empty() {
        core::ptr::null()
    } else {
        buffer.as_ptr().cast()
    };
    let res = unsafe { sys::appletRestartProgram(ptr, buffer.len()) };
    crate::result::check(res)
}
pub fn applet_save_current_screenshot(option: sys::AlbumReportOption) -> crate::Result<()> {
    let res = unsafe { sys::appletSaveCurrentScreenshot(option) };
    crate::result::check(res)
}
pub fn applet_set_album_image_orientation(orientation: sys::AlbumImageOrientation) -> crate::Result<()> {
    let res = unsafe { sys::appletSetAlbumImageOrientation(orientation) };
    crate::result::check(res)
}
pub fn applet_set_album_image_taken_notification_enabled(flag: bool) -> crate::Result<()> {
    let res = unsafe { sys::appletSetAlbumImageTakenNotificationEnabled(flag) };
    crate::result::check(res)
}
pub fn applet_set_applet_gpu_time_slice(val: sys::s64) -> crate::Result<()> {
    let res = unsafe { sys::appletSetAppletGpuTimeSlice(val) };
    crate::result::check(res)
}
pub fn applet_set_applet_window_visibility(flag: bool) -> crate::Result<()> {
    let res = unsafe { sys::appletSetAppletWindowVisibility(flag) };
    crate::result::check(res)
}
/// Sets the application album user data.
///
///
/// # Panics
///
/// Panics if `buffer` is longer than 0x400 bytes.
pub fn applet_set_application_album_user_data(buffer: &[u8]) -> crate::Result<()> {
    assert!(buffer.len() <= 0x400, "user data is longer than 0x400 bytes");
    let res = unsafe {
        sys::appletSetApplicationAlbumUserData(buffer.as_ptr().cast(), buffer.len())
    };
    crate::result::check(res)
}
/// Sets the RGBA8 application copyright image.
///
///
/// # Panics
///
/// Panics if a coordinate is negative, a dimension is not positive, or if
/// `buffer` has fewer than `width * height * 4` bytes.
#[allow(clippy::too_many_arguments)]
pub fn applet_set_application_copyright_image(
    buffer: &[u8],
    x: sys::s32,
    y: sys::s32,
    width: sys::s32,
    height: sys::s32,
    mode: sys::AppletWindowOriginMode,
) -> crate::Result<()> {
    assert!(x >= 0 && y >= 0, "coordinates must not be negative");
    assert!(width >= 1 && height >= 1, "image dimensions must be positive");
    let needed = (width as usize)
        .checked_mul(height as usize)
        .and_then(|v| v.checked_mul(4))
        .expect("image size overflow");
    assert!(buffer.len() >= needed, "image buffer is too small");
    let res = unsafe {
        sys::appletSetApplicationCopyrightImage(
            buffer.as_ptr().cast(),
            needed,
            x,
            y,
            width,
            height,
            mode,
        )
    };
    crate::result::check(res)
}
pub fn applet_set_application_copyright_visibility(visible: bool) -> crate::Result<()> {
    let res = unsafe { sys::appletSetApplicationCopyrightVisibility(visible) };
    crate::result::check(res)
}
pub fn applet_set_application_memory_reservation(val: sys::u64_) -> crate::Result<()> {
    let res = unsafe { sys::appletSetApplicationMemoryReservation(val) };
    crate::result::check(res)
}
pub fn applet_set_auto_sleep_disabled(flag: bool) -> crate::Result<()> {
    let res = unsafe { sys::appletSetAutoSleepDisabled(flag) };
    crate::result::check(res)
}
pub fn applet_set_auto_sleep_time_and_dimming_time_enabled(flag: bool) -> crate::Result<()> {
    let res = unsafe { sys::appletSetAutoSleepTimeAndDimmingTimeEnabled(flag) };
    crate::result::check(res)
}
pub fn applet_set_cpu_boost_request_priority(priority: sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::appletSetCpuBoostRequestPriority(priority) };
    crate::result::check(res)
}
pub fn applet_set_default_home_button_long_press_time(val: sys::s64) -> crate::Result<()> {
    let res = unsafe { sys::appletSetDefaultHomeButtonLongPressTime(val) };
    crate::result::check(res)
}
pub fn applet_set_desirable_keyboard_layout(layout: sys::SetKeyboardLayout) -> crate::Result<()> {
    let res = unsafe { sys::appletSetDesirableKeyboardLayout(layout) };
    crate::result::check(res)
}
pub fn applet_set_display_magnification(x: f32, y: f32, width: f32, height: f32) -> crate::Result<()> {
    let res = unsafe { sys::appletSetDisplayMagnification(x, y, width, height) };
    crate::result::check(res)
}
pub fn applet_set_expected_master_volume(main_applet_volume: f32, library_applet_volume: f32) -> crate::Result<()> {
    let res = unsafe { sys::appletSetExpectedMasterVolume(main_applet_volume, library_applet_volume) };
    crate::result::check(res)
}
pub fn applet_set_focus_handling_mode(mode: sys::AppletFocusHandlingMode) -> crate::Result<()> {
    let res = unsafe { sys::appletSetFocusHandlingMode(mode) };
    crate::result::check(res)
}
pub fn applet_set_game_play_recording_state(state: bool) -> crate::Result<()> {
    let res = unsafe { sys::appletSetGamePlayRecordingState(state) };
    crate::result::check(res)
}
pub fn applet_set_gpu_time_slice_boost(val: sys::u64_) -> crate::Result<()> {
    let res = unsafe { sys::appletSetGpuTimeSliceBoost(val) };
    crate::result::check(res)
}
pub fn applet_set_handles_request_to_display(flag: bool) -> crate::Result<()> {
    let res = unsafe { sys::appletSetHandlesRequestToDisplay(flag) };
    crate::result::check(res)
}
pub fn applet_set_handling_home_button_short_pressed_enabled(flag: bool) -> crate::Result<()> {
    let res = unsafe { sys::appletSetHandlingHomeButtonShortPressedEnabled(flag) };
    crate::result::check(res)
}
pub fn applet_set_hdcp_authentication_activated(flag: bool) -> crate::Result<()> {
    let res = unsafe { sys::appletSetHdcpAuthenticationActivated(flag) };
    crate::result::check(res)
}
pub fn applet_set_health_warning_showing_state(flag: bool) -> crate::Result<()> {
    let res = unsafe { sys::appletSetHealthWarningShowingState(flag) };
    crate::result::check(res)
}
pub fn applet_set_home_button_double_click_enabled(flag: bool) -> crate::Result<()> {
    let res = unsafe { sys::appletSetHomeButtonDoubleClickEnabled(flag) };
    crate::result::check(res)
}
pub fn applet_set_idle_time_detection_extension(ext: sys::AppletIdleTimeDetectionExtension) -> crate::Result<()> {
    let res = unsafe { sys::appletSetIdleTimeDetectionExtension(ext) };
    crate::result::check(res)
}
pub fn applet_set_input_detection_policy(policy: sys::AppletInputDetectionPolicy) -> crate::Result<()> {
    let res = unsafe { sys::appletSetInputDetectionPolicy(policy) };
    crate::result::check(res)
}
pub fn applet_set_input_detection_source_set(val: sys::u32_) -> crate::Result<()> {
    let res = unsafe { sys::appletSetInputDetectionSourceSet(val) };
    crate::result::check(res)
}
pub fn applet_set_last_application_exit_reason(reason: sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::appletSetLastApplicationExitReason(reason) };
    crate::result::check(res)
}
pub fn applet_set_managed_display_layer_separation_mode(mode: sys::u32_) -> crate::Result<()> {
    let res = unsafe { sys::appletSetManagedDisplayLayerSeparationMode(mode) };
    crate::result::check(res)
}
pub fn applet_set_screen_shot_applet_identity_info(info: &mut sys::AppletIdentityInfo) -> crate::Result<()> {
    let res = unsafe { sys::appletSetScreenShotAppletIdentityInfo(info) };
    crate::result::check(res)
}
pub fn applet_set_screen_shot_permission_globally(flag: bool) -> crate::Result<()> {
    let res = unsafe { sys::appletSetScreenShotPermissionGlobally(flag) };
    crate::result::check(res)
}
pub fn applet_set_terminate_result(res: sys::Result) -> crate::Result<()> {
    let res = unsafe { sys::appletSetTerminateResult(res) };
    crate::result::check(res)
}
pub fn applet_set_transparent_volume_rate(val: f32) -> crate::Result<()> {
    let res = unsafe { sys::appletSetTransparentVolumeRate(val) };
    crate::result::check(res)
}
pub fn applet_set_wireless_priority_mode(mode: sys::AppletWirelessPriorityMode) -> crate::Result<()> {
    let res = unsafe { sys::appletSetWirelessPriorityMode(mode) };
    crate::result::check(res)
}
pub fn applet_should_set_gpu_time_slice_manually(out: &mut bool) -> crate::Result<()> {
    let res = unsafe { sys::appletShouldSetGpuTimeSliceManually(out) };
    crate::result::check(res)
}
pub fn applet_should_sleep_on_boot(out: &mut bool) -> crate::Result<()> {
    let res = unsafe { sys::appletShouldSleepOnBoot(out) };
    crate::result::check(res)
}
pub fn applet_start_reboot_sequence() -> crate::Result<()> {
    let res = unsafe { sys::appletStartRebootSequence() };
    crate::result::check(res)
}
pub fn applet_start_reboot_sequence_for_overlay() -> crate::Result<()> {
    let res = unsafe { sys::appletStartRebootSequenceForOverlay() };
    crate::result::check(res)
}
pub fn applet_start_shutdown_sequence() -> crate::Result<()> {
    let res = unsafe { sys::appletStartShutdownSequence() };
    crate::result::check(res)
}
pub fn applet_start_shutdown_sequence_for_overlay() -> crate::Result<()> {
    let res = unsafe { sys::appletStartShutdownSequenceForOverlay() };
    crate::result::check(res)
}
pub fn applet_start_sleep_sequence(flag: bool) -> crate::Result<()> {
    let res = unsafe { sys::appletStartSleepSequence(flag) };
    crate::result::check(res)
}
pub fn applet_storage_close_tmem(s: &mut sys::AppletStorage) {
    unsafe { sys::appletStorageCloseTmem(s) };
}
pub fn applet_storage_get_handle(s: &mut sys::AppletStorage, out: &mut sys::s64, handle: &mut sys::Handle) -> crate::Result<()> {
    let res = unsafe { sys::appletStorageGetHandle(s, out, handle) };
    crate::result::check(res)
}
/// Maps a TransferMemory storage and returns a guard that unmaps it.
///
/// Calls `appletStorageMap`. `Drop` calls `appletStorageCloseTmem`.
pub fn applet_storage_map(s: &mut Storage) -> crate::Result<StorageMap<'_>> {
    let mut addr: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut size = 0usize;
    // SAFETY: `s.raw` is an open storage and both out pointers are writable.
    let res = unsafe { sys::appletStorageMap(&mut s.raw, &mut addr, &mut size) };
    crate::result::check(res)?;
    let data = if size == 0 {
        // SAFETY: a zero-length slice may use a dangling aligned pointer.
        unsafe {
            core::slice::from_raw_parts_mut(core::ptr::NonNull::<u8>::dangling().as_ptr(), 0)
        }
    } else {
        assert!(!addr.is_null(), "libnx returned a null mapping");
        // SAFETY: libnx mapped `size` writable bytes at `addr`.
        unsafe { core::slice::from_raw_parts_mut(addr.cast::<u8>(), size) }
    };
    Ok(StorageMap { storage: s, data })
}
pub fn applet_take_screen_shot_of_own_layer(flag: bool, capture_buf: sys::AppletCaptureSharedBuffer) -> crate::Result<()> {
    let res = unsafe { sys::appletTakeScreenShotOfOwnLayer(flag, capture_buf) };
    crate::result::check(res)
}
pub fn applet_take_screen_shot_of_own_layer_ex(flag0: bool, immediately: bool, capture_buf: sys::AppletCaptureSharedBuffer) -> crate::Result<()> {
    let res = unsafe { sys::appletTakeScreenShotOfOwnLayerEx(flag0, immediately, capture_buf) };
    crate::result::check(res)
}
pub fn applet_terminate_all_library_applets() -> crate::Result<()> {
    let res = unsafe { sys::appletTerminateAllLibraryApplets() };
    crate::result::check(res)
}
pub fn applet_terminate_application_and_set_reason(reason: sys::Result) -> crate::Result<()> {
    let res = unsafe { sys::appletTerminateApplicationAndSetReason(reason) };
    crate::result::check(res)
}
pub fn applet_try_pop_from_applet_bound_channel(s: &mut sys::AppletStorage) -> crate::Result<()> {
    let res = unsafe { sys::appletTryPopFromAppletBoundChannel(s) };
    crate::result::check(res)
}
pub fn applet_try_pop_from_applet_bound_channel_for_debug(s: &mut sys::AppletStorage, channel: sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::appletTryPopFromAppletBoundChannelForDebug(s, channel) };
    crate::result::check(res)
}
pub fn applet_try_pop_from_friend_invitation_storage_channel(s: &mut sys::AppletStorage) -> crate::Result<()> {
    let res = unsafe { sys::appletTryPopFromFriendInvitationStorageChannel(s) };
    crate::result::check(res)
}
pub fn applet_try_pop_from_notification_storage_channel(s: &mut sys::AppletStorage) -> crate::Result<()> {
    let res = unsafe { sys::appletTryPopFromNotificationStorageChannel(s) };
    crate::result::check(res)
}
pub fn applet_unhook(cookie: &mut sys::AppletHookCookie) {
    unsafe { sys::appletUnhook(cookie) };
}
pub fn applet_unlock_foreground() -> crate::Result<()> {
    let res = unsafe { sys::appletUnlockForeground() };
    crate::result::check(res)
}
pub fn applet_unpop_extra_storage(s: &mut sys::AppletStorage) -> crate::Result<()> {
    let res = unsafe { sys::appletUnpopExtraStorage(s) };
    crate::result::check(res)
}
pub fn applet_unpop_in_data(s: &mut sys::AppletStorage) -> crate::Result<()> {
    let res = unsafe { sys::appletUnpopInData(s) };
    crate::result::check(res)
}
pub fn applet_unreserve_resource_for_movie_operation() -> crate::Result<()> {
    let res = unsafe { sys::appletUnreserveResourceForMovieOperation() };
    crate::result::check(res)
}
pub fn applet_update_caller_applet_capture_image() -> crate::Result<()> {
    let res = unsafe { sys::appletUpdateCallerAppletCaptureImage() };
    crate::result::check(res)
}
pub fn applet_update_default_display_resolution() -> crate::Result<()> {
    let res = unsafe { sys::appletUpdateDefaultDisplayResolution() };
    crate::result::check(res)
}
pub fn applet_update_last_foreground_capture_image() -> crate::Result<()> {
    let res = unsafe { sys::appletUpdateLastForegroundCaptureImage() };
    crate::result::check(res)
}
/// Writes the general storage for debug from `buffer`.
pub fn applet_write_general_storage_for_debug(
    buffer: &[u8],
    id: sys::u64_,
    offset: sys::u64_,
) -> crate::Result<()> {
    let res = unsafe {
        sys::appletWriteGeneralStorageForDebug(
            buffer.as_ptr().cast(),
            buffer.len(),
            id,
            offset,
        )
    };
    crate::result::check(res)
}
/// Writes the theme storage from `buffer`.
pub fn applet_write_theme_storage(buffer: &[u8], offset: sys::u64_) -> crate::Result<()> {
    let res = unsafe {
        sys::appletWriteThemeStorage(buffer.as_ptr().cast(), buffer.len(), offset)
    };
    crate::result::check(res)
}
