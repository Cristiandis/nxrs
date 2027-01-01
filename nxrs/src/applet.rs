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
use core::mem;
use core::ptr::NonNull;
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
pub fn suppress_disabling_sleep_temporarily(nanoseconds: u64) -> crate::Result<()> {
    // SAFETY: `nanoseconds` is a plain integer.
    let res = unsafe { sys::appletSuppressDisablingSleepTemporarily(nanoseconds) };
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
pub fn set_request_exit_to_library_applet_at_execute_next_program_enabled() -> crate::Result<()> {
    let res = unsafe { sys::appletSetRequestExitToLibraryAppletAtExecuteNextProgramEnabled() };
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
pub fn set_requires_capture_button_short_pressed_message(enabled: bool) -> crate::Result<()> {
    let res = unsafe { sys::appletSetRequiresCaptureButtonShortPressedMessage(enabled) };
    crate::result::check(res)
}

/// Returns the cached applet resource user id.
pub fn resource_user_id() -> u64 {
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
///
/// `unknown` has no known meaning; official software passes 0.
pub fn begin_blocking_home_button_short_and_long_pressed(unknown: i64) -> crate::Result<()> {
    let res = unsafe { sys::appletBeginBlockingHomeButtonShortAndLongPressed(unknown as sys::s64) };
    crate::result::check(res)
}

/// Ends blocking short and long home button presses.
pub fn end_blocking_home_button_short_and_long_pressed() -> crate::Result<()> {
    let res = unsafe { sys::appletEndBlockingHomeButtonShortAndLongPressed() };
    crate::result::check(res)
}

/// Blocks short home button presses.
pub fn begin_blocking_home_button(nanoseconds: i64) -> crate::Result<()> {
    let res = unsafe { sys::appletBeginBlockingHomeButton(nanoseconds as sys::s64) };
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
pub fn set_delay_time_to_abort_on_gpu_error(nanoseconds: u64) -> crate::Result<()> {
    let res = unsafe { sys::appletSetDelayTimeToAbortOnGpuError(nanoseconds) };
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

/// A block of data that applets pass to each other.
///
/// Functions that send a storage take it by value, because libnx closes it
/// when it is sent. Dropping it calls `appletStorageClose`.
///
/// Transfer memory that the other applet still uses when this value is dropped
/// is not freed, because the allocator must not reuse it.
pub struct Storage {
    raw: sys::AppletStorage,
    has_tmem: bool,
}

impl Storage {
    pub(crate) fn from_raw(raw: sys::AppletStorage) -> Self {
        Self {
            raw,
            has_tmem: false,
        }
    }

    pub(crate) fn raw_mut(&mut self) -> &mut sys::AppletStorage {
        &mut self.raw
    }

    /// Creates a storage of `size` bytes.
    pub fn new(size: usize) -> crate::Result<Self> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut raw: sys::AppletStorage = unsafe { mem::zeroed() };
        // SAFETY: `raw` is writable.
        crate::result::check(unsafe { sys::appletCreateStorage(&mut raw, size as sys::s64) })?;
        Ok(Self {
            raw,
            has_tmem: false,
        })
    }

    /// Creates a storage that holds a copy of `data`.
    pub fn from_bytes(data: &[u8]) -> crate::Result<Self> {
        let mut storage = Self::new(data.len())?;
        storage.write(0, data)?;
        Ok(storage)
    }

    /// Returns the storage size in bytes.
    pub fn size(&mut self) -> crate::Result<usize> {
        let mut size: sys::s64 = 0;
        // SAFETY: `raw` is an open storage.
        crate::result::check(unsafe { sys::appletStorageGetSize(&mut self.raw, &mut size) })?;
        Ok(size as usize)
    }

    /// Writes `data` at `offset`.
    ///
    /// The system returns an error when the range is outside the storage.
    pub fn write(&mut self, offset: usize, data: &[u8]) -> crate::Result<()> {
        // SAFETY: `data` is readable for its length.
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

    /// Fills `out` with the bytes at `offset`.
    ///
    /// The system returns an error when the range is outside the storage.
    pub fn read(&mut self, offset: usize, out: &mut [u8]) -> crate::Result<()> {
        // SAFETY: `out` is writable for its length.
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

    /// Gets data for a HandleStorage originally from `appletCreateHandleStorage` input.
    ///
    /// Only available on 2.0.0+.
    ///
    /// Calls `appletStorageGetHandle`.
    pub fn handle(&mut self) -> crate::Result<(i64, sys::Handle)> {
        let mut out: sys::s64 = 0;
        let mut handle: sys::Handle = 0;
        let res = unsafe { sys::appletStorageGetHandle(&mut self.raw, &mut out, &mut handle) };
        crate::result::check(res)?;
        Ok((out, handle))
    }

    /// Maps the transfer memory of a handle storage into this process.
    ///
    /// Calls `appletStorageMap`. Dropping the result unmaps the memory.
    ///
    /// # Panics
    ///
    /// Panics if this storage was created here with its own transfer memory,
    /// for example by [`create_handle_storage_tmem`].
    pub fn map(&mut self) -> crate::Result<StorageMap<'_>> {
        assert!(!self.has_tmem, "the storage already owns transfer memory");
        let mut address: *mut core::ffi::c_void = core::ptr::null_mut();
        let mut size = 0usize;
        // SAFETY: `raw` is an open storage without transfer memory state.
        let res = unsafe { sys::appletStorageMap(&mut self.raw, &mut address, &mut size) };
        crate::result::check(res)?;
        Ok(StorageMap {
            address: NonNull::new(address.cast()),
            size,
            storage: self,
        })
    }
}

impl Drop for Storage {
    fn drop(&mut self) {
        if self.has_tmem {
            // SAFETY: this value owns the transfer memory.
            unsafe { crate::tmem::close(&mut self.raw.tmem) };
        }
        // SAFETY: this value owns the storage. Sending it leaves a closed
        // service behind, which libnx ignores here.
        unsafe { sys::appletStorageClose(&mut self.raw) };
    }
}

/// The mapped transfer memory of a [`Storage`].
///
/// Another process can change the bytes at any time, so they are copied in and
/// out instead of being borrowed.
pub struct StorageMap<'a> {
    storage: &'a mut Storage,
    address: Option<NonNull<u8>>,
    size: usize,
}

impl StorageMap<'_> {
    /// Returns the size of the mapping in bytes.
    pub fn size(&self) -> usize {
        self.size
    }

    /// Copies the bytes at `offset` into `out`.
    ///
    /// # Panics
    ///
    /// Panics if the range is outside the mapping.
    pub fn read(&self, offset: usize, out: &mut [u8]) {
        if let Some(address) = self.address {
            // SAFETY: libnx mapped `size` readable bytes at `address`.
            unsafe { crate::tmem::read_shared(address, self.size, offset, out) };
        } else {
            assert!(out.is_empty(), "memory range is outside the mapping");
        }
    }

    /// Copies `data` to `offset`.
    ///
    /// # Panics
    ///
    /// Panics if the range is outside the mapping.
    pub fn write(&mut self, offset: usize, data: &[u8]) {
        if let Some(address) = self.address {
            // SAFETY: libnx mapped `size` writable bytes at `address`.
            unsafe { crate::tmem::write_shared(address, self.size, offset, data) };
        } else {
            assert!(data.is_empty(), "memory range is outside the mapping");
        }
    }
}

impl Drop for StorageMap<'_> {
    fn drop(&mut self) {
        // SAFETY: the mapping came from `appletStorageMap`, and libnx documents
        // this call for unmapping it.
        unsafe { sys::appletStorageCloseTmem(&mut self.storage.raw) };
    }
}

/// Acquire the CallerApplet CaptureSharedBuffer.
///
/// Only available with 4.0.0+.
///
/// Calls `appletAcquireCallerAppletCaptureSharedBuffer`.
pub fn acquire_caller_applet_capture_shared_buffer() -> crate::Result<(bool, i32)> {
    let mut flag: bool = false;
    let mut id: sys::s32 = 0;
    let res = unsafe { sys::appletAcquireCallerAppletCaptureSharedBuffer(&mut flag, &mut id) };
    crate::result::check(res)?;
    Ok((flag, id))
}

/// Acquire the LastApplication CaptureSharedBuffer.
///
/// Only available with 4.0.0+.
///
/// Calls `appletAcquireLastApplicationCaptureSharedBuffer`.
pub fn acquire_last_application_capture_shared_buffer() -> crate::Result<(bool, i32)> {
    let mut flag: bool = false;
    let mut id: sys::s32 = 0;
    let res = unsafe { sys::appletAcquireLastApplicationCaptureSharedBuffer(&mut flag, &mut id) };
    crate::result::check(res)?;
    Ok((flag, id))
}

/// Acquire the LastForeground CaptureSharedBuffer.
///
/// Only available with 4.0.0+.
///
/// Calls `appletAcquireLastForegroundCaptureSharedBuffer`.
pub fn acquire_last_foreground_capture_shared_buffer() -> crate::Result<(bool, i32)> {
    let mut flag: bool = false;
    let mut id: sys::s32 = 0;
    let res = unsafe { sys::appletAcquireLastForegroundCaptureSharedBuffer(&mut flag, &mut id) };
    crate::result::check(res)?;
    Ok((flag, id))
}

/// Clears the StorageChannel/saved-ApplicationId used by
/// `appletAlarmSettingNotificationEnableAppEventReserve`.
///
/// Only available on 9.0.0+.
///
/// Calls `appletAlarmSettingNotificationDisableAppEventReserve`.
pub fn alarm_setting_notification_disable_app_event_reserve() -> crate::Result<()> {
    let res = unsafe { sys::appletAlarmSettingNotificationDisableAppEventReserve() };
    crate::result::check(res)
}

/// Clears a StorageChannel, pushes the input storage there, and writes the ApplicationId into
/// state.
///
/// Only available on 9.0.0+.
///
/// Calls `appletAlarmSettingNotificationEnableAppEventReserve`.
pub fn alarm_setting_notification_enable_app_event_reserve(
    mut s: Storage,
    application_id: sys::u64_,
) -> crate::Result<()> {
    let res = unsafe {
        sys::appletAlarmSettingNotificationEnableAppEventReserve(&mut s.raw, application_id)
    };
    crate::result::check(res)
}

/// Pushes an app event notify buffer.
pub fn alarm_setting_notification_push_app_event_notify(buffer: &[u8]) -> crate::Result<()> {
    let res = unsafe {
        sys::appletAlarmSettingNotificationPushAppEventNotify(
            buffer.as_ptr().cast(),
            buffer.len() as u64,
        )
    };
    crate::result::check(res)
}

/// Approve the display requested by ::`AppletMessage_RequestToDisplay`, see also
/// `appletSetHandlesRequestToDisplay`.
///
/// Calls `appletApproveToDisplay`.
pub fn approve_to_display() -> crate::Result<()> {
    let res = unsafe { sys::appletApproveToDisplay() };
    crate::result::check(res)
}

/// AreAnyLibraryAppletsLeft which were created by the current applet.
///
/// Calls `appletAreAnyLibraryAppletsLeft`.
pub fn are_any_library_applets_left() -> crate::Result<bool> {
    let mut out: bool = false;
    let res = unsafe { sys::appletAreAnyLibraryAppletsLeft(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Enables HID input for the OverlayApplet, without disabling input for the foreground
/// applet. Generally `appletBeginToWatchShortHomeButtonMessage` /
/// appletEndToWatchShortHomeButtonMessage should be used instead.
///
/// Only available with `AppletType_OverlayApplet` on 5.0.0+.
///
/// Calls `appletBeginToObserveHidInputForDevelop`.
pub fn begin_to_observe_hid_input_for_develop() -> crate::Result<()> {
    let res = unsafe { sys::appletBeginToObserveHidInputForDevelop() };
    crate::result::check(res)
}

/// Stops forwarding the input to the foreground app.
///
/// Only available with `AppletType_OverlayApplet`.
///
/// Calls `appletBeginToWatchShortHomeButtonMessage`.
pub fn begin_to_watch_short_home_button_message() -> crate::Result<()> {
    let res = unsafe { sys::appletBeginToWatchShortHomeButtonMessage() };
    crate::result::check(res)
}

/// CanUseApplicationCore.
///
/// Only available with `AppletType_LibraryApplet`.
///
/// Calls `appletCanUseApplicationCore`.
pub fn can_use_application_core() -> crate::Result<bool> {
    let mut out: bool = false;
    let res = unsafe { sys::appletCanUseApplicationCore(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Change the MainApplet MasterVolume.
///
/// Calls `appletChangeMainAppletMasterVolume`.
///
/// libnx does not know what `unknown` means.
pub fn change_main_applet_master_volume(volume: f32, unknown: sys::u64_) -> crate::Result<()> {
    let res = unsafe { sys::appletChangeMainAppletMasterVolume(volume, unknown) };
    crate::result::check(res)
}

/// Clear the `AppletTransitionBuffer` with the specified color.
///
/// Only available with 3.0.0+.
///
/// Calls `appletClearAppletTransitionBuffer`.
pub fn clear_applet_transition_buffer(color: sys::u32_) -> crate::Result<()> {
    let res = unsafe { sys::appletClearAppletTransitionBuffer(color) };
    crate::result::check(res)
}

/// Clear the input CaptureSharedBuffer with the specified color.
///
/// Only available with 3.0.0+.
///
/// Calls `appletClearCaptureBuffer`.
pub fn clear_capture_buffer(
    flag: bool,
    capture_buf: sys::AppletCaptureSharedBuffer,
    color: sys::u32_,
) -> crate::Result<()> {
    let res = unsafe { sys::appletClearCaptureBuffer(flag, capture_buf, color) };
    crate::result::check(res)
}

/// Copies image data from a CaptureSharedBuffer to another CaptureSharedBuffer.
///
/// Only available with 5.0.0+.
///
/// Calls `appletCopyBetweenCaptureBuffers`.
pub fn copy_between_capture_buffers(
    dst_capture_buf: sys::AppletCaptureSharedBuffer,
    src_capture_buf: sys::AppletCaptureSharedBuffer,
) -> crate::Result<()> {
    let res = unsafe { sys::appletCopyBetweenCaptureBuffers(dst_capture_buf, src_capture_buf) };
    crate::result::check(res)
}

/// Creates an Application.
///
/// Only available with `AppletType_SystemApplet`.
///
/// Calls `appletCreateApplication`.
pub fn create_application(application_id: sys::u64_) -> crate::Result<Application> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut raw: sys::AppletApplication = unsafe { mem::zeroed() };
    let res = unsafe { sys::appletCreateApplication(&mut raw, application_id) };
    crate::result::check(res)?;
    Ok(Application { raw })
}

/// CreateGameMovieTrimmer. Do not use this directly, use `grcTrimGameMovie` instead.
///
/// Only available with `AppletType_LibraryApplet` on 4.0.0+.
///
/// Calls `appletCreateGameMovieTrimmer`.
pub fn create_game_movie_trimmer(
    tmem: &mut crate::tmem::TransferMemory,
) -> crate::Result<sys::Service> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut raw: sys::Service = unsafe { mem::zeroed() };
    let res = unsafe { sys::appletCreateGameMovieTrimmer(&mut raw, tmem.raw_mut()) };
    crate::result::check(res)?;
    Ok(raw)
}

/// Creates a GeneralStorage with the specified Id and size.
///
/// Only available on 18.0.0+.
///
/// Calls `appletCreateGeneralStorageForDebug`.
pub fn create_general_storage_for_debug(id: sys::u64_, size: sys::u64_) -> crate::Result<()> {
    let res = unsafe { sys::appletCreateGeneralStorageForDebug(id, size) };
    crate::result::check(res)
}

/// Creates a HandleStorage.
///
/// Only available on 2.0.0+.
///
/// Calls `appletCreateHandleStorage`.
///
/// The other applet gets `value` and `handle` back from [`Storage::handle`].
pub fn create_handle_storage(value: sys::s64, handle: sys::Handle) -> crate::Result<Storage> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut raw: sys::AppletStorage = unsafe { mem::zeroed() };
    let res = unsafe { sys::appletCreateHandleStorage(&mut raw, value, handle) };
    crate::result::check(res)?;
    Ok(Storage {
        raw,
        has_tmem: false,
    })
}

/// Creates a handle storage with a TransferMemory allocated by libnx.
///
/// Calls `appletCreateHandleStorageTmem` with a null buffer. `Drop`
/// closes the TransferMemory and the storage.
pub fn create_handle_storage_tmem(size: usize) -> crate::Result<Storage> {
    let mut raw: sys::AppletStorage = unsafe { mem::zeroed() };
    let res = unsafe {
        sys::appletCreateHandleStorageTmem(&mut raw, core::ptr::null_mut(), size as sys::s64)
    };
    crate::result::check(res)?;
    Ok(Storage {
        raw,
        has_tmem: true,
    })
}

/// Creates the managed display layer.
///
/// Calls `appletCreateManagedDisplayLayer`.
pub fn create_managed_display_layer() -> crate::Result<u64> {
    let mut out: sys::u64_ = 0;
    let res = unsafe { sys::appletCreateManagedDisplayLayer(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Creates the managed display separable layer.
///
/// Only available with 10.0.0+.
///
/// Calls `appletCreateManagedDisplaySeparableLayer`.
pub fn create_managed_display_separable_layer() -> crate::Result<(u64, u64)> {
    let mut display_layer: sys::u64_ = 0;
    let mut recording_layer: sys::u64_ = 0;
    let res = unsafe {
        sys::appletCreateManagedDisplaySeparableLayer(&mut display_layer, &mut recording_layer)
    };
    crate::result::check(res)?;
    Ok((display_layer, recording_layer))
}

/// CreateMovieMaker. Do not use this directly, use `grcCreateMovieMaker` instead.
///
/// Only available with `AppletType_*Application` on 5.0.0+.
///
/// Calls `appletCreateMovieMaker`.
pub fn create_movie_maker(tmem: &mut crate::tmem::TransferMemory) -> crate::Result<sys::Service> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut raw: sys::Service = unsafe { mem::zeroed() };
    let res = unsafe { sys::appletCreateMovieMaker(&mut raw, tmem.raw_mut()) };
    crate::result::check(res)?;
    Ok(raw)
}

/// Creates a SystemApplication.
///
/// Only available with `AppletType_SystemApplet`.
///
/// Calls `appletCreateSystemApplication`.
pub fn create_system_application(system_application_id: sys::u64_) -> crate::Result<Application> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut raw: sys::AppletApplication = unsafe { mem::zeroed() };
    let res = unsafe { sys::appletCreateSystemApplication(&mut raw, system_application_id) };
    crate::result::check(res)?;
    Ok(Application { raw })
}

/// Creates a TransferMemory storage with memory allocated by libnx.
///
/// Calls `appletCreateTransferMemoryStorage` with a null buffer. `Drop`
/// closes the TransferMemory and the storage.
pub fn create_transfer_memory_storage(size: i64, writable: bool) -> crate::Result<Storage> {
    let mut raw: sys::AppletStorage = unsafe { mem::zeroed() };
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

/// Forwards input to the foreground app.
///
/// Only available with `AppletType_OverlayApplet`.
///
/// Calls `appletEndToWatchShortHomeButtonMessage`.
pub fn end_to_watch_short_home_button_message() -> crate::Result<()> {
    let res = unsafe { sys::appletEndToWatchShortHomeButtonMessage() };
    crate::result::check(res)
}
/// Executes a program with an optional storage buffer.
///
/// # Panics
///
/// Panics if `buffer` is longer than 0x1000 bytes.
pub fn execute_program(program_index: sys::s32, buffer: &[u8]) -> crate::Result<()> {
    assert!(
        buffer.len() <= 0x1000,
        "storage buffer is longer than 0x1000 bytes"
    );
    let ptr = if buffer.is_empty() {
        core::ptr::null()
    } else {
        buffer.as_ptr().cast()
    };
    let res = unsafe { sys::appletExecuteProgram(program_index, ptr, buffer.len()) };
    crate::result::check(res)
}

/// Exit applet, called automatically during app exit.
///
/// Calls `appletExit`.
pub fn exit() {
    unsafe { sys::appletExit() };
}

/// Exit the application and return to the kiosk demo menu. This terminates the current
/// process. This will enter an infinite-sleep-loop on success.
///
/// Only available with `AppletType_*Application` on 4.0.0+, on kiosk systems (QuestFlag set).
///
/// Calls `appletExitAndRequestToShowThanksMessage`.
pub fn exit_and_request_to_show_thanks_message() -> crate::Result<()> {
    let res = unsafe { sys::appletExitAndRequestToShowThanksMessage() };
    crate::result::check(res)
}

/// Clears the StorageChannel/saved-ApplicationId used by
/// `appletFriendInvitationSetApplicationParameter`.
///
/// Only available on 9.0.0+.
///
/// Calls `appletFriendInvitationClearApplicationParameter`.
pub fn friend_invitation_clear_application_parameter() -> crate::Result<()> {
    let res = unsafe { sys::appletFriendInvitationClearApplicationParameter() };
    crate::result::check(res)
}
/// Pushes a friend invitation application parameter buffer.
pub fn friend_invitation_push_application_parameter(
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

/// Clears a StorageChannel, pushes the input storage there, and writes the ApplicationId into
/// state.
///
/// Only available on 9.0.0+.
///
/// Calls `appletFriendInvitationSetApplicationParameter`.
pub fn friend_invitation_set_application_parameter(
    mut s: Storage,
    application_id: sys::u64_,
) -> crate::Result<()> {
    let res =
        unsafe { sys::appletFriendInvitationSetApplicationParameter(&mut s.raw, application_id) };
    crate::result::check(res)
}

/// Gets the cached `AppletInfo` loaded during `appletInitialize`. This will return NULL when
/// the info is not initialized, due to not running as `AppletType_LibraryApplet`, or when any
/// of the used cmds fail.
///
/// Only available with `AppletType_LibraryApplet`.
///
/// Calls `appletGetAppletInfo`.
pub fn applet_info() -> *mut sys::AppletInfo {
    unsafe { sys::appletGetAppletInfo() }
}

/// Gets the `AppletResourceUsageInfo`.
///
/// Only available on 6.0.0+.
///
/// Calls `appletGetAppletResourceUsageInfo`.
pub fn applet_resource_usage_info() -> crate::Result<sys::AppletResourceUsageInfo> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut info: sys::AppletResourceUsageInfo = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::appletGetAppletResourceUsageInfo(&mut info) };
    crate::result::check(res)?;
    Ok(info)
}

/// Gets the ApplicationId for displaying the logo screen during application launch.
///
/// Only available with `AppletType_OverlayApplet`.
///
/// Calls `appletGetApplicationIdForLogo`.
pub fn application_id_for_logo() -> crate::Result<u64> {
    let mut application_id: sys::u64_ = 0;
    let res = unsafe { sys::appletGetApplicationIdForLogo(&mut application_id) };
    crate::result::check(res)?;
    Ok(application_id)
}
/// Gets the caller applet capture image (1280x720 RGBA8).
///
/// # Panics
///
/// Panics if `buffer` is not exactly 0x384000 bytes.
pub fn caller_applet_capture_image_ex(buffer: &mut [u8]) -> crate::Result<bool> {
    let mut flag: bool = false;
    assert_eq!(
        buffer.len(),
        0x384000,
        "capture image buffer must be 0x384000 bytes"
    );
    let res = unsafe {
        sys::appletGetCallerAppletCaptureImageEx(
            buffer.as_mut_ptr().cast(),
            buffer.len(),
            &mut flag,
        )
    };
    crate::result::check(res)?;
    Ok(flag)
}

/// Gets the `AppletIdentityInfo` for the CallerApplet.
///
/// Only available with `AppletType_LibraryApplet`.
///
/// Calls `appletGetCallerAppletIdentityInfo`.
pub fn caller_applet_identity_info() -> crate::Result<sys::AppletIdentityInfo> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut info: sys::AppletIdentityInfo = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::appletGetCallerAppletIdentityInfo(&mut info) };
    crate::result::check(res)?;
    Ok(info)
}

/// Gets an array of `AppletIdentityInfo` for the CallerStack.
///
/// Only available with `AppletType_LibraryApplet` on 3.0.0+.
///
/// Calls `appletGetCallerAppletIdentityInfoStack`.
pub fn caller_applet_identity_info_stack(
    stack: &mut [sys::AppletIdentityInfo],
) -> crate::Result<usize> {
    let mut total: sys::s32 = 0;
    // SAFETY: the count passed to libnx is the length of the slice it is paired with.
    let res = unsafe {
        sys::appletGetCallerAppletIdentityInfoStack(
            stack.as_mut_ptr(),
            crate::slice_len(stack),
            &mut total,
        )
    };
    crate::result::check(res)?;
    Ok(total as usize)
}

/// Gets the current Illuminance from the light sensor.
///
/// Only available with 3.0.0+.
///
/// Calls `appletGetCurrentIlluminance`.
pub fn current_illuminance() -> crate::Result<f32> {
    let mut f_lux: f32 = 0.0;
    let res = unsafe { sys::appletGetCurrentIlluminance(&mut f_lux) };
    crate::result::check(res)?;
    Ok(f_lux)
}

/// Gets the current Illuminance from the light sensor. Same as `appletGetCurrentIlluminance`
/// except for the additional param.
///
/// Only available with 5.0.0+.
///
/// Calls `appletGetCurrentIlluminanceEx`.
pub fn current_illuminance_ex() -> crate::Result<(bool, f32)> {
    let mut b_over_limit: bool = false;
    let mut f_lux: f32 = 0.0;
    let res = unsafe { sys::appletGetCurrentIlluminanceEx(&mut b_over_limit, &mut f_lux) };
    crate::result::check(res)?;
    Ok((b_over_limit, f_lux))
}

/// Gets an Event which is signaled when the output from `appletGetDefaultDisplayResolution`
/// changes.
///
/// Only available with 3.0.0+.
///
/// Calls `appletGetDefaultDisplayResolutionChangeEvent`.
pub fn default_display_resolution_change_event() -> crate::Result<crate::sync::Event> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::appletGetDefaultDisplayResolutionChangeEvent(&mut out_event) };
    crate::result::check(res)?;
    // SAFETY: libnx filled in the event and this is its only owner.
    Ok(unsafe { crate::sync::Event::from_raw(out_event) })
}

/// Gets the DesirableKeyboardLayout previously set by `appletSetDesirableKeyboardLayout`. An
/// error is returned when it's not set.
///
/// Only available with `AppletType_LibraryApplet` on 4.0.0+.
///
/// Calls `appletGetDesirableKeyboardLayout`.
pub fn desirable_keyboard_layout() -> crate::Result<sys::SetKeyboardLayout> {
    let mut layout: sys::SetKeyboardLayout = 0;
    let res = unsafe { sys::appletGetDesirableKeyboardLayout(&mut layout) };
    crate::result::check(res)?;
    Ok(layout)
}

/// Gets the DisplayLogicalResolution.
///
/// Only available with `AppletType_SystemApplet`, `AppletType_LibraryApplet`, or
/// `AppletType_OverlayApplet`, on 8.0.0+.
///
/// Calls `appletGetDisplayLogicalResolution`.
pub fn display_logical_resolution() -> crate::Result<(i32, i32)> {
    let mut width: sys::s32 = 0;
    let mut height: sys::s32 = 0;
    let res = unsafe { sys::appletGetDisplayLogicalResolution(&mut width, &mut height) };
    crate::result::check(res)?;
    Ok((width, height))
}

/// Gets the ExpectedMasterVolume for MainApplet and `LibraryApplet`.
///
/// Calls `appletGetExpectedMasterVolume`.
pub fn expected_master_volume() -> crate::Result<(f32, f32)> {
    let mut main_applet_volume: f32 = 0.0;
    let mut library_applet_volume: f32 = 0.0;
    let res = unsafe {
        sys::appletGetExpectedMasterVolume(&mut main_applet_volume, &mut library_applet_volume)
    };
    crate::result::check(res)?;
    Ok((main_applet_volume, library_applet_volume))
}

/// Gets the focus state.
///
/// Calls `appletGetFocusState`.
pub fn focus_state() -> sys::AppletFocusState {
    unsafe { sys::appletGetFocusState() }
}

/// Gets an Event which is signaled when a new storage is available with
/// `appletTryPopFromFriendInvitationStorageChannel` where previously no storage was
/// available, this event is automatically cleared by the system once the last storage is
/// popped.
///
/// Only available with `AppletType_*Application` on 9.0.0+.
///
/// Calls `appletGetFriendInvitationStorageChannelEvent`.
pub fn friend_invitation_storage_channel_event() -> crate::Result<crate::sync::Event> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::appletGetFriendInvitationStorageChannelEvent(&mut out_event) };
    crate::result::check(res)?;
    // SAFETY: libnx filled in the event and this is its only owner.
    Ok(unsafe { crate::sync::Event::from_raw(out_event) })
}

/// Gets an Event which is signaled for GpuErrorDetected.
///
/// Only available with `AppletType_*Application` on 8.0.0+, or with
/// `AppletType_LibraryApplet` on 9.0.0+.
///
/// Calls `appletGetGpuErrorDetectedSystemEvent`.
pub fn gpu_error_detected_system_event() -> crate::Result<crate::sync::Event> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::appletGetGpuErrorDetectedSystemEvent(&mut out_event) };
    crate::result::check(res)?;
    // SAFETY: libnx filled in the event and this is its only owner.
    Ok(unsafe { crate::sync::Event::from_raw(out_event) })
}

/// Gets an Event which is signaled for HdcpAuthenticationFailed.
///
/// Only available with `AppletType_SystemApplet` on 4.0.0+, or on 15.0.0+ with
/// `AppletType_LibraryApplet`/`AppletType_OverlayApplet`.
///
/// Calls `appletGetHdcpAuthenticationFailedEvent`.
pub fn hdcp_authentication_failed_event() -> crate::Result<crate::sync::Event> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::appletGetHdcpAuthenticationFailedEvent(&mut out_event) };
    crate::result::check(res)?;
    // SAFETY: libnx filled in the event and this is its only owner.
    Ok(unsafe { crate::sync::Event::from_raw(out_event) })
}

/// Gets an Event which is signaled when the output from `appletGetHdcpAuthenticationState`
/// changes.
///
/// Only available with 4.0.0+.
///
/// Calls `appletGetHdcpAuthenticationStateChangeEvent`.
pub fn hdcp_authentication_state_change_event() -> crate::Result<crate::sync::Event> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::appletGetHdcpAuthenticationStateChangeEvent(&mut out_event) };
    crate::result::check(res)?;
    // SAFETY: libnx filled in the event and this is its only owner.
    Ok(unsafe { crate::sync::Event::from_raw(out_event) })
}

/// Gets the health warning disappeared system event.
///
/// Only available with `AppletType_*Application` on 9.0.0+.
///
/// Calls `appletGetHealthWarningDisappearedSystemEvent`.
pub fn health_warning_disappeared_system_event() -> crate::Result<crate::sync::Event> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::appletGetHealthWarningDisappearedSystemEvent(&mut out_event) };
    crate::result::check(res)?;
    // SAFETY: libnx filled in the event and this is its only owner.
    Ok(unsafe { crate::sync::Event::from_raw(out_event) })
}

/// Gets whether HomeButtonDoubleClick is enabled.
///
/// Only available with `AppletType_SystemApplet`, `AppletType_LibraryApplet`, or
/// `AppletType_OverlayApplet`, on 8.0.0+.
///
/// Calls `appletGetHomeButtonDoubleClickEnabled`.
pub fn home_button_double_click_enabled() -> crate::Result<bool> {
    let mut out: bool = false;
    let res = unsafe { sys::appletGetHomeButtonDoubleClickEnabled(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Gets a `AppletLockAccessor` for HomeButtonReader.
///
/// Calls `appletGetHomeButtonReaderLockAccessor`.
pub fn home_button_reader_lock_accessor() -> crate::Result<LockAccessor> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut raw: sys::AppletLockAccessor = unsafe { mem::zeroed() };
    let res = unsafe { sys::appletGetHomeButtonReaderLockAccessor(&mut raw) };
    crate::result::check(res)?;
    Ok(LockAccessor { raw })
}

/// Gets a `AppletLockAccessor` for HomeButtonWriter.
///
/// Only available with `AppletType_SystemApplet`, or on 15.0.0+ with
/// `AppletType_LibraryApplet`.
///
/// Calls `appletGetHomeButtonWriterLockAccessor`.
pub fn home_button_writer_lock_accessor() -> crate::Result<LockAccessor> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut raw: sys::AppletLockAccessor = unsafe { mem::zeroed() };
    let res = unsafe { sys::appletGetHomeButtonWriterLockAccessor(&mut raw) };
    crate::result::check(res)?;
    Ok(LockAccessor { raw })
}

/// Gets the value set by `appletSetIdleTimeDetectionExtension`.
///
/// Calls `appletGetIdleTimeDetectionExtension`.
pub fn idle_time_detection_extension() -> crate::Result<sys::AppletIdleTimeDetectionExtension> {
    let mut ext: sys::AppletIdleTimeDetectionExtension = 0;
    let res = unsafe { sys::appletGetIdleTimeDetectionExtension(&mut ext) };
    crate::result::check(res)?;
    Ok(ext)
}
/// Gets the last application capture image (1280x720 RGBA8).
///
/// # Panics
///
/// Panics if `buffer` is not exactly 0x384000 bytes.
pub fn last_application_capture_image_ex(buffer: &mut [u8]) -> crate::Result<bool> {
    let mut flag: bool = false;
    assert_eq!(
        buffer.len(),
        0x384000,
        "capture image buffer must be 0x384000 bytes"
    );
    let res = unsafe {
        sys::appletGetLastApplicationCaptureImageEx(
            buffer.as_mut_ptr().cast(),
            buffer.len(),
            &mut flag,
        )
    };
    crate::result::check(res)?;
    Ok(flag)
}

/// Gets the last application exit reason.
///
/// Only available with `AppletType_*Application` on 11.0.0+.
///
/// Calls `appletGetLastApplicationExitReason`.
pub fn last_application_exit_reason() -> crate::Result<i32> {
    let mut out: sys::s32 = 0;
    let res = unsafe { sys::appletGetLastApplicationExitReason(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}
/// Gets the last foreground capture image (1280x720 RGBA8).
///
/// # Panics
///
/// Panics if `buffer` is not exactly 0x384000 bytes.
pub fn last_foreground_capture_image_ex(buffer: &mut [u8]) -> crate::Result<bool> {
    let mut flag: bool = false;
    assert_eq!(
        buffer.len(),
        0x384000,
        "capture image buffer must be 0x384000 bytes"
    );
    let res = unsafe {
        sys::appletGetLastForegroundCaptureImageEx(
            buffer.as_mut_ptr().cast(),
            buffer.len(),
            &mut flag,
        )
    };
    crate::result::check(res)?;
    Ok(flag)
}

/// Gets the LaunchStorageInfo.
///
/// Only available with `AppletType_*Application` on 2.0.0+, or with
/// `AppletType_LibraryApplet` on 9.0.0+.
///
/// Calls `appletGetLaunchStorageInfoForDebug`.
pub fn launch_storage_info_for_debug() -> crate::Result<(sys::NcmStorageId, sys::NcmStorageId)> {
    let mut app_storage_id: sys::NcmStorageId = 0;
    let mut update_storage_id: sys::NcmStorageId = 0;
    let res = unsafe {
        sys::appletGetLaunchStorageInfoForDebug(&mut app_storage_id, &mut update_storage_id)
    };
    crate::result::check(res)?;
    Ok((app_storage_id, update_storage_id))
}

/// Gets the `LibAppletInfo` for the current `LibraryApplet`.
///
/// Only available with `AppletType_LibraryApplet`.
///
/// Calls `appletGetLibraryAppletInfo`.
pub fn library_applet_info() -> crate::Result<sys::LibAppletInfo> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut info: sys::LibAppletInfo = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::appletGetLibraryAppletInfo(&mut info) };
    crate::result::check(res)?;
    Ok(info)
}

/// Gets the `NacpStruct` for the MainApplet.
///
/// Only available with `AppletType_LibraryApplet` on 2.0.0+.
///
/// Calls `appletGetMainAppletApplicationControlProperty`.
pub fn main_applet_application_control_property() -> crate::Result<sys::NacpStruct> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut nacp: sys::NacpStruct = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::appletGetMainAppletApplicationControlProperty(&mut nacp) };
    crate::result::check(res)?;
    Ok(nacp)
}

/// Gets an array of userIds for the MainApplet AvailableUsers.
///
/// Only available with `AppletType_LibraryApplet` on 6.0.0+.
///
/// Calls `appletGetMainAppletAvailableUsers`.
pub fn main_applet_available_users(uids: &mut [sys::AccountUid]) -> crate::Result<(bool, usize)> {
    let mut flag: bool = false;
    let mut total: sys::s32 = 0;
    // SAFETY: the count passed to libnx is the length of the slice it is paired with.
    let res = unsafe {
        sys::appletGetMainAppletAvailableUsers(
            uids.as_mut_ptr(),
            crate::slice_len(uids),
            &mut flag,
            &mut total,
        )
    };
    crate::result::check(res)?;
    Ok((flag, total as usize))
}

/// Gets the `AppletIdentityInfo` for the MainApplet.
///
/// Only available with `AppletType_LibraryApplet`.
///
/// Calls `appletGetMainAppletIdentityInfo`.
pub fn main_applet_identity_info() -> crate::Result<sys::AppletIdentityInfo> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut info: sys::AppletIdentityInfo = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::appletGetMainAppletIdentityInfo(&mut info) };
    crate::result::check(res)?;
    Ok(info)
}

/// Gets the `NcmStorageId` for the MainApplet.
///
/// Only available with `AppletType_LibraryApplet` on 2.0.0+.
///
/// Calls `appletGetMainAppletStorageId`.
pub fn main_applet_storage_id() -> crate::Result<sys::NcmStorageId> {
    let mut storage_id: sys::NcmStorageId = 0;
    let res = unsafe { sys::appletGetMainAppletStorageId(&mut storage_id) };
    crate::result::check(res)?;
    Ok(storage_id)
}

/// Gets a notification message, see `AppletMessage`.
///
/// Calls `appletGetMessage`.
pub fn message() -> crate::Result<u32> {
    let mut msg: sys::u32_ = 0;
    let res = unsafe { sys::appletGetMessage(&mut msg) };
    crate::result::check(res)?;
    Ok(msg)
}

/// Gets the event associated with notification messages.
///
/// Calls `appletGetMessageEvent`.
pub fn message_event() -> *mut sys::Event {
    unsafe { sys::appletGetMessageEvent() }
}

/// Gets the `AppletIdentityInfo` for the NextReturnDestinationApplet.
///
/// Only available with `AppletType_LibraryApplet` on 4.0.0+.
///
/// Calls `appletGetNextReturnDestinationAppletIdentityInfo`.
pub fn next_return_destination_applet_identity_info() -> crate::Result<sys::AppletIdentityInfo> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut info: sys::AppletIdentityInfo = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::appletGetNextReturnDestinationAppletIdentityInfo(&mut info) };
    crate::result::check(res)?;
    Ok(info)
}

/// Gets an Event which is signaled when a new storage is available with
/// `appletTryPopFromNotificationStorageChannel` where previously no storage was available,
/// this event is automatically cleared by the system once the last storage is popped.
///
/// Only available with `AppletType_*Application` on 9.0.0+.
///
/// Calls `appletGetNotificationStorageChannelEvent`.
pub fn notification_storage_channel_event() -> crate::Result<crate::sync::Event> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::appletGetNotificationStorageChannelEvent(&mut out_event) };
    crate::result::check(res)?;
    // SAFETY: libnx filled in the event and this is its only owner.
    Ok(unsafe { crate::sync::Event::from_raw(out_event) })
}

/// Gets an Event which is signaled when a new storage is available with
/// `appletPopExtraStorage` where previously no storage was available, this event is
/// automatically cleared by the system once the last storage is popped.
///
/// Only available with `AppletType_LibraryApplet`.
///
/// Calls `appletGetPopExtraStorageEvent`.
pub fn pop_extra_storage_event() -> crate::Result<crate::sync::Event> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::appletGetPopExtraStorageEvent(&mut out_event) };
    crate::result::check(res)?;
    // SAFETY: libnx filled in the event and this is its only owner.
    Ok(unsafe { crate::sync::Event::from_raw(out_event) })
}

/// Gets an Event which is signaled when a new storage is available with
/// `appletPopFromGeneralChannel` where previously no storage was available, this event is
/// automatically cleared by the system once the last storage is popped.
///
/// Only available with `AppletType_SystemApplet`, or on 15.0.0+ with
/// `AppletType_LibraryApplet`.
///
/// Calls `appletGetPopFromGeneralChannelEvent`.
pub fn pop_from_general_channel_event() -> crate::Result<crate::sync::Event> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::appletGetPopFromGeneralChannelEvent(&mut out_event) };
    crate::result::check(res)?;
    // SAFETY: libnx filled in the event and this is its only owner.
    Ok(unsafe { crate::sync::Event::from_raw(out_event) })
}

/// Gets an Event which is signaled when a new storage is available with `appletPopInData`
/// where previously no storage was available, this event is automatically cleared by the
/// system once the last storage is popped.
///
/// Only available with `AppletType_LibraryApplet`.
///
/// Calls `appletGetPopInDataEvent`.
pub fn pop_in_data_event() -> crate::Result<crate::sync::Event> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::appletGetPopInDataEvent(&mut out_event) };
    crate::result::check(res)?;
    // SAFETY: libnx filled in the event and this is its only owner.
    Ok(unsafe { crate::sync::Event::from_raw(out_event) })
}

/// Gets an Event which is signaled when a new storage is available with
/// `appletPopInteractiveInData` where previously no storage was available, this event is
/// automatically cleared by the system once the last storage is popped.
///
/// Only available with `AppletType_LibraryApplet`.
///
/// Calls `appletGetPopInteractiveInDataEvent`.
pub fn pop_interactive_in_data_event() -> crate::Result<crate::sync::Event> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::appletGetPopInteractiveInDataEvent(&mut out_event) };
    crate::result::check(res)?;
    // SAFETY: libnx filled in the event and this is its only owner.
    Ok(unsafe { crate::sync::Event::from_raw(out_event) })
}

/// Gets the ProgramIndex of the program which launched this program.
///
/// Only available with `AppletType_*Application` on 5.0.0+.
///
/// Calls `appletGetPreviousProgramIndex`.
pub fn previous_program_index() -> crate::Result<i32> {
    let mut program_index: sys::s32 = 0;
    let res = unsafe { sys::appletGetPreviousProgramIndex(&mut program_index) };
    crate::result::check(res)?;
    Ok(program_index)
}

/// Gets the total time in nanoseconds that the current process was actively running (not
/// suspended), relative to when `appletInitialize` was last used.
///
/// Only available with 6.0.0+.
///
/// Calls `appletGetProgramTotalActiveTime`.
pub fn program_total_active_time() -> crate::Result<u64> {
    let mut active_time: sys::u64_ = 0;
    let res = unsafe { sys::appletGetProgramTotalActiveTime(&mut active_time) };
    crate::result::check(res)?;
    Ok(active_time)
}

/// Gets a Reader `AppletLockAccessor`.
///
/// Only available with 2.0.0+.
///
/// Calls `appletGetReaderLockAccessorEx`.
///
/// `lock_id` must be 0-3; 0 is the HOME Button lock.
pub fn reader_lock_accessor_ex(lock_id: sys::u32_) -> crate::Result<LockAccessor> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut raw: sys::AppletLockAccessor = unsafe { mem::zeroed() };
    let res = unsafe { sys::appletGetReaderLockAccessorEx(&mut raw, lock_id) };
    crate::result::check(res)?;
    Ok(LockAccessor { raw })
}

/// Gets the Service object for IAppletCommonFunctions. Only initialized with
/// `AppletType_SystemApplet`, `AppletType_LibraryApplet`, or `AppletType_OverlayApplet`, on
/// 7.0.0+.
///
/// Calls `appletGetServiceSession_AppletCommonFunctions`.
pub fn service_session_applet_common_functions() -> *mut sys::Service {
    unsafe { sys::appletGetServiceSession_AppletCommonFunctions() }
}

/// Gets the Service object for IApplicationCreator. Only initialized with
/// `AppletType_SystemApplet`.
///
/// Calls `appletGetServiceSession_ApplicationCreator`.
pub fn service_session_application_creator() -> *mut sys::Service {
    unsafe { sys::appletGetServiceSession_ApplicationCreator() }
}

/// Gets the Service object for IAudioController.
///
/// Calls `appletGetServiceSession_AudioController`.
pub fn service_session_audio_controller() -> *mut sys::Service {
    unsafe { sys::appletGetServiceSession_AudioController() }
}

/// Gets the Service object for ICommonStateGetter.
///
/// Calls `appletGetServiceSession_CommonStateGetter`.
pub fn service_session_common_state_getter() -> *mut sys::Service {
    unsafe { sys::appletGetServiceSession_CommonStateGetter() }
}

/// Gets the Service object for IDebugFunctions.
///
/// Calls `appletGetServiceSession_DebugFunctions`.
pub fn service_session_debug_functions() -> *mut sys::Service {
    unsafe { sys::appletGetServiceSession_DebugFunctions() }
}

/// Gets the Service object for IDisplayController.
///
/// Calls `appletGetServiceSession_DisplayController`.
pub fn service_session_display_controller() -> *mut sys::Service {
    unsafe { sys::appletGetServiceSession_DisplayController() }
}

/// Gets the Service object for I*Functions, specific to each AppletType
/// (IApplicationFunctions for `AppletType_*Application`). Not initialized with
/// `AppletType_LibraryApplet` pre-15.0.0. On 15.0.0+ with `AppletType_LibraryApplet` this
/// returns the object for IHomeMenuFunctions.
///
/// Calls `appletGetServiceSession_Functions`.
pub fn service_session_functions() -> *mut sys::Service {
    unsafe { sys::appletGetServiceSession_Functions() }
}

/// Gets the Service object for IGlobalStateController. Only initialized with
/// `AppletType_SystemApplet`, or on 15.0.0+ with
/// `AppletType_LibraryApplet`/`AppletType_OverlayApplet`.
///
/// Calls `appletGetServiceSession_GlobalStateController`.
pub fn service_session_global_state_controller() -> *mut sys::Service {
    unsafe { sys::appletGetServiceSession_GlobalStateController() }
}

/// Gets the Service object for ILibraryAppletCreator.
///
/// Calls `appletGetServiceSession_LibraryAppletCreator`.
pub fn service_session_library_applet_creator() -> *mut sys::Service {
    unsafe { sys::appletGetServiceSession_LibraryAppletCreator() }
}

/// Gets the Service object for ILibraryAppletSelfAccessor. Only initialized with
/// `AppletType_LibraryApplet`.
///
/// Calls `appletGetServiceSession_LibraryAppletSelfAccessor`.
pub fn service_session_library_applet_self_accessor() -> *mut sys::Service {
    unsafe { sys::appletGetServiceSession_LibraryAppletSelfAccessor() }
}

/// Gets the Service object for IProcessWindingController. Only initialized with
/// `AppletType_LibraryApplet`.
///
/// Calls `appletGetServiceSession_ProcessWindingController`.
pub fn service_session_process_winding_controller() -> *mut sys::Service {
    unsafe { sys::appletGetServiceSession_ProcessWindingController() }
}

/// Gets the Service object for the actual "appletOE"/"appletAE" service session.
///
/// Calls `appletGetServiceSession_Proxy`.
pub fn service_session_proxy() -> *mut sys::Service {
    unsafe { sys::appletGetServiceSession_Proxy() }
}

/// Gets the Service object for ISelfController.
///
/// Calls `appletGetServiceSession_SelfController`.
pub fn service_session_self_controller() -> *mut sys::Service {
    unsafe { sys::appletGetServiceSession_SelfController() }
}

/// Gets the Service object for IWindowController.
///
/// Calls `appletGetServiceSession_WindowController`.
pub fn service_session_window_controller() -> *mut sys::Service {
    unsafe { sys::appletGetServiceSession_WindowController() }
}

/// Same as `appletGetSystemSharedLayerHandle` except this just gets the SharedBufferHandle.
///
/// Only available with 5.0.0+. Not usable with `AppletType_*Application`.
///
/// Calls `appletGetSystemSharedBufferHandle`.
pub fn system_shared_buffer_handle() -> crate::Result<u64> {
    let mut _shared_buffer_handle: sys::u64_ = 0;
    let res = unsafe { sys::appletGetSystemSharedBufferHandle(&mut _shared_buffer_handle) };
    crate::result::check(res)?;
    Ok(_shared_buffer_handle)
}

/// Gets the System SharedBufferHandle and SharedLayerHandle.
///
/// Only available with 4.0.0+. Not usable with `AppletType_*Application`.
///
/// Calls `appletGetSystemSharedLayerHandle`.
pub fn system_shared_layer_handle() -> crate::Result<(u64, u64)> {
    let mut _shared_buffer_handle: sys::u64_ = 0;
    let mut _shared_layer_handle: sys::u64_ = 0;
    let res = unsafe {
        sys::appletGetSystemSharedLayerHandle(&mut _shared_buffer_handle, &mut _shared_layer_handle)
    };
    crate::result::check(res)?;
    Ok((_shared_buffer_handle, _shared_layer_handle))
}

/// Gets a Writer `AppletLockAccessor`.
///
/// Only available with 7.0.0+. On older sysvers, this is only available with
/// `AppletType_SystemApplet` on 2.0.0+.
///
/// Calls `appletGetWriterLockAccessorEx`.
///
/// `lock_id` must be 0-3; 0 is the HOME Button lock.
pub fn writer_lock_accessor_ex(lock_id: sys::u32_) -> crate::Result<LockAccessor> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut raw: sys::AppletLockAccessor = unsafe { mem::zeroed() };
    let res = unsafe { sys::appletGetWriterLockAccessorEx(&mut raw, lock_id) };
    crate::result::check(res)?;
    Ok(LockAccessor { raw })
}

/// Registers an applet status hook.
///
/// # Safety
///
/// `cookie` must stay at a fixed address until it is unhooked with
/// `applet_unhook`. `callback` must be valid while it is hooked, and `param`
/// must stay valid for the callback.
pub unsafe fn hook(
    cookie: &mut sys::AppletHookCookie,
    callback: sys::AppletHookFn,
    param: *mut core::ffi::c_void,
) {
    // SAFETY: the caller guarantees lifetime and validity of the arguments.
    unsafe { sys::appletHook(cookie, callback, param) }
}

/// Initialize applet, called automatically during app startup.
///
/// Calls `appletInitialize`.
pub fn initialize() -> crate::Result<()> {
    let res = unsafe { sys::appletInitialize() };
    crate::result::check(res)
}

/// Initializes the ApplicationCopyrightFrameBuffer, with dimensions 1280x720 + the tmem for
/// it. This is used as an overlay for screenshots.
///
/// Only available with `AppletType_*Application` on 5.0.0+.
///
/// Calls `appletInitializeApplicationCopyrightFrameBuffer`.
pub fn initialize_application_copyright_frame_buffer() -> crate::Result<()> {
    let res = unsafe { sys::appletInitializeApplicationCopyrightFrameBuffer() };
    crate::result::check(res)
}

/// Initializes video recording. This allocates a 0x6000000-byte buffer for the
/// TransferMemory, cleanup is handled automatically during app exit in `appletExit`. Only
/// available with `AppletType_Application` on 3.0.0+, hence errors from this can be ignored.
/// Video recording is only fully available system-side with 4.0.0+. Only usable when running
/// under an application which supports video recording. Using this is only needed when the
/// host application control.nacp has VideoCaptureMode set to Enabled, with Automatic
/// appletInitializeGamePlayRecording is not needed.
///
/// Calls `appletInitializeGamePlayRecording`.
pub fn initialize_game_play_recording() -> crate::Result<()> {
    let res = unsafe { sys::appletInitializeGamePlayRecording() };
    crate::result::check(res)
}

/// Invalidates transition layer.
///
/// Calls `appletInvalidateTransitionLayer`.
pub fn invalidate_transition_layer() -> crate::Result<()> {
    let res = unsafe { sys::appletInvalidateTransitionLayer() };
    crate::result::check(res)
}

/// IsAutoPowerDownRequested. Uses an idle:sys cmd internally.
///
/// Only available with `AppletType_SystemApplet` on 7.0.0+, or on 15.0.0+ with
/// `AppletType_LibraryApplet`/`AppletType_OverlayApplet`.
///
/// Calls `appletIsAutoPowerDownRequested`.
pub fn is_auto_power_down_requested() -> crate::Result<bool> {
    let mut out: bool = false;
    let res = unsafe { sys::appletIsAutoPowerDownRequested(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Gets AutoSleepDisabled.
///
/// Only available with 5.0.0+.
///
/// Calls `appletIsAutoSleepDisabled`.
pub fn is_auto_sleep_disabled() -> crate::Result<bool> {
    let mut out: bool = false;
    let res = unsafe { sys::appletIsAutoSleepDisabled(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Returns whether it is force terminate application disabled for debug.
///
/// Only available with `AppletType_SystemApplet` on 9.0.0+, or on 15.0.0+ with
/// `AppletType_LibraryApplet`.
///
/// Calls `appletIsForceTerminateApplicationDisabledForDebug`.
pub fn is_force_terminate_application_disabled_for_debug() -> crate::Result<bool> {
    let mut out: bool = false;
    let res = unsafe { sys::appletIsForceTerminateApplicationDisabledForDebug(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Gets whether video recording is supported. See also `appletInitializeGamePlayRecording`.
///
/// Calls `appletIsGamePlayRecordingSupported`.
pub fn is_game_play_recording_supported() -> crate::Result<bool> {
    let mut flag: bool = false;
    let res = unsafe { sys::appletIsGamePlayRecordingSupported(&mut flag) };
    crate::result::check(res)?;
    Ok(flag)
}

/// Returns whether it is health warning required.
///
/// Only available with `AppletType_OverlayApplet` on 10.0.0+.
///
/// Calls `appletIsHealthWarningRequired`.
pub fn is_health_warning_required() -> crate::Result<bool> {
    let mut out: bool = false;
    let res = unsafe { sys::appletIsHealthWarningRequired(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Returns whether it is home button short pressed blocked.
///
/// Only available with `AppletType_SystemApplet`, `AppletType_LibraryApplet`, or
/// `AppletType_OverlayApplet`, on 10.0.0+.
///
/// Calls `appletIsHomeButtonShortPressedBlocked`.
pub fn is_home_button_short_pressed_blocked() -> crate::Result<bool> {
    let mut out: bool = false;
    let res = unsafe { sys::appletIsHomeButtonShortPressedBlocked(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Gets whether Illuminance is available.
///
/// Only available with 3.0.0+.
///
/// Calls `appletIsIlluminanceAvailable`.
pub fn is_illuminance_available() -> crate::Result<bool> {
    let mut out: bool = false;
    let res = unsafe { sys::appletIsIlluminanceAvailable(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Returns whether it is sleep enabled.
///
/// Only available with `AppletType_SystemApplet` on 11.0.0+, or on 15.0.0+ with
/// `AppletType_LibraryApplet`.
///
/// Calls `appletIsSleepEnabled`.
pub fn is_sleep_enabled() -> crate::Result<bool> {
    let mut out: bool = false;
    let res = unsafe { sys::appletIsSleepEnabled(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Checks whether SystemBufferSharing is enabled, throwing an error otherwise.
///
/// Only available with 4.0.0+. Not usable with `AppletType_*Application`.
///
/// Calls `appletIsSystemBufferSharingEnabled`.
pub fn is_system_buffer_sharing_enabled() -> crate::Result<()> {
    let res = unsafe { sys::appletIsSystemBufferSharingEnabled() };
    crate::result::check(res)
}

/// Returns whether it is vr mode curtain required.
///
/// Only available with `AppletType_SystemApplet`, `AppletType_LibraryApplet`, or
/// `AppletType_OverlayApplet`, on 11.0.0+.
///
/// Calls `appletIsVrModeCurtainRequired`.
pub fn is_vr_mode_curtain_required() -> crate::Result<bool> {
    let mut out: bool = false;
    let res = unsafe { sys::appletIsVrModeCurtainRequired(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}
/// Jumps to a sub application program for development.
///
/// # Panics
///
/// Panics if `buffer` is longer than 0x1000 bytes.
pub fn jump_to_sub_application_program_for_development(
    application_id: sys::u64_,
    buffer: &[u8],
) -> crate::Result<()> {
    assert!(
        buffer.len() <= 0x1000,
        "storage buffer is longer than 0x1000 bytes"
    );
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

/// Launches DevMenu and the dev Overlay-applet. This will enter an infinite-sleep-loop on
/// success.
///
/// Only available with `AppletType_SystemApplet` on 8.0.0+, or on 15.0.0+ with
/// `AppletType_LibraryApplet`.
///
/// This verifies that DebugMode is enabled, then uses a ns cmd. That cmd then loads the
/// system-settings for these two ProgramIds (which normally only exist on devunits), and
/// verifies that these programs are installed + launches them.
///
/// Calls `appletLaunchDevMenu`.
pub fn launch_dev_menu() -> crate::Result<()> {
    let res = unsafe { sys::appletLaunchDevMenu() };
    crate::result::check(res)
}

/// LoadAndApplyIdlePolicySettings. Uses an idle:sys cmd internally.
///
/// Only available with `AppletType_SystemApplet`, or on 15.0.0+ with
/// `AppletType_LibraryApplet`/`AppletType_OverlayApplet`.
///
/// Calls `appletLoadAndApplyIdlePolicySettings`.
pub fn load_and_apply_idle_policy_settings() -> crate::Result<()> {
    let res = unsafe { sys::appletLoadAndApplyIdlePolicySettings() };
    crate::result::check(res)
}

/// Locks the foreground.
///
/// Only available with `AppletType_SystemApplet`, or on 15.0.0+ with
/// `AppletType_LibraryApplet`.
///
/// Calls `appletLockForeground`.
pub fn lock_foreground() -> crate::Result<()> {
    let res = unsafe { sys::appletLockForeground() };
    crate::result::check(res)
}

/// NotifyCecSettingsChanged. Uses an omm cmd internally.
///
/// Only available with `AppletType_SystemApplet` on 2.0.0+, or on 15.0.0+ with
/// `AppletType_LibraryApplet`/`AppletType_OverlayApplet`.
///
/// Calls `appletNotifyCecSettingsChanged`.
pub fn notify_cec_settings_changed() -> crate::Result<()> {
    let res = unsafe { sys::appletNotifyCecSettingsChanged() };
    crate::result::check(res)
}

/// Open an `AppletApplication` for the currently running Application.
///
/// Only available on 1.0.0-9.2.0.
///
/// Calls `appletOpenMainApplication`.
pub fn open_main_application() -> crate::Result<Application> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut raw: sys::AppletApplication = unsafe { mem::zeroed() };
    let res = unsafe { sys::appletOpenMainApplication(&mut raw) };
    crate::result::check(res)?;
    Ok(Application { raw })
}

/// Opens an `AppletGpuErrorHandler`.
///
/// The cached value loaded from `setsysGetDebugModeFlag` must be 1, otherwise an error is
/// returned.
///
/// Only available with 11.0.0+.
///
/// Calls `appletOpenMyGpuErrorHandler`.
pub fn open_my_gpu_error_handler() -> crate::Result<GpuErrorHandler> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut raw: sys::AppletGpuErrorHandler = unsafe { mem::zeroed() };
    let res = unsafe { sys::appletOpenMyGpuErrorHandler(&mut raw) };
    crate::result::check(res)?;
    Ok(GpuErrorHandler { raw })
}

/// Overrides auto sleep time and dimming time.
///
/// Calls `appletOverrideAutoSleepTimeAndDimmingTime`.
pub fn override_auto_sleep_time_and_dimming_time(
    inval0: sys::s32,
    inval1: sys::s32,
    inval2: sys::s32,
    inval3: sys::s32,
) -> crate::Result<()> {
    let res =
        unsafe { sys::appletOverrideAutoSleepTimeAndDimmingTime(inval0, inval1, inval2, inval3) };
    crate::result::check(res)
}

/// Perform SystemButtonPressing with the specified `AppletSystemButtonType`.
///
/// Calls `appletPerformSystemButtonPressing`.
pub fn perform_system_button_pressing(type_: sys::AppletSystemButtonType) -> crate::Result<()> {
    let res = unsafe { sys::appletPerformSystemButtonPressing(type_) };
    crate::result::check(res)
}

/// Pops a storage from the ContextStack. Normally this should only be used when
/// AppletInfo::caller_flag is true.
///
/// Only available with `AppletType_LibraryApplet`.
///
/// Calls `appletPopContext`.
pub fn pop_context() -> crate::Result<Storage> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut raw: sys::AppletStorage = unsafe { mem::zeroed() };
    let res = unsafe { sys::appletPopContext(&mut raw) };
    crate::result::check(res)?;
    Ok(Storage {
        raw,
        has_tmem: false,
    })
}

/// Pops a storage from current-`LibraryApplet` Extra input.
///
/// Only available with `AppletType_LibraryApplet`.
///
/// Calls `appletPopExtraStorage`.
pub fn pop_extra_storage() -> crate::Result<Storage> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut raw: sys::AppletStorage = unsafe { mem::zeroed() };
    let res = unsafe { sys::appletPopExtraStorage(&mut raw) };
    crate::result::check(res)?;
    Ok(Storage {
        raw,
        has_tmem: false,
    })
}

/// Pops floating application for development.
///
/// Only available with `AppletType_SystemApplet`. Should not be used if no
/// FloatingApplication is available.
///
/// Calls `appletPopFloatingApplicationForDevelopment`.
pub fn pop_floating_application_for_development() -> crate::Result<Application> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut raw: sys::AppletApplication = unsafe { mem::zeroed() };
    let res = unsafe { sys::appletPopFloatingApplicationForDevelopment(&mut raw) };
    crate::result::check(res)?;
    Ok(Application { raw })
}

/// Pops a storage from the general channel.
///
/// Only available with `AppletType_SystemApplet`, or on 15.0.0+ with
/// `AppletType_LibraryApplet`.
///
/// Calls `appletPopFromGeneralChannel`.
pub fn pop_from_general_channel() -> crate::Result<Storage> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut raw: sys::AppletStorage = unsafe { mem::zeroed() };
    let res = unsafe { sys::appletPopFromGeneralChannel(&mut raw) };
    crate::result::check(res)?;
    Ok(Storage {
        raw,
        has_tmem: false,
    })
}

/// Pops a storage from current-`LibraryApplet` input.
///
/// Only available with `AppletType_LibraryApplet`.
///
/// Calls `appletPopInData`.
pub fn pop_in_data() -> crate::Result<Storage> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut raw: sys::AppletStorage = unsafe { mem::zeroed() };
    let res = unsafe { sys::appletPopInData(&mut raw) };
    crate::result::check(res)?;
    Ok(Storage {
        raw,
        has_tmem: false,
    })
}

/// Pops a storage from current-`LibraryApplet` Interactive input.
///
/// Only available with `AppletType_LibraryApplet`.
///
/// Calls `appletPopInteractiveInData`.
pub fn pop_interactive_in_data() -> crate::Result<Storage> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut raw: sys::AppletStorage = unsafe { mem::zeroed() };
    let res = unsafe { sys::appletPopInteractiveInData(&mut raw) };
    crate::result::check(res)?;
    Ok(Storage {
        raw,
        has_tmem: false,
    })
}

/// Pops a LaunchParameter AppletStorage, the storage will be removed from sysmodule state
/// during this.
///
/// Only available with `AppletType_*Application`.
///
/// Calls `appletPopLaunchParameter`.
pub fn pop_launch_parameter(kind: sys::AppletLaunchParameterKind) -> crate::Result<Storage> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut raw: sys::AppletStorage = unsafe { mem::zeroed() };
    let res = unsafe { sys::appletPopLaunchParameter(&mut raw, kind) };
    crate::result::check(res)?;
    Ok(Storage {
        raw,
        has_tmem: false,
    })
}

/// Pops a `AppletApplication` for a requested Application launch.
///
/// Only available with `AppletType_SystemApplet`.
///
/// Calls `appletPopLaunchRequestedApplication`.
pub fn pop_launch_requested_application() -> crate::Result<Application> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut raw: sys::AppletApplication = unsafe { mem::zeroed() };
    let res = unsafe { sys::appletPopLaunchRequestedApplication(&mut raw) };
    crate::result::check(res)?;
    Ok(Application { raw })
}

/// Pops request launch application for debug.
///
/// Only available with `AppletType_SystemApplet` on 6.0.0+, or on 15.0.0+ with
/// `AppletType_LibraryApplet`.
///
/// Calls `appletPopRequestLaunchApplicationForDebug`.
pub fn pop_request_launch_application_for_debug(
    uids: &mut [sys::AccountUid],
) -> crate::Result<(u64, usize)> {
    let mut application_id: sys::u64_ = 0;
    let mut total: sys::s32 = 0;
    // SAFETY: the count passed to libnx is the length of the slice it is paired with.
    let res = unsafe {
        sys::appletPopRequestLaunchApplicationForDebug(
            uids.as_mut_ptr(),
            crate::slice_len(uids),
            &mut application_id,
            &mut total,
        )
    };
    crate::result::check(res)?;
    Ok((application_id, total as usize))
}

/// Launches the jit-sysmodule when it was not previously launched by this cmd. Returns 0 when
/// it was previously launched.
///
/// Only available with `AppletType_*Application` on 5.0.0+.
///
/// Calls `appletPrepareForJit`.
pub fn prepare_for_jit() -> crate::Result<()> {
    let res = unsafe { sys::appletPrepareForJit() };
    crate::result::check(res)
}

/// Processes the current applet status using the specified msg.
///
/// Calls `appletProcessMessage`.
pub fn process_message(msg: sys::u32_) -> bool {
    unsafe { sys::appletProcessMessage(msg) }
}

/// Pushes a storage to the ContextStack. Normally this should only be used when
/// AppletInfo::caller_flag is true.
///
/// Only available with `AppletType_LibraryApplet`.
///
/// Calls `appletPushContext`.
pub fn push_context(mut s: Storage) -> crate::Result<()> {
    let res = unsafe { sys::appletPushContext(&mut s.raw) };
    crate::result::check(res)
}

/// Pushes a storage for current-`LibraryApplet` Interactive output.
///
/// Only available with `AppletType_LibraryApplet`.
///
/// Calls `appletPushInteractiveOutData`.
pub fn push_interactive_out_data(mut s: Storage) -> crate::Result<()> {
    let res = unsafe { sys::appletPushInteractiveOutData(&mut s.raw) };
    crate::result::check(res)
}

/// Pushes a storage for current-`LibraryApplet` output.
///
/// Only available with `AppletType_LibraryApplet`.
///
/// Calls `appletPushOutData`.
pub fn push_out_data(mut s: Storage) -> crate::Result<()> {
    let res = unsafe { sys::appletPushOutData(&mut s.raw) };
    crate::result::check(res)
}

/// This is similar to `appletPushToAppletBoundChannelForDebug` (no DebugMode check), except
/// the used channel is loaded from elsewhere and must be in the range 31-32.
///
/// Only available with `AppletType_SystemApplet`, `AppletType_LibraryApplet`, or
/// `AppletType_OverlayApplet`, on 9.0.0+.
///
/// Calls `appletPushToAppletBoundChannel`.
pub fn push_to_applet_bound_channel(mut s: Storage) -> crate::Result<()> {
    let res = unsafe { sys::appletPushToAppletBoundChannel(&mut s.raw) };
    crate::result::check(res)
}

/// The channel must match the value already stored in state when the state value is non-zero,
/// otherwise an error is returned. When the state value is 0, the channel is written into
/// state. Then the input storage is pushed to the StorageChannel.
///
/// Only available on 9.0.0+. DebugMode must be enabled.
///
/// Calls `appletPushToAppletBoundChannelForDebug`.
pub fn push_to_applet_bound_channel_for_debug(
    mut s: Storage,
    channel: sys::s32,
) -> crate::Result<()> {
    let res = unsafe { sys::appletPushToAppletBoundChannelForDebug(&mut s.raw, channel) };
    crate::result::check(res)
}

/// Pushes a storage to the general channel. Used for sending requests to SystemApplet.
///
/// Calls `appletPushToGeneralChannel`.
pub fn push_to_general_channel(mut s: Storage) -> crate::Result<()> {
    let res = unsafe { sys::appletPushToGeneralChannel(&mut s.raw) };
    crate::result::check(res)
}

/// Gets ApplicationPlayStatistics.
///
/// Only available with `AppletType_*Application` on 5.0.0+.
///
/// The input ApplicationIds must be allowed via control.nacp with the current host
/// application. The minimum allowed ApplicationId is the ApplicationId for the current
/// application.
///
/// Calls `appletQueryApplicationPlayStatistics`.
pub fn query_application_play_statistics(
    stats: &mut [sys::PdmApplicationPlayStatistics],
    application_ids: &[sys::u64_],
) -> crate::Result<usize> {
    assert!(
        stats.len() >= application_ids.len(),
        "stats must have room for one entry per id"
    );
    let mut total: sys::s32 = 0;
    // SAFETY: the count passed to libnx is the length of the slice it is paired with.
    let res = unsafe {
        sys::appletQueryApplicationPlayStatistics(
            stats.as_mut_ptr(),
            application_ids.as_ptr(),
            crate::slice_len(application_ids),
            &mut total,
        )
    };
    crate::result::check(res)?;
    Ok(total as usize)
}

/// Same as `appletQueryApplicationPlayStatistics` except this gets playstats specific to the
/// input userId.
///
/// Only available with `AppletType_*Application` on 6.0.0+.
///
/// Calls `appletQueryApplicationPlayStatisticsByUid`.
pub fn query_application_play_statistics_by_uid(
    uid: sys::AccountUid,
    stats: &mut [sys::PdmApplicationPlayStatistics],
    application_ids: &[sys::u64_],
) -> crate::Result<usize> {
    assert!(
        stats.len() >= application_ids.len(),
        "stats must have room for one entry per id"
    );
    let mut total: sys::s32 = 0;
    // SAFETY: the count passed to libnx is the length of the slice it is paired with.
    let res = unsafe {
        sys::appletQueryApplicationPlayStatisticsByUid(
            uid,
            stats.as_mut_ptr(),
            application_ids.as_ptr(),
            crate::slice_len(application_ids),
            &mut total,
        )
    };
    crate::result::check(res)?;
    Ok(total as usize)
}
/// Reads the general storage for debug into `buffer`.
pub fn read_general_storage_for_debug(
    buffer: &mut [u8],
    id: sys::u64_,
    offset: sys::u64_,
) -> crate::Result<u64> {
    let mut out_size: sys::u64_ = 0;
    let res = unsafe {
        sys::appletReadGeneralStorageForDebug(
            buffer.as_mut_ptr().cast(),
            buffer.len(),
            id,
            offset,
            &mut out_size,
        )
    };
    crate::result::check(res)?;
    Ok(out_size)
}
/// Reads the theme storage into `buffer`.
pub fn read_theme_storage(
    buffer: &mut [u8],
    offset: sys::u64_,
    transfer_size: &mut sys::u64_,
) -> crate::Result<()> {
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

/// Release the CallerApplet CaptureSharedBuffer.
///
/// Only available with 4.0.0+.
///
/// Calls `appletReleaseCallerAppletCaptureSharedBuffer`.
pub fn release_caller_applet_capture_shared_buffer() -> crate::Result<()> {
    let res = unsafe { sys::appletReleaseCallerAppletCaptureSharedBuffer() };
    crate::result::check(res)
}

/// Release the LastApplication CaptureSharedBuffer.
///
/// Only available with 4.0.0+.
///
/// Calls `appletReleaseLastApplicationCaptureSharedBuffer`.
pub fn release_last_application_capture_shared_buffer() -> crate::Result<()> {
    let res = unsafe { sys::appletReleaseLastApplicationCaptureSharedBuffer() };
    crate::result::check(res)
}

/// Release the LastForeground CaptureSharedBuffer.
///
/// Only available with 4.0.0+.
///
/// Calls `appletReleaseLastForegroundCaptureSharedBuffer`.
pub fn release_last_foreground_capture_shared_buffer() -> crate::Result<()> {
    let res = unsafe { sys::appletReleaseLastForegroundCaptureSharedBuffer() };
    crate::result::check(res)
}

/// Reports that the user is active, for idle detection (screen dimming / auto-sleep). This is
/// equivalent to when the user uses HID input.
///
/// Only available with 2.0.0+.
///
/// Calls `appletReportUserIsActive`.
pub fn report_user_is_active() -> crate::Result<()> {
    let res = unsafe { sys::appletReportUserIsActive() };
    crate::result::check(res)
}

/// Requests to save the video recording, as if the Capture-button was held.
///
/// Only available with `AppletType_*Application` on 4.0.0+.
///
/// Calls `appletRequestFlushGamePlayingMovieForDebug`.
pub fn request_flush_game_playing_movie_for_debug() -> crate::Result<()> {
    let res = unsafe { sys::appletRequestFlushGamePlayingMovieForDebug() };
    crate::result::check(res)
}

/// Requests to launch the specified application.
///
/// Only available with `AppletType_*Application`, or `AppletType_LibraryApplet` on 5.0.0+.
///
/// Calls `appletRequestLaunchApplication`.
///
/// `parameter` is an optional launch parameter for the application.
pub fn request_launch_application(
    application_id: sys::u64_,
    parameter: Option<Storage>,
) -> crate::Result<()> {
    let mut parameter = parameter;
    let raw = parameter
        .as_mut()
        .map_or(core::ptr::null_mut(), |parameter| {
            core::ptr::from_mut(&mut parameter.raw)
        });
    let res = unsafe { sys::appletRequestLaunchApplication(application_id, raw) };
    crate::result::check(res)
}

/// Requests to launch the specified application, for kiosk systems.
///
/// Only available with `AppletType_*Application` on 3.0.0+.
///
/// Calls `appletRequestLaunchApplicationForQuest`.
///
/// `parameter` is an optional launch parameter for the application.
pub fn request_launch_application_for_quest(
    application_id: sys::u64_,
    parameter: Option<Storage>,
    attr: &sys::AppletApplicationAttributeForQuest,
) -> crate::Result<()> {
    let mut parameter = parameter;
    let raw = parameter
        .as_mut()
        .map_or(core::ptr::null_mut(), |parameter| {
            core::ptr::from_mut(&mut parameter.raw)
        });
    let res = unsafe { sys::appletRequestLaunchApplicationForQuest(application_id, raw, attr) };
    crate::result::check(res)
}

/// Requests to launch an application with users and an argument buffer.
///
/// # Panics
///
/// Panics if `uids` has more than `ACC_USER_LIST_SIZE` entries or if
/// `buffer` is longer than 0x1000 bytes.
pub fn request_launch_application_with_user_and_argument_for_debug(
    application_id: sys::u64_,
    uids: &[sys::AccountUid],
    flag: bool,
    buffer: &[u8],
) -> crate::Result<()> {
    assert!(
        uids.len() <= sys::ACC_USER_LIST_SIZE as usize,
        "too many users"
    );
    assert!(
        buffer.len() <= 0x1000,
        "storage buffer is longer than 0x1000 bytes"
    );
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

/// ReserveResourceForMovieOperation. Must be used at some point prior to
/// `appletCreateGameMovieTrimmer`.
///
/// Only available with `AppletType_LibraryApplet` on 5.0.0+.
///
/// Calls `appletReserveResourceForMovieOperation`.
pub fn reserve_resource_for_movie_operation() -> crate::Result<()> {
    let res = unsafe { sys::appletReserveResourceForMovieOperation() };
    crate::result::check(res)
}
/// Restarts the current application with an optional storage buffer.
///
/// # Panics
///
/// Panics if `buffer` is longer than 0x1000 bytes.
pub fn restart_program(buffer: &[u8]) -> crate::Result<()> {
    assert!(
        buffer.len() <= 0x1000,
        "storage buffer is longer than 0x1000 bytes"
    );
    let ptr = if buffer.is_empty() {
        core::ptr::null()
    } else {
        buffer.as_ptr().cast()
    };
    let res = unsafe { sys::appletRestartProgram(ptr, buffer.len()) };
    crate::result::check(res)
}

/// SaveCurrentScreenshot.
///
/// Only available with 11.0.0+.
///
/// Calls `appletSaveCurrentScreenshot`.
pub fn save_current_screenshot(option: sys::AlbumReportOption) -> crate::Result<()> {
    let res = unsafe { sys::appletSaveCurrentScreenshot(option) };
    crate::result::check(res)
}

/// Sets the Album screenshot ImageOrientation.
///
/// Only available with 3.0.0+.
///
/// Calls `appletSetAlbumImageOrientation`.
pub fn set_album_image_orientation(orientation: sys::AlbumImageOrientation) -> crate::Result<()> {
    let res = unsafe { sys::appletSetAlbumImageOrientation(orientation) };
    crate::result::check(res)
}

/// Sets whether ::`AppletMessage_AlbumScreenShotTaken` is enabled.
///
/// Only available with 7.0.0+.
///
/// Calls `appletSetAlbumImageTakenNotificationEnabled`.
pub fn set_album_image_taken_notification_enabled(flag: bool) -> crate::Result<()> {
    let res = unsafe { sys::appletSetAlbumImageTakenNotificationEnabled(flag) };
    crate::result::check(res)
}

/// Sets the `AppletGpuTimeSlice`.
///
/// Only available with 7.0.0+.
///
/// Calls `appletSetAppletGpuTimeSlice`.
pub fn set_applet_gpu_time_slice(time_slice: sys::s64) -> crate::Result<()> {
    let res = unsafe { sys::appletSetAppletGpuTimeSlice(time_slice) };
    crate::result::check(res)
}

/// Sets the current applet WindowVisibility.
///
/// Only available with 7.0.0+.
///
/// Calls `appletSetAppletWindowVisibility`.
pub fn set_applet_window_visibility(flag: bool) -> crate::Result<()> {
    let res = unsafe { sys::appletSetAppletWindowVisibility(flag) };
    crate::result::check(res)
}
/// Sets the application album user data.
///
/// # Panics
///
/// Panics if `buffer` is longer than 0x400 bytes.
pub fn set_application_album_user_data(buffer: &[u8]) -> crate::Result<()> {
    assert!(
        buffer.len() <= 0x400,
        "user data is longer than 0x400 bytes"
    );
    let res =
        unsafe { sys::appletSetApplicationAlbumUserData(buffer.as_ptr().cast(), buffer.len()) };
    crate::result::check(res)
}
/// Sets the RGBA8 application copyright image.
///
/// # Panics
///
/// Panics if a coordinate is negative, a dimension is not positive, or if
/// `buffer` has fewer than `width * height * 4` bytes.
#[allow(clippy::too_many_arguments)]
pub fn set_application_copyright_image(
    buffer: &[u8],
    x: sys::s32,
    y: sys::s32,
    width: sys::s32,
    height: sys::s32,
    mode: sys::AppletWindowOriginMode,
) -> crate::Result<()> {
    assert!(x >= 0 && y >= 0, "coordinates must not be negative");
    assert!(
        width >= 1 && height >= 1,
        "image dimensions must be positive"
    );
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

/// Sets the visibility for the image set by `appletSetApplicationCopyrightImage`, in
/// screenshots.
///
/// Only available with `AppletType_*Application` on 5.0.0+.
///
/// Calls `appletSetApplicationCopyrightVisibility`.
pub fn set_application_copyright_visibility(visible: bool) -> crate::Result<()> {
    let res = unsafe { sys::appletSetApplicationCopyrightVisibility(visible) };
    crate::result::check(res)
}

/// `SetApplicationMemoryReservation`.
///
/// Only available with `AppletType_LibraryApplet` on 10.0.0+.
///
/// An Application must be currently running.
///
/// Calls `appletSetApplicationMemoryReservation`.
pub fn set_application_memory_reservation(size: sys::u64_) -> crate::Result<()> {
    let res = unsafe { sys::appletSetApplicationMemoryReservation(size) };
    crate::result::check(res)
}

/// Sets AutoSleepDisabled.
///
/// Only available with 5.0.0+.
///
/// Calls `appletSetAutoSleepDisabled`.
pub fn set_auto_sleep_disabled(flag: bool) -> crate::Result<()> {
    let res = unsafe { sys::appletSetAutoSleepDisabled(flag) };
    crate::result::check(res)
}

/// Sets AutoSleepTimeAndDimmingTimeEnabled.
///
/// Only available with `AppletType_OverlayApplet` on 2.0.0+.
///
/// Calls `appletSetAutoSleepTimeAndDimmingTimeEnabled`.
pub fn set_auto_sleep_time_and_dimming_time_enabled(flag: bool) -> crate::Result<()> {
    let res = unsafe { sys::appletSetAutoSleepTimeAndDimmingTimeEnabled(flag) };
    crate::result::check(res)
}

/// `SetCpuBoostRequestPriority`.
///
/// Only available with `AppletType_SystemApplet`, `AppletType_LibraryApplet`, or
/// `AppletType_OverlayApplet`, on 11.0.0+.
///
/// Calls `appletSetCpuBoostRequestPriority`.
pub fn set_cpu_boost_request_priority(priority: sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::appletSetCpuBoostRequestPriority(priority) };
    crate::result::check(res)
}

/// Sets the DefaultHomeButtonLongPressTime.
///
/// Only available with `AppletType_SystemApplet` on 3.0.0+, or on 15.0.0+ with
/// `AppletType_LibraryApplet`/`AppletType_OverlayApplet`.
///
/// Calls `appletSetDefaultHomeButtonLongPressTime`.
pub fn set_default_home_button_long_press_time(time: sys::s64) -> crate::Result<()> {
    let res = unsafe { sys::appletSetDefaultHomeButtonLongPressTime(time) };
    crate::result::check(res)
}

/// Sets the DesirableKeyboardLayout.
///
/// Only available with 4.0.0+.
///
/// Calls `appletSetDesirableKeyboardLayout`.
pub fn set_desirable_keyboard_layout(layout: sys::SetKeyboardLayout) -> crate::Result<()> {
    let res = unsafe { sys::appletSetDesirableKeyboardLayout(layout) };
    crate::result::check(res)
}

/// Sets the DisplayMagnification. This is essentially layer image crop, for everything
/// non-Overlay.
///
/// Only available with `AppletType_SystemApplet`, `AppletType_LibraryApplet`, or
/// `AppletType_OverlayApplet`, on 8.0.0+.
///
/// Calls `appletSetDisplayMagnification`.
pub fn set_display_magnification(x: f32, y: f32, width: f32, height: f32) -> crate::Result<()> {
    let res = unsafe { sys::appletSetDisplayMagnification(x, y, width, height) };
    crate::result::check(res)
}

/// Sets the ExpectedMasterVolume for MainApplet and `LibraryApplet`.
///
/// Calls `appletSetExpectedMasterVolume`.
pub fn set_expected_master_volume(
    main_applet_volume: f32,
    library_applet_volume: f32,
) -> crate::Result<()> {
    let res =
        unsafe { sys::appletSetExpectedMasterVolume(main_applet_volume, library_applet_volume) };
    crate::result::check(res)
}

/// Sets the current `AppletFocusHandlingMode`.
///
/// Should only be called with `AppletType_Application`.
///
/// Calls `appletSetFocusHandlingMode`.
pub fn set_focus_handling_mode(mode: sys::AppletFocusHandlingMode) -> crate::Result<()> {
    let res = unsafe { sys::appletSetFocusHandlingMode(mode) };
    crate::result::check(res)
}

/// Disable/enable video recording. Only available after `appletInitializeGamePlayRecording`
/// was used. See also `appletInitializeGamePlayRecording`.
///
/// Calls `appletSetGamePlayRecordingState`.
pub fn set_game_play_recording_state(state: bool) -> crate::Result<()> {
    let res = unsafe { sys::appletSetGamePlayRecordingState(state) };
    crate::result::check(res)
}

/// Sets the GpuTimeSliceBoost.
///
/// Only available with `AppletType_OverlayApplet`.
///
/// Calls `appletSetGpuTimeSliceBoost`.
pub fn set_gpu_time_slice_boost(boost: sys::u64_) -> crate::Result<()> {
    let res = unsafe { sys::appletSetGpuTimeSliceBoost(boost) };
    crate::result::check(res)
}

/// Sets whether ::`AppletMessage_RequestToDisplay` is enabled.
///
/// Calls `appletSetHandlesRequestToDisplay`.
pub fn set_handles_request_to_display(flag: bool) -> crate::Result<()> {
    let res = unsafe { sys::appletSetHandlesRequestToDisplay(flag) };
    crate::result::check(res)
}

/// Sets HandlingHomeButtonShortPressedEnabled.
///
/// Only available with `AppletType_OverlayApplet` on 8.0.0+. Or with
/// non-`AppletType_OverlayApplet` on 9.1.0+.
///
/// Calls `appletSetHandlingHomeButtonShortPressedEnabled`.
pub fn set_handling_home_button_short_pressed_enabled(flag: bool) -> crate::Result<()> {
    let res = unsafe { sys::appletSetHandlingHomeButtonShortPressedEnabled(flag) };
    crate::result::check(res)
}

/// `SetHdcpAuthenticationActivated`.
///
/// Only available with `AppletType_*Application` on 9.0.0+.
///
/// Calls `appletSetHdcpAuthenticationActivated`.
pub fn set_hdcp_authentication_activated(flag: bool) -> crate::Result<()> {
    let res = unsafe { sys::appletSetHdcpAuthenticationActivated(flag) };
    crate::result::check(res)
}

/// `SetHealthWarningShowingState`.
///
/// Only available with `AppletType_OverlayApplet` on 9.0.0+.
///
/// Calls `appletSetHealthWarningShowingState`.
pub fn set_health_warning_showing_state(flag: bool) -> crate::Result<()> {
    let res = unsafe { sys::appletSetHealthWarningShowingState(flag) };
    crate::result::check(res)
}

/// Sets whether HomeButtonDoubleClick is enabled.
///
/// Only available with `AppletType_SystemApplet`, `AppletType_LibraryApplet`, or
/// `AppletType_OverlayApplet`, on 8.0.0+.
///
/// Calls `appletSetHomeButtonDoubleClickEnabled`.
pub fn set_home_button_double_click_enabled(flag: bool) -> crate::Result<()> {
    let res = unsafe { sys::appletSetHomeButtonDoubleClickEnabled(flag) };
    crate::result::check(res)
}

/// Sets the IdleTimeDetectionExtension.
///
/// Calls `appletSetIdleTimeDetectionExtension`.
pub fn set_idle_time_detection_extension(
    ext: sys::AppletIdleTimeDetectionExtension,
) -> crate::Result<()> {
    let res = unsafe { sys::appletSetIdleTimeDetectionExtension(ext) };
    crate::result::check(res)
}

/// Sets the `AppletInputDetectionPolicy`.
///
/// Only available with 9.0.0+.
///
/// Calls `appletSetInputDetectionPolicy`.
pub fn set_input_detection_policy(policy: sys::AppletInputDetectionPolicy) -> crate::Result<()> {
    let res = unsafe { sys::appletSetInputDetectionPolicy(policy) };
    crate::result::check(res)
}

/// Sets the InputDetectionSourceSet.
///
/// Calls `appletSetInputDetectionSourceSet`.
pub fn set_input_detection_source_set(sources: sys::u32_) -> crate::Result<()> {
    let res = unsafe { sys::appletSetInputDetectionSourceSet(sources) };
    crate::result::check(res)
}

/// `SetLastApplicationExitReason`.
///
/// Only available with `AppletType_SystemApplet` on 11.0.0+, or on 15.0.0+ with
/// `AppletType_LibraryApplet`.
///
/// Calls `appletSetLastApplicationExitReason`.
pub fn set_last_application_exit_reason(reason: sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::appletSetLastApplicationExitReason(reason) };
    crate::result::check(res)
}

/// `SetManagedDisplayLayerSeparationMode`.
///
/// Only available with 10.0.0+.
///
/// Calls `appletSetManagedDisplayLayerSeparationMode`.
pub fn set_managed_display_layer_separation_mode(mode: sys::u32_) -> crate::Result<()> {
    let res = unsafe { sys::appletSetManagedDisplayLayerSeparationMode(mode) };
    crate::result::check(res)
}

/// Sets the `AppletIdentityInfo` for screenshots.
///
/// Calls `appletSetScreenShotAppletIdentityInfo`.
pub fn set_screen_shot_applet_identity_info(
    info: &mut sys::AppletIdentityInfo,
) -> crate::Result<()> {
    let res = unsafe { sys::appletSetScreenShotAppletIdentityInfo(info) };
    crate::result::check(res)
}

/// Sets ScreenShotPermissionGlobally.
///
/// Only available with `AppletType_OverlayApplet` on 3.0.0+.
///
/// Calls `appletSetScreenShotPermissionGlobally`.
pub fn set_screen_shot_permission_globally(flag: bool) -> crate::Result<()> {
    let res = unsafe { sys::appletSetScreenShotPermissionGlobally(flag) };
    crate::result::check(res)
}

/// `SetTerminateResult`.
///
/// Only available with `AppletType_*Application`. Or with `AppletType_SystemApplet`,
/// `AppletType_LibraryApplet`, or `AppletType_OverlayApplet`, on 9.0.0+.
///
/// Calls `appletSetTerminateResult`.
pub fn set_terminate_result(res: sys::Result) -> crate::Result<()> {
    let res = unsafe { sys::appletSetTerminateResult(res) };
    crate::result::check(res)
}

/// Sets the TransparentVolumeRate.
///
/// Calls `appletSetTransparentVolumeRate`.
pub fn set_transparent_volume_rate(rate: f32) -> crate::Result<()> {
    let res = unsafe { sys::appletSetTransparentVolumeRate(rate) };
    crate::result::check(res)
}

/// Sets the WirelessPriorityMode.
///
/// Only available with 4.0.0+.
///
/// Calls `appletSetWirelessPriorityMode`.
pub fn set_wireless_priority_mode(mode: sys::AppletWirelessPriorityMode) -> crate::Result<()> {
    let res = unsafe { sys::appletSetWirelessPriorityMode(mode) };
    crate::result::check(res)
}

/// Returns whether it should set gpu time slice manually.
///
/// Only available with `AppletType_LibraryApplet` on 10.0.0+.
///
/// Calls `appletShouldSetGpuTimeSliceManually`.
pub fn should_set_gpu_time_slice_manually(out: &mut bool) -> crate::Result<()> {
    let res = unsafe { sys::appletShouldSetGpuTimeSliceManually(out) };
    crate::result::check(res)
}

/// ShouldSleepOnBoot. Uses an omm cmd internally.
///
/// Only available with `AppletType_SystemApplet` on 3.0.0+, or on 15.0.0+ with
/// `AppletType_LibraryApplet`/`AppletType_OverlayApplet`.
///
/// Calls `appletShouldSleepOnBoot`.
pub fn should_sleep_on_boot() -> crate::Result<bool> {
    let mut out: bool = false;
    let res = unsafe { sys::appletShouldSleepOnBoot(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Start the system-reboot sequence.
///
/// Only available with `AppletType_SystemApplet`, or on 15.0.0+ with
/// `AppletType_LibraryApplet`/`AppletType_OverlayApplet`.
///
/// Calls `appletStartRebootSequence`.
pub fn start_reboot_sequence() -> crate::Result<()> {
    let res = unsafe { sys::appletStartRebootSequence() };
    crate::result::check(res)
}

/// Start the system-reboot sequence. This will enter an infinite-sleep-loop on success.
///
/// Only available with `AppletType_OverlayApplet` on 6.0.0+.
///
/// Calls `appletStartRebootSequenceForOverlay`.
pub fn start_reboot_sequence_for_overlay() -> crate::Result<()> {
    let res = unsafe { sys::appletStartRebootSequenceForOverlay() };
    crate::result::check(res)
}

/// Start the system-shutdown sequence.
///
/// Only available with `AppletType_SystemApplet`, or on 15.0.0+ with
/// `AppletType_LibraryApplet`/`AppletType_OverlayApplet`.
///
/// Calls `appletStartShutdownSequence`.
pub fn start_shutdown_sequence() -> crate::Result<()> {
    let res = unsafe { sys::appletStartShutdownSequence() };
    crate::result::check(res)
}

/// Start the system-shutdown sequence. This will enter an infinite-sleep-loop on success.
///
/// Only available with `AppletType_OverlayApplet` on 6.0.0+.
///
/// Calls `appletStartShutdownSequenceForOverlay`.
pub fn start_shutdown_sequence_for_overlay() -> crate::Result<()> {
    let res = unsafe { sys::appletStartShutdownSequenceForOverlay() };
    crate::result::check(res)
}

/// Start the sequence for entering sleep-mode.
///
/// Only available with `AppletType_SystemApplet`, or on 15.0.0+ with
/// `AppletType_LibraryApplet`/`AppletType_OverlayApplet`.
///
/// Calls `appletStartSleepSequence`.
pub fn start_sleep_sequence(flag: bool) -> crate::Result<()> {
    let res = unsafe { sys::appletStartSleepSequence(flag) };
    crate::result::check(res)
}

/// Takes a screenshot of the current applet Layer into the specified CaptureSharedBuffer.
///
/// Only available with 2.0.0+.
///
/// Calls `appletTakeScreenShotOfOwnLayer`.
pub fn take_screen_shot_of_own_layer(
    flag: bool,
    capture_buf: sys::AppletCaptureSharedBuffer,
) -> crate::Result<()> {
    let res = unsafe { sys::appletTakeScreenShotOfOwnLayer(flag, capture_buf) };
    crate::result::check(res)
}

/// Takes a screenshot of the current applet Layer into the specified CaptureSharedBuffer.
/// Same as `appletTakeScreenShotOfOwnLayer` except for the additional immediately param.
///
/// Only available with 6.0.0+.
///
/// Calls `appletTakeScreenShotOfOwnLayerEx`.
///
/// libnx does not know what `unknown` means.
pub fn take_screen_shot_of_own_layer_ex(
    unknown: bool,
    immediately: bool,
    capture_buf: sys::AppletCaptureSharedBuffer,
) -> crate::Result<()> {
    let res = unsafe { sys::appletTakeScreenShotOfOwnLayerEx(unknown, immediately, capture_buf) };
    crate::result::check(res)
}

/// TerminateAllLibraryApplets which were created by the current applet.
///
/// Calls `appletTerminateAllLibraryApplets`.
pub fn terminate_all_library_applets() -> crate::Result<()> {
    let res = unsafe { sys::appletTerminateAllLibraryApplets() };
    crate::result::check(res)
}

/// Terminates application and set reason.
///
/// Only available with `AppletType_OverlayApplet` on 2.0.0+.
///
/// Calls `appletTerminateApplicationAndSetReason`.
pub fn terminate_application_and_set_reason(reason: sys::Result) -> crate::Result<()> {
    let res = unsafe { sys::appletTerminateApplicationAndSetReason(reason) };
    crate::result::check(res)
}

/// This is similar to `appletTryPopFromAppletBoundChannelForDebug` (no DebugMode check),
/// except the used channel is loaded from elsewhere and must be in the range 31-32.
///
/// Only available with `AppletType_SystemApplet`, `AppletType_LibraryApplet`, or
/// `AppletType_OverlayApplet`, on 9.0.0+.
///
/// Calls `appletTryPopFromAppletBoundChannel`.
pub fn try_pop_from_applet_bound_channel() -> crate::Result<Storage> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut raw: sys::AppletStorage = unsafe { mem::zeroed() };
    let res = unsafe { sys::appletTryPopFromAppletBoundChannel(&mut raw) };
    crate::result::check(res)?;
    Ok(Storage {
        raw,
        has_tmem: false,
    })
}

/// The channel must not be 0 and must match the value previously saved by
/// `appletPushToAppletBoundChannelForDebug`, otherwise errors are returned. Then the output
/// storage is popped from the StorageChannel.
///
/// Only available on 9.0.0+. DebugMode must be enabled.
///
/// Calls `appletTryPopFromAppletBoundChannelForDebug`.
pub fn try_pop_from_applet_bound_channel_for_debug(channel: sys::s32) -> crate::Result<Storage> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut raw: sys::AppletStorage = unsafe { mem::zeroed() };
    let res = unsafe { sys::appletTryPopFromAppletBoundChannelForDebug(&mut raw, channel) };
    crate::result::check(res)?;
    Ok(Storage {
        raw,
        has_tmem: false,
    })
}

/// Pops a storage from the FriendInvitation StorageChannel.
///
/// Only available with `AppletType_*Application` on 9.0.0+.
///
/// Calls `appletTryPopFromFriendInvitationStorageChannel`.
pub fn try_pop_from_friend_invitation_storage_channel() -> crate::Result<Storage> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut raw: sys::AppletStorage = unsafe { mem::zeroed() };
    let res = unsafe { sys::appletTryPopFromFriendInvitationStorageChannel(&mut raw) };
    crate::result::check(res)?;
    Ok(Storage {
        raw,
        has_tmem: false,
    })
}

/// Pops a storage from the Notification StorageChannel.
///
/// Only available with `AppletType_*Application` on 9.0.0+.
///
/// Calls `appletTryPopFromNotificationStorageChannel`.
pub fn try_pop_from_notification_storage_channel() -> crate::Result<Storage> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut raw: sys::AppletStorage = unsafe { mem::zeroed() };
    let res = unsafe { sys::appletTryPopFromNotificationStorageChannel(&mut raw) };
    crate::result::check(res)?;
    Ok(Storage {
        raw,
        has_tmem: false,
    })
}

/// Unlocks the foreground.
///
/// Only available with `AppletType_SystemApplet`, or on 15.0.0+ with
/// `AppletType_LibraryApplet`.
///
/// Calls `appletUnlockForeground`.
pub fn unlock_foreground() -> crate::Result<()> {
    let res = unsafe { sys::appletUnlockForeground() };
    crate::result::check(res)
}

/// Unpop a storage for current-`LibraryApplet` Extra input.
///
/// Only available with `AppletType_LibraryApplet`.
///
/// Calls `appletUnpopExtraStorage`.
pub fn unpop_extra_storage(mut s: Storage) -> crate::Result<()> {
    let res = unsafe { sys::appletUnpopExtraStorage(&mut s.raw) };
    crate::result::check(res)
}

/// Unpop a storage for current-`LibraryApplet` input.
///
/// Only available with `AppletType_LibraryApplet`.
///
/// Calls `appletUnpopInData`.
pub fn unpop_in_data(mut s: Storage) -> crate::Result<()> {
    let res = unsafe { sys::appletUnpopInData(&mut s.raw) };
    crate::result::check(res)
}

/// UnreserveResourceForMovieOperation. Must be used at some point after all finished with
/// GameMovieTrimmer usage (`appletCreateGameMovieTrimmer`).
///
/// Only available with `AppletType_LibraryApplet` on 5.0.0+.
///
/// Calls `appletUnreserveResourceForMovieOperation`.
pub fn unreserve_resource_for_movie_operation() -> crate::Result<()> {
    let res = unsafe { sys::appletUnreserveResourceForMovieOperation() };
    crate::result::check(res)
}

/// Update the CallerApplet CaptureImage.
///
/// Calls `appletUpdateCallerAppletCaptureImage`.
pub fn update_caller_applet_capture_image() -> crate::Result<()> {
    let res = unsafe { sys::appletUpdateCallerAppletCaptureImage() };
    crate::result::check(res)
}

/// UpdateDefaultDisplayResolution. Uses an omm cmd internally.
///
/// Only available with `AppletType_SystemApplet` on 3.0.0+, or on 15.0.0+ with
/// `AppletType_LibraryApplet`/`AppletType_OverlayApplet`.
///
/// Calls `appletUpdateDefaultDisplayResolution`.
pub fn update_default_display_resolution() -> crate::Result<()> {
    let res = unsafe { sys::appletUpdateDefaultDisplayResolution() };
    crate::result::check(res)
}

/// Update the LastForeground CaptureImage.
///
/// Calls `appletUpdateLastForegroundCaptureImage`.
pub fn update_last_foreground_capture_image() -> crate::Result<()> {
    let res = unsafe { sys::appletUpdateLastForegroundCaptureImage() };
    crate::result::check(res)
}
/// Writes the general storage for debug from `buffer`.
pub fn write_general_storage_for_debug(
    buffer: &[u8],
    id: sys::u64_,
    offset: sys::u64_,
) -> crate::Result<()> {
    let res = unsafe {
        sys::appletWriteGeneralStorageForDebug(buffer.as_ptr().cast(), buffer.len(), id, offset)
    };
    crate::result::check(res)
}
/// Writes the theme storage from `buffer`.
pub fn write_theme_storage(buffer: &[u8], offset: sys::u64_) -> crate::Result<()> {
    let res = unsafe { sys::appletWriteThemeStorage(buffer.as_ptr().cast(), buffer.len(), offset) };
    crate::result::check(res)
}

/// A running or created application.
///
/// Get one from [`create_application`], [`open_main_application`] or one of the
/// `pop_*_application` functions. Only system applets and a few other applet
/// types may use this. Dropping it calls `appletApplicationClose`.
pub struct Application {
    raw: sys::AppletApplication,
}

impl Application {
    /// Returns whether the AppletApplication object was initialized.
    ///
    /// Calls `appletApplicationActive`.
    pub fn is_active(&mut self) -> bool {
        unsafe { sys::appletApplicationActive(&mut self.raw) }
    }

    /// AreAnyLibraryAppletsLeft which were created by the Application.
    ///
    /// Calls `appletApplicationAreAnyLibraryAppletsLeft`.
    pub fn are_any_library_applets_left(&mut self) -> crate::Result<bool> {
        let mut out: bool = false;
        let res =
            unsafe { sys::appletApplicationAreAnyLibraryAppletsLeft(&mut self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Waits on the Application StateChangedEvent with timeout=0, and returns whether it was
    /// successful.
    ///
    /// Calls `appletApplicationCheckFinished`.
    pub fn check_finished(&mut self) -> bool {
        unsafe { sys::appletApplicationCheckFinished(&mut self.raw) }
    }

    /// Checks rights environment available.
    ///
    /// Only available on 6.0.0+.
    ///
    /// Calls `appletApplicationCheckRightsEnvironmentAvailable`.
    pub fn check_rights_environment_available(&mut self) -> crate::Result<bool> {
        let mut out: bool = false;
        let res = unsafe {
            sys::appletApplicationCheckRightsEnvironmentAvailable(&mut self.raw, &mut out)
        };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the `NacpStruct` for the Application.
    ///
    /// Calls `appletApplicationGetApplicationControlProperty`.
    pub fn application_control_property(&mut self) -> crate::Result<sys::NacpStruct> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut nacp: sys::NacpStruct = unsafe { core::mem::zeroed() };
        let res = unsafe {
            sys::appletApplicationGetApplicationControlProperty(&mut self.raw, &mut nacp)
        };
        crate::result::check(res)?;
        Ok(nacp)
    }

    /// Gets the ApplicationId for the Application.
    ///
    /// Calls `appletApplicationGetApplicationId`.
    pub fn application_id(&mut self) -> crate::Result<u64> {
        let mut application_id: sys::u64_ = 0;
        let res =
            unsafe { sys::appletApplicationGetApplicationId(&mut self.raw, &mut application_id) };
        crate::result::check(res)?;
        Ok(application_id)
    }

    /// Gets the `AppletApplicationLaunchProperty` for the Application.
    ///
    /// Only available on 2.0.0+. Not usable when the `AppletApplication` is for an
    /// `AppletType_SystemApplication`.
    ///
    /// Calls `appletApplicationGetApplicationLaunchProperty`.
    pub fn application_launch_property(
        &mut self,
    ) -> crate::Result<sys::AppletApplicationLaunchProperty> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out: sys::AppletApplicationLaunchProperty = unsafe { core::mem::zeroed() };
        let res =
            unsafe { sys::appletApplicationGetApplicationLaunchProperty(&mut self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the `AppletApplicationLaunchRequestInfo` for the Application.
    ///
    /// Only available on 6.0.0+.
    ///
    /// Calls `appletApplicationGetApplicationLaunchRequestInfo`.
    pub fn application_launch_request_info(
        &mut self,
    ) -> crate::Result<sys::AppletApplicationLaunchRequestInfo> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out: sys::AppletApplicationLaunchRequestInfo = unsafe { core::mem::zeroed() };
        let res = unsafe {
            sys::appletApplicationGetApplicationLaunchRequestInfo(&mut self.raw, &mut out)
        };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets an array of userIds for the Application DesirableUids.
    ///
    /// Only available on 6.0.0+.
    ///
    /// qlaunch only uses 1 userId with this.
    ///
    /// Calls `appletApplicationGetDesirableUids`.
    pub fn desirable_uids(&mut self, uids: &mut [sys::AccountUid]) -> crate::Result<usize> {
        let mut total: sys::s32 = 0;
        // SAFETY: the count passed to libnx is the length of the slice it is paired with.
        let res = unsafe {
            sys::appletApplicationGetDesirableUids(
                &mut self.raw,
                uids.as_mut_ptr(),
                crate::slice_len(uids),
                &mut total,
            )
        };
        crate::result::check(res)?;
        Ok(total as usize)
    }

    /// Gets the `AppletApplicationExitReason` set by `appletApplicationJoin`.
    ///
    /// Calls `appletApplicationGetExitReason`.
    pub fn exit_reason(&mut self) -> sys::AppletApplicationExitReason {
        unsafe { sys::appletApplicationGetExitReason(&mut self.raw) }
    }

    /// Gets the ns rights environment handle.
    ///
    /// Only available on 6.0.0+.
    ///
    /// Calls `appletApplicationGetNsRightsEnvironmentHandle`.
    pub fn ns_rights_environment_handle(&mut self) -> crate::Result<u64> {
        let mut handle: sys::u64_ = 0;
        let res = unsafe {
            sys::appletApplicationGetNsRightsEnvironmentHandle(&mut self.raw, &mut handle)
        };
        crate::result::check(res)?;
        Ok(handle)
    }

    /// Gets whether the savedata specified by the input ApplicationId is accessible.
    ///
    /// Only available on 8.0.0+.
    ///
    /// Calls `appletApplicationHasSaveDataAccessPermission`.
    pub fn has_save_data_access_permission(
        &mut self,
        application_id: sys::u64_,
    ) -> crate::Result<bool> {
        let mut out: bool = false;
        let res = unsafe {
            sys::appletApplicationHasSaveDataAccessPermission(
                &mut self.raw,
                application_id,
                &mut out,
            )
        };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Waits for the Application to exit.
    ///
    /// Calls `appletApplicationJoin`.
    pub fn join(&mut self) {
        unsafe { sys::appletApplicationJoin(&mut self.raw) };
    }

    /// Pushes a LaunchParameter AppletStorage to the Application.
    ///
    /// Calls `appletApplicationPushLaunchParameter`.
    pub fn push_launch_parameter(
        &mut self,
        kind: sys::AppletLaunchParameterKind,
        mut s: Storage,
    ) -> crate::Result<()> {
        let res =
            unsafe { sys::appletApplicationPushLaunchParameter(&mut self.raw, kind, &mut s.raw) };
        crate::result::check(res)
    }

    /// Pushes a buffer to the friend invitation storage channel.
    pub fn push_to_friend_invitation_storage_channel(
        &mut self,
        uid: sys::AccountUid,
        buffer: &[u8],
    ) -> crate::Result<()> {
        // SAFETY: `a` and `buffer` are valid for the call.
        let res = unsafe {
            sys::appletApplicationPushToFriendInvitationStorageChannel(
                &mut self.raw,
                uid,
                buffer.as_ptr().cast(),
                buffer.len() as u64,
            )
        };
        crate::result::check(res)
    }

    /// Pushes a buffer to the notification storage channel.
    pub fn push_to_notification_storage_channel(&mut self, buffer: &[u8]) -> crate::Result<()> {
        // SAFETY: `a` and `buffer` are valid for the call.
        let res = unsafe {
            sys::appletApplicationPushToNotificationStorageChannel(
                &mut self.raw,
                buffer.as_ptr().cast(),
                buffer.len() as u64,
            )
        };
        crate::result::check(res)
    }

    /// Reports application exit timeout.
    ///
    /// Only available on 6.0.0+.
    ///
    /// Calls `appletApplicationReportApplicationExitTimeout`.
    pub fn report_application_exit_timeout(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::appletApplicationReportApplicationExitTimeout(&mut self.raw) };
        crate::result::check(res)
    }

    /// Requests the application soft reset.
    ///
    /// Only available on 10.0.0+.
    ///
    /// Calls `appletApplicationRequestApplicationSoftReset`.
    pub fn request_application_soft_reset(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::appletApplicationRequestApplicationSoftReset(&mut self.raw) };
        crate::result::check(res)
    }

    /// Requests the Application to exit.
    ///
    /// Calls `appletApplicationRequestExit`.
    pub fn request_exit(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::appletApplicationRequestExit(&mut self.raw) };
        crate::result::check(res)
    }

    /// Calls the same func as `appletHolderRequestExitOrTerminate` with the output
    /// IAppletAccessor from the GetCurrentLibraryApplet cmd.
    ///
    /// Calls `appletApplicationRequestExitLibraryAppletOrTerminate`.
    pub fn request_exit_library_applet_or_terminate(
        &mut self,
        timeout: sys::u64_,
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::appletApplicationRequestExitLibraryAppletOrTerminate(&mut self.raw, timeout)
        };
        crate::result::check(res)
    }

    /// Requests the for application to get foreground.
    ///
    /// Calls `appletApplicationRequestForApplicationToGetForeground`.
    pub fn request_for_application_to_get_foreground(&mut self) -> crate::Result<()> {
        let res =
            unsafe { sys::appletApplicationRequestForApplicationToGetForeground(&mut self.raw) };
        crate::result::check(res)
    }

    /// RestartApplicationTimer.
    ///
    /// Only available on 10.0.0+.
    ///
    /// Calls `appletApplicationRestartApplicationTimer`.
    pub fn restart_application_timer(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::appletApplicationRestartApplicationTimer(&mut self.raw) };
        crate::result::check(res)
    }

    /// Sets the `AppletApplicationAttribute` for the Application.
    ///
    /// Only available on 8.0.0+.
    ///
    /// Calls `appletApplicationSetApplicationAttribute`.
    pub fn set_application_attribute(
        &mut self,
        attr: &sys::AppletApplicationAttribute,
    ) -> crate::Result<()> {
        let res = unsafe { sys::appletApplicationSetApplicationAttribute(&mut self.raw, attr) };
        crate::result::check(res)
    }

    /// SetUsers for the Application.
    ///
    /// Only available on 6.0.0+.
    ///
    /// Calls `appletApplicationSetUsers`.
    pub fn set_users(&mut self, uids: &[sys::AccountUid], flag: bool) -> crate::Result<()> {
        // SAFETY: the count passed to libnx is the length of the slice it is paired with.
        let res = unsafe {
            sys::appletApplicationSetUsers(
                &mut self.raw,
                uids.as_ptr(),
                crate::slice_len(uids),
                flag,
            )
        };
        crate::result::check(res)
    }

    /// Starts the Application.
    ///
    /// Calls `appletApplicationStart`.
    pub fn start(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::appletApplicationStart(&mut self.raw) };
        crate::result::check(res)
    }

    /// Terminate the Application.
    ///
    /// Calls `appletApplicationTerminate`.
    pub fn terminate(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::appletApplicationTerminate(&mut self.raw) };
        crate::result::check(res)
    }

    /// TerminateAllLibraryApplets which were created by the Application.
    ///
    /// Calls `appletApplicationTerminateAllLibraryApplets`.
    pub fn terminate_all_library_applets(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::appletApplicationTerminateAllLibraryApplets(&mut self.raw) };
        crate::result::check(res)
    }
}

impl Drop for Application {
    fn drop(&mut self) {
        // SAFETY: this value owns the application session.
        unsafe { sys::appletApplicationClose(&mut self.raw) };
    }
}

/// Access to a lock that the system shares between applets.
///
/// Dropping it calls `appletLockAccessorClose`, which does not unlock the lock.
pub struct LockAccessor {
    raw: sys::AppletLockAccessor,
}

impl LockAccessor {
    /// Lock a LockAccessor.
    ///
    /// Calls `appletLockAccessorLock`.
    pub fn lock(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::appletLockAccessorLock(&mut self.raw) };
        crate::result::check(res)
    }

    /// TryLock a LockAccessor.
    ///
    /// Calls `appletLockAccessorTryLock`.
    pub fn try_lock(&mut self) -> crate::Result<bool> {
        let mut flag: bool = false;
        let res = unsafe { sys::appletLockAccessorTryLock(&mut self.raw, &mut flag) };
        crate::result::check(res)?;
        Ok(flag)
    }

    /// Unlock a LockAccessor.
    ///
    /// Calls `appletLockAccessorUnlock`.
    pub fn unlock(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::appletLockAccessorUnlock(&mut self.raw) };
        crate::result::check(res)
    }
}

impl Drop for LockAccessor {
    fn drop(&mut self) {
        // SAFETY: this value owns the lock session.
        unsafe { sys::appletLockAccessorClose(&mut self.raw) };
    }
}

/// Handles GPU errors by hand.
///
/// Get one from [`open_my_gpu_error_handler`]. Dropping it calls
/// `appletGpuErrorHandlerClose`.
pub struct GpuErrorHandler {
    raw: sys::AppletGpuErrorHandler,
}

impl GpuErrorHandler {
    /// FinishManualGpuErrorHandling.
    ///
    /// Calls `appletGpuErrorHandlerFinishManualGpuErrorHandling`.
    pub fn finish_manual_gpu_error_handling(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::appletGpuErrorHandlerFinishManualGpuErrorHandling(&mut self.raw) };
        crate::result::check(res)
    }

    /// Gets the manual gpu error detection system event.
    ///
    /// Calls `appletGpuErrorHandlerGetManualGpuErrorDetectionSystemEvent`.
    pub fn manual_gpu_error_detection_system_event(&mut self) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe {
            sys::appletGpuErrorHandlerGetManualGpuErrorDetectionSystemEvent(
                &mut self.raw,
                &mut out_event,
            )
        };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out_event) })
    }

    /// Gets manual GPU error info into `buffer` and returns the output value.
    pub fn manual_gpu_error_info(&mut self, buffer: &mut [u8]) -> crate::Result<u64> {
        let mut out = 0u64;
        let res = unsafe {
            sys::appletGpuErrorHandlerGetManualGpuErrorInfo(
                &mut self.raw,
                buffer.as_mut_ptr().cast(),
                buffer.len(),
                &mut out,
            )
        };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the size of the info available with `appletGpuErrorHandlerGetManualGpuErrorInfo`.
    ///
    /// Calls `appletGpuErrorHandlerGetManualGpuErrorInfoSize`.
    pub fn manual_gpu_error_info_size(&mut self) -> crate::Result<u64> {
        let mut out: sys::u64_ = 0;
        let res =
            unsafe { sys::appletGpuErrorHandlerGetManualGpuErrorInfoSize(&mut self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }
}

impl Drop for GpuErrorHandler {
    fn drop(&mut self) {
        // SAFETY: this value owns the handler session.
        unsafe { sys::appletGpuErrorHandlerClose(&mut self.raw) };
    }
}

/// Removes an applet status hook.
///
/// Calls `appletUnhook`.
///
/// # Safety
///
/// `cookie` must have been registered with [`hook`] and not removed yet.
pub unsafe fn unhook(cookie: &mut sys::AppletHookCookie) {
    // SAFETY: the caller guarantees that `cookie` is registered.
    unsafe { sys::appletUnhook(cookie) };
}
