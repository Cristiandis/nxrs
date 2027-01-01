//! System settings wrappers from `switch/services/set.h`.
//!
//! [`Set`] and [`SetSys`] are exclusive guards for the `set` and `setsys`
//! services. Each guard initializes its service on creation and exits it in
//! `Drop`.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::set::SetSys;
//!
//! if let Some(sys) = SetSys::open()? {
//!     let version = sys.firmware_version()?;
//! #   let _ = version;
//! }
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use core::mem;
use nxrs_sys as sys;

static SET_OPEN: Guard = Guard::new();
static SETSYS_OPEN: Guard = Guard::new();

fn get_bool(f: unsafe extern "C" fn(*mut bool) -> sys::Result) -> crate::Result<bool> {
    let mut out = false;
    // SAFETY: the libnx getter writes one bool on success.
    let res = unsafe { f(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

fn set_bool(f: unsafe extern "C" fn(bool) -> sys::Result, value: bool) -> crate::Result<()> {
    // SAFETY: the libnx setter takes a plain bool.
    let res = unsafe { f(value) };
    crate::result::check(res)
}

fn get_u64(f: unsafe extern "C" fn(*mut u64) -> sys::Result) -> crate::Result<u64> {
    let mut out = 0u64;
    // SAFETY: the libnx getter writes one u64 on success.
    let res = unsafe { f(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

fn set_u64(f: unsafe extern "C" fn(u64) -> sys::Result, value: u64) -> crate::Result<()> {
    // SAFETY: the libnx setter takes a plain u64.
    let res = unsafe { f(value) };
    crate::result::check(res)
}

fn get_u32(f: unsafe extern "C" fn(*mut u32) -> sys::Result) -> crate::Result<u32> {
    let mut out = 0u32;
    // SAFETY: the libnx getter writes one u32 on success.
    let res = unsafe { f(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

fn set_u32(f: unsafe extern "C" fn(u32) -> sys::Result, value: u32) -> crate::Result<()> {
    // SAFETY: the libnx setter takes a plain u32.
    let res = unsafe { f(value) };
    crate::result::check(res)
}

fn get_struct<T: Copy>(f: unsafe extern "C" fn(*mut T) -> sys::Result) -> crate::Result<T> {
    // SAFETY: zero bytes form the initial value of the libnx plain C struct.
    let mut out: T = unsafe { mem::zeroed() };
    // SAFETY: the libnx getter writes `out` on success.
    let res = unsafe { f(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

fn set_struct<T>(f: unsafe extern "C" fn(*const T) -> sys::Result, value: &T) -> crate::Result<()> {
    // SAFETY: `value` is a valid libnx struct for the duration of the call.
    let res = unsafe { f(value) };
    crate::result::check(res)
}

/// An exclusive guard for the global `set` service.
pub struct Set {
    _private: (),
}

impl Set {
    /// Initializes the `set` service.
    ///
    /// Returns `None` when another [`Set`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !SET_OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only `set` guard.
        let res = unsafe { sys::setInitialize() };
        if let Err(err) = crate::result::check(res) {
            SET_OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Converts a raw language code to a libnx language value.
    pub fn make_language(&self, language_code: u64) -> crate::Result<sys::SetLanguage> {
        let mut out: sys::SetLanguage = 0;
        let res = unsafe { sys::setMakeLanguage(language_code, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Converts a libnx language value to a raw language code.
    pub fn make_language_code(&self, language: sys::SetLanguage) -> crate::Result<u64> {
        let mut out = 0u64;
        let res = unsafe { sys::setMakeLanguageCode(language, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns the system language code.
    pub fn system_language(&self) -> crate::Result<u64> {
        get_u64(sys::setGetSystemLanguage)
    }

    /// Returns the current language code.
    pub fn language_code(&self) -> crate::Result<u64> {
        get_u64(sys::setGetLanguageCode)
    }

    /// Lists available language codes into `out` and returns the entry count.
    pub fn available_language_codes(&self, out: &mut [u64]) -> crate::Result<usize> {
        let mut total: sys::s32 = 0;
        let count = out.len();
        let res = unsafe { sys::setGetAvailableLanguageCodes(&mut total, out.as_mut_ptr(), count) };
        crate::result::check(res)?;
        Ok(total.max(0) as usize)
    }

    /// Returns the number of available language codes.
    pub fn available_language_code_count(&self) -> crate::Result<u32> {
        let mut total: sys::s32 = 0;
        let res = unsafe { sys::setGetAvailableLanguageCodeCount(&mut total) };
        crate::result::check(res)?;
        Ok(total.max(0) as u32)
    }

    /// Returns the system region code.
    pub fn region_code(&self) -> crate::Result<sys::SetRegion> {
        get_struct(sys::setGetRegionCode)
    }

    /// Returns the quest flag.
    pub fn quest_flag(&self) -> crate::Result<bool> {
        get_bool(sys::setGetQuestFlag)
    }

    /// Returns the device nickname from the `set` service.
    pub fn device_nickname(&self) -> crate::Result<sys::SetSysDeviceNickName> {
        get_struct(sys::setGetDeviceNickname)
    }
}

impl Drop for Set {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `set` service.
        unsafe {
            sys::setExit();
        }
        SET_OPEN.release();
    }
}

/// The console color set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorSet {
    /// Light colors.
    Light,
    /// Dark colors.
    Dark,
    /// A color set id this wrapper does not know.
    Other(sys::ColorSetId),
}

/// An exclusive guard for the global `setsys` service.
pub struct SetSys {
    _private: (),
}

impl SetSys {
    /// Initializes the `setsys` service.
    ///
    /// Returns `None` when another [`SetSys`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !SETSYS_OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only `setsys` guard.
        let res = unsafe { sys::setsysInitialize() };
        if let Err(err) = crate::result::check(res) {
            SETSYS_OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Sets the system language code.
    pub fn set_language_code(&self, language_code: u64) -> crate::Result<()> {
        set_u64(sys::setsysSetLanguageCode, language_code)
    }

    /// Returns the firmware version.
    pub fn firmware_version(&self) -> crate::Result<sys::SetSysFirmwareVersion> {
        get_struct(sys::setsysGetFirmwareVersion)
    }

    /// Returns the firmware version digest.
    pub fn firmware_version_digest(&self) -> crate::Result<sys::SetSysFirmwareVersionDigest> {
        get_struct(sys::setsysGetFirmwareVersionDigest)
    }

    /// Returns the lock screen flag.
    pub fn lock_screen_flag(&self) -> crate::Result<bool> {
        get_bool(sys::setsysGetLockScreenFlag)
    }

    /// Sets the lock screen flag.
    pub fn set_lock_screen_flag(&self, flag: bool) -> crate::Result<()> {
        set_bool(sys::setsysSetLockScreenFlag, flag)
    }

    /// Returns the backlight settings.
    pub fn backlight_settings(&self) -> crate::Result<sys::SetSysBacklightSettings> {
        get_struct(sys::setsysGetBacklightSettings)
    }

    /// Sets the backlight settings.
    pub fn set_backlight_settings(
        &self,
        settings: &sys::SetSysBacklightSettings,
    ) -> crate::Result<()> {
        set_struct(sys::setsysSetBacklightSettings, settings)
    }

    /// Returns the external steady clock source id.
    pub fn external_steady_clock_source_id(&self) -> crate::Result<sys::Uuid> {
        get_struct(sys::setsysGetExternalSteadyClockSourceId)
    }

    /// Sets the external steady clock source id.
    pub fn set_external_steady_clock_source_id(&self, id: &sys::Uuid) -> crate::Result<()> {
        set_struct(sys::setsysSetExternalSteadyClockSourceId, id)
    }

    /// Returns the user system clock context.
    pub fn user_system_clock_context(&self) -> crate::Result<sys::TimeSystemClockContext> {
        get_struct(sys::setsysGetUserSystemClockContext)
    }

    /// Sets the user system clock context.
    pub fn set_user_system_clock_context(
        &self,
        context: &sys::TimeSystemClockContext,
    ) -> crate::Result<()> {
        set_struct(sys::setsysSetUserSystemClockContext, context)
    }

    /// Returns the account settings.
    pub fn account_settings(&self) -> crate::Result<sys::SetSysAccountSettings> {
        get_struct(sys::setsysGetAccountSettings)
    }

    /// Sets the account settings.
    pub fn set_account_settings(&self, settings: sys::SetSysAccountSettings) -> crate::Result<()> {
        let res = unsafe { sys::setsysSetAccountSettings(settings) };
        crate::result::check(res)
    }

    /// Returns the audio volume for `device`.
    pub fn audio_volume(
        &self,
        device: sys::SetSysAudioDevice,
    ) -> crate::Result<sys::SetSysAudioVolume> {
        let mut out: sys::SetSysAudioVolume = unsafe { mem::zeroed() };
        let res = unsafe { sys::setsysGetAudioVolume(device, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Sets the audio volume for `device`.
    pub fn set_audio_volume(
        &self,
        device: sys::SetSysAudioDevice,
        volume: &sys::SetSysAudioVolume,
    ) -> crate::Result<()> {
        let res = unsafe { sys::setsysSetAudioVolume(device, volume) };
        crate::result::check(res)
    }

    /// Returns the current color set id.
    pub fn color_set_id(&self) -> crate::Result<sys::ColorSetId> {
        get_struct(sys::setsysGetColorSetId)
    }

    /// Returns whether the console uses the light or dark color set.
    pub fn color_set(&self) -> crate::Result<ColorSet> {
        let id = self.color_set_id()?;
        Ok(match id {
            sys::ColorSetId_ColorSetId_Light => ColorSet::Light,
            sys::ColorSetId_ColorSetId_Dark => ColorSet::Dark,
            other => ColorSet::Other(other),
        })
    }

    /// Sets the current color set id.
    pub fn set_color_set_id(&self, id: sys::ColorSetId) -> crate::Result<()> {
        let res = unsafe { sys::setsysSetColorSetId(id) };
        crate::result::check(res)
    }

    /// Returns the console information upload flag.
    pub fn console_information_upload_flag(&self) -> crate::Result<bool> {
        get_bool(sys::setsysGetConsoleInformationUploadFlag)
    }

    /// Sets the console information upload flag.
    pub fn set_console_information_upload_flag(&self, flag: bool) -> crate::Result<()> {
        set_bool(sys::setsysSetConsoleInformationUploadFlag, flag)
    }

    /// Returns the automatic application download flag.
    pub fn automatic_application_download_flag(&self) -> crate::Result<bool> {
        get_bool(sys::setsysGetAutomaticApplicationDownloadFlag)
    }

    /// Sets the automatic application download flag.
    pub fn set_automatic_application_download_flag(&self, flag: bool) -> crate::Result<()> {
        set_bool(sys::setsysSetAutomaticApplicationDownloadFlag, flag)
    }

    /// Returns the notification settings.
    pub fn notification_settings(&self) -> crate::Result<sys::SetSysNotificationSettings> {
        get_struct(sys::setsysGetNotificationSettings)
    }

    /// Sets the notification settings.
    pub fn set_notification_settings(
        &self,
        settings: &sys::SetSysNotificationSettings,
    ) -> crate::Result<()> {
        set_struct(sys::setsysSetNotificationSettings, settings)
    }

    /// Returns the vibration master volume.
    pub fn vibration_master_volume(&self) -> crate::Result<f32> {
        let mut out = 0.0f32;
        let res = unsafe { sys::setsysGetVibrationMasterVolume(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Sets the vibration master volume.
    pub fn set_vibration_master_volume(&self, volume: f32) -> crate::Result<()> {
        // SAFETY: `volume` is a plain float.
        let res = unsafe { sys::setsysSetVibrationMasterVolume(volume) };
        crate::result::check(res)
    }

    /// Returns the TV settings.
    pub fn tv_settings(&self) -> crate::Result<sys::SetSysTvSettings> {
        get_struct(sys::setsysGetTvSettings)
    }

    /// Sets the TV settings.
    pub fn set_tv_settings(&self, settings: &sys::SetSysTvSettings) -> crate::Result<()> {
        set_struct(sys::setsysSetTvSettings, settings)
    }

    /// Returns the EDID data.
    pub fn edid(&self) -> crate::Result<sys::SetSysEdid> {
        get_struct(sys::setsysGetEdid)
    }

    /// Sets the EDID data.
    pub fn set_edid(&self, edid: &sys::SetSysEdid) -> crate::Result<()> {
        set_struct(sys::setsysSetEdid, edid)
    }

    /// Returns the audio output mode for `target`.
    pub fn audio_output_mode(
        &self,
        target: sys::SetSysAudioOutputModeTarget,
    ) -> crate::Result<sys::SetSysAudioOutputMode> {
        let mut out: sys::SetSysAudioOutputMode = 0;
        let res = unsafe { sys::setsysGetAudioOutputMode(target, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Sets the audio output mode for `target`.
    pub fn set_audio_output_mode(
        &self,
        target: sys::SetSysAudioOutputModeTarget,
        mode: sys::SetSysAudioOutputMode,
    ) -> crate::Result<()> {
        // SAFETY: both values are plain integers.
        let res = unsafe { sys::setsysSetAudioOutputMode(target, mode) };
        crate::result::check(res)
    }

    /// Returns the speaker auto mute flag.
    pub fn speaker_auto_mute_flag(&self) -> crate::Result<bool> {
        get_bool(sys::setsysGetSpeakerAutoMuteFlag)
    }

    /// Sets the speaker auto mute flag.
    pub fn set_speaker_auto_mute_flag(&self, flag: bool) -> crate::Result<()> {
        set_bool(sys::setsysSetSpeakerAutoMuteFlag, flag)
    }

    /// Returns the quest flag.
    pub fn quest_flag(&self) -> crate::Result<bool> {
        get_bool(sys::setsysGetQuestFlag)
    }

    /// Sets the quest flag.
    pub fn set_quest_flag(&self, flag: bool) -> crate::Result<()> {
        set_bool(sys::setsysSetQuestFlag, flag)
    }

    /// Returns the data deletion settings.
    pub fn data_deletion_settings(&self) -> crate::Result<sys::SetSysDataDeletionSettings> {
        get_struct(sys::setsysGetDataDeletionSettings)
    }

    /// Sets the data deletion settings.
    pub fn set_data_deletion_settings(
        &self,
        settings: &sys::SetSysDataDeletionSettings,
    ) -> crate::Result<()> {
        set_struct(sys::setsysSetDataDeletionSettings, settings)
    }

    /// Returns the initial system applet program id.
    pub fn initial_system_applet_program_id(&self) -> crate::Result<u64> {
        get_u64(sys::setsysGetInitialSystemAppletProgramId)
    }

    /// Returns the overlay display program id.
    pub fn overlay_disp_program_id(&self) -> crate::Result<u64> {
        get_u64(sys::setsysGetOverlayDispProgramId)
    }

    /// Returns the device time zone location name.
    pub fn device_time_zone_location_name(&self) -> crate::Result<sys::TimeLocationName> {
        get_struct(sys::setsysGetDeviceTimeZoneLocationName)
    }

    /// Sets the device time zone location name.
    pub fn set_device_time_zone_location_name(
        &self,
        name: &sys::TimeLocationName,
    ) -> crate::Result<()> {
        set_struct(sys::setsysSetDeviceTimeZoneLocationName, name)
    }

    /// Sets the system region code.
    pub fn set_region_code(&self, region: sys::SetRegion) -> crate::Result<()> {
        let res = unsafe { sys::setsysSetRegionCode(region) };
        crate::result::check(res)
    }

    /// Returns the network system clock context.
    pub fn network_system_clock_context(&self) -> crate::Result<sys::TimeSystemClockContext> {
        get_struct(sys::setsysGetNetworkSystemClockContext)
    }

    /// Sets the network system clock context.
    pub fn set_network_system_clock_context(
        &self,
        context: &sys::TimeSystemClockContext,
    ) -> crate::Result<()> {
        set_struct(sys::setsysSetNetworkSystemClockContext, context)
    }

    /// Returns whether user system clock automatic correction is enabled.
    pub fn user_system_clock_automatic_correction_enabled(&self) -> crate::Result<bool> {
        get_bool(sys::setsysIsUserSystemClockAutomaticCorrectionEnabled)
    }

    /// Sets user system clock automatic correction.
    pub fn set_user_system_clock_automatic_correction_enabled(
        &self,
        flag: bool,
    ) -> crate::Result<()> {
        set_bool(
            sys::setsysSetUserSystemClockAutomaticCorrectionEnabled,
            flag,
        )
    }

    /// Returns the debug mode flag.
    pub fn debug_mode_flag(&self) -> crate::Result<bool> {
        get_bool(sys::setsysGetDebugModeFlag)
    }

    /// Returns the primary album storage.
    pub fn primary_album_storage(&self) -> crate::Result<sys::SetSysPrimaryAlbumStorage> {
        get_struct(sys::setsysGetPrimaryAlbumStorage)
    }

    /// Sets the primary album storage.
    pub fn set_primary_album_storage(
        &self,
        storage: sys::SetSysPrimaryAlbumStorage,
    ) -> crate::Result<()> {
        let res = unsafe { sys::setsysSetPrimaryAlbumStorage(storage) };
        crate::result::check(res)
    }

    /// Returns the USB 3.0 enable flag.
    pub fn usb30_enable_flag(&self) -> crate::Result<bool> {
        get_bool(sys::setsysGetUsb30EnableFlag)
    }

    /// Sets the USB 3.0 enable flag.
    pub fn set_usb30_enable_flag(&self, flag: bool) -> crate::Result<()> {
        set_bool(sys::setsysSetUsb30EnableFlag, flag)
    }

    /// Returns the battery lot.
    pub fn battery_lot(&self) -> crate::Result<sys::SetBatteryLot> {
        get_struct(sys::setsysGetBatteryLot)
    }

    /// Returns the serial number.
    pub fn serial_number(&self) -> crate::Result<sys::SetSysSerialNumber> {
        get_struct(sys::setsysGetSerialNumber)
    }

    /// Returns the NFC enable flag.
    pub fn nfc_enable_flag(&self) -> crate::Result<bool> {
        get_bool(sys::setsysGetNfcEnableFlag)
    }

    /// Sets the NFC enable flag.
    pub fn set_nfc_enable_flag(&self, flag: bool) -> crate::Result<()> {
        set_bool(sys::setsysSetNfcEnableFlag, flag)
    }

    /// Returns the sleep settings.
    pub fn sleep_settings(&self) -> crate::Result<sys::SetSysSleepSettings> {
        get_struct(sys::setsysGetSleepSettings)
    }

    /// Sets the sleep settings.
    pub fn set_sleep_settings(&self, settings: &sys::SetSysSleepSettings) -> crate::Result<()> {
        set_struct(sys::setsysSetSleepSettings, settings)
    }

    /// Returns the wireless LAN enable flag.
    pub fn wireless_lan_enable_flag(&self) -> crate::Result<bool> {
        get_bool(sys::setsysGetWirelessLanEnableFlag)
    }

    /// Sets the wireless LAN enable flag.
    pub fn set_wireless_lan_enable_flag(&self, flag: bool) -> crate::Result<()> {
        set_bool(sys::setsysSetWirelessLanEnableFlag, flag)
    }

    /// Returns the initial launch settings.
    pub fn initial_launch_settings(&self) -> crate::Result<sys::SetSysInitialLaunchSettings> {
        get_struct(sys::setsysGetInitialLaunchSettings)
    }

    /// Sets the initial launch settings.
    pub fn set_initial_launch_settings(
        &self,
        settings: &sys::SetSysInitialLaunchSettings,
    ) -> crate::Result<()> {
        set_struct(sys::setsysSetInitialLaunchSettings, settings)
    }

    /// Returns the device nickname.
    pub fn device_nickname(&self) -> crate::Result<sys::SetSysDeviceNickName> {
        get_struct(sys::setsysGetDeviceNickname)
    }

    /// Sets the device nickname.
    pub fn set_device_nickname(&self, nickname: &sys::SetSysDeviceNickName) -> crate::Result<()> {
        set_struct(sys::setsysSetDeviceNickname, nickname)
    }

    /// Returns the product model.
    pub fn product_model(&self) -> crate::Result<sys::SetSysProductModel> {
        get_struct(sys::setsysGetProductModel)
    }

    /// Returns the LDN channel.
    pub fn ldn_channel(&self) -> crate::Result<i32> {
        let mut out: sys::s32 = 0;
        let res = unsafe { sys::setsysGetLdnChannel(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Sets the LDN channel.
    pub fn set_ldn_channel(&self, channel: i32) -> crate::Result<()> {
        // SAFETY: `channel` is a plain integer.
        let res = unsafe { sys::setsysSetLdnChannel(channel) };
        crate::result::check(res)
    }

    /// Returns the two telemetry dirty flag words.
    pub fn telemetry_dirty_flags(&self) -> crate::Result<(u64, u64)> {
        let mut flags_0 = 0u64;
        let mut flags_1 = 0u64;
        let res = unsafe { sys::setsysGetTelemetryDirtyFlags(&mut flags_0, &mut flags_1) };
        crate::result::check(res)?;
        Ok((flags_0, flags_1))
    }

    /// Returns the PTM battery lot.
    pub fn ptm_battery_lot(&self) -> crate::Result<sys::SetBatteryLot> {
        get_struct(sys::setsysGetPtmBatteryLot)
    }

    /// Sets the PTM battery lot.
    pub fn set_ptm_battery_lot(&self, lot: &sys::SetBatteryLot) -> crate::Result<()> {
        set_struct(sys::setsysSetPtmBatteryLot, lot)
    }

    /// Returns the PTM fuel gauge parameter.
    pub fn ptm_fuel_gauge_parameter(&self) -> crate::Result<sys::SetSysPtmFuelGaugeParameter> {
        get_struct(sys::setsysGetPtmFuelGaugeParameter)
    }

    /// Sets the PTM fuel gauge parameter.
    pub fn set_ptm_fuel_gauge_parameter(
        &self,
        parameter: &sys::SetSysPtmFuelGaugeParameter,
    ) -> crate::Result<()> {
        set_struct(sys::setsysSetPtmFuelGaugeParameter, parameter)
    }

    /// Returns the Bluetooth enable flag.
    pub fn bluetooth_enable_flag(&self) -> crate::Result<bool> {
        get_bool(sys::setsysGetBluetoothEnableFlag)
    }

    /// Sets the Bluetooth enable flag.
    pub fn set_bluetooth_enable_flag(&self, flag: bool) -> crate::Result<()> {
        set_bool(sys::setsysSetBluetoothEnableFlag, flag)
    }

    /// Returns the Mii author id.
    pub fn mii_author_id(&self) -> crate::Result<sys::Uuid> {
        get_struct(sys::setsysGetMiiAuthorId)
    }

    /// Sets the shutdown RTC value.
    pub fn set_shutdown_rtc_value(&self, value: u64) -> crate::Result<()> {
        set_u64(sys::setsysSetShutdownRtcValue, value)
    }

    /// Returns the shutdown RTC value.
    pub fn shutdown_rtc_value(&self) -> crate::Result<u64> {
        get_u64(sys::setsysGetShutdownRtcValue)
    }

    /// Returns the two fatal dirty flag words.
    pub fn fatal_dirty_flags(&self) -> crate::Result<(u64, u64)> {
        let mut flags_0 = 0u64;
        let mut flags_1 = 0u64;
        let res = unsafe { sys::setsysGetFatalDirtyFlags(&mut flags_0, &mut flags_1) };
        crate::result::check(res)?;
        Ok((flags_0, flags_1))
    }

    /// Returns the auto update enable flag.
    pub fn auto_update_enable_flag(&self) -> crate::Result<bool> {
        get_bool(sys::setsysGetAutoUpdateEnableFlag)
    }

    /// Sets the auto update enable flag.
    pub fn set_auto_update_enable_flag(&self, flag: bool) -> crate::Result<()> {
        set_bool(sys::setsysSetAutoUpdateEnableFlag, flag)
    }

    /// Returns the battery percentage flag.
    pub fn battery_percentage_flag(&self) -> crate::Result<bool> {
        get_bool(sys::setsysGetBatteryPercentageFlag)
    }

    /// Sets the battery percentage flag.
    pub fn set_battery_percentage_flag(&self, flag: bool) -> crate::Result<()> {
        set_bool(sys::setsysSetBatteryPercentageFlag, flag)
    }

    /// Returns the external RTC reset flag.
    pub fn external_rtc_reset_flag(&self) -> crate::Result<bool> {
        get_bool(sys::setsysGetExternalRtcResetFlag)
    }

    /// Sets the external RTC reset flag.
    pub fn set_external_rtc_reset_flag(&self, flag: bool) -> crate::Result<()> {
        set_bool(sys::setsysSetExternalRtcResetFlag, flag)
    }

    /// Returns the USB full key enable flag.
    pub fn usb_full_key_enable_flag(&self) -> crate::Result<bool> {
        get_bool(sys::setsysGetUsbFullKeyEnableFlag)
    }

    /// Sets the USB full key enable flag.
    pub fn set_usb_full_key_enable_flag(&self, flag: bool) -> crate::Result<()> {
        set_bool(sys::setsysSetUsbFullKeyEnableFlag, flag)
    }

    /// Sets the external steady clock internal offset.
    pub fn set_external_steady_clock_internal_offset(&self, offset: u64) -> crate::Result<()> {
        set_u64(sys::setsysSetExternalSteadyClockInternalOffset, offset)
    }

    /// Returns the external steady clock internal offset.
    pub fn external_steady_clock_internal_offset(&self) -> crate::Result<u64> {
        get_u64(sys::setsysGetExternalSteadyClockInternalOffset)
    }

    /// Returns the extended backlight settings.
    pub fn backlight_settings_ex(&self) -> crate::Result<sys::SetSysBacklightSettingsEx> {
        get_struct(sys::setsysGetBacklightSettingsEx)
    }

    /// Sets the extended backlight settings.
    pub fn set_backlight_settings_ex(
        &self,
        settings: &sys::SetSysBacklightSettingsEx,
    ) -> crate::Result<()> {
        set_struct(sys::setsysSetBacklightSettingsEx, settings)
    }

    /// Returns the headphone volume warning count.
    pub fn headphone_volume_warning_count(&self) -> crate::Result<u32> {
        get_u32(sys::setsysGetHeadphoneVolumeWarningCount)
    }

    /// Sets the headphone volume warning count.
    pub fn set_headphone_volume_warning_count(&self, count: u32) -> crate::Result<()> {
        set_u32(sys::setsysSetHeadphoneVolumeWarningCount, count)
    }

    /// Returns the Bluetooth AFH enable flag.
    pub fn bluetooth_afh_enable_flag(&self) -> crate::Result<bool> {
        get_bool(sys::setsysGetBluetoothAfhEnableFlag)
    }

    /// Sets the Bluetooth AFH enable flag.
    pub fn set_bluetooth_afh_enable_flag(&self, flag: bool) -> crate::Result<()> {
        set_bool(sys::setsysSetBluetoothAfhEnableFlag, flag)
    }

    /// Returns the Bluetooth boost enable flag.
    pub fn bluetooth_boost_enable_flag(&self) -> crate::Result<bool> {
        get_bool(sys::setsysGetBluetoothBoostEnableFlag)
    }

    /// Sets the Bluetooth boost enable flag.
    pub fn set_bluetooth_boost_enable_flag(&self, flag: bool) -> crate::Result<()> {
        set_bool(sys::setsysSetBluetoothBoostEnableFlag, flag)
    }

    /// Returns the in repair process enable flag.
    pub fn in_repair_process_enable_flag(&self) -> crate::Result<bool> {
        get_bool(sys::setsysGetInRepairProcessEnableFlag)
    }

    /// Sets the in repair process enable flag.
    pub fn set_in_repair_process_enable_flag(&self, flag: bool) -> crate::Result<()> {
        set_bool(sys::setsysSetInRepairProcessEnableFlag, flag)
    }

    /// Returns the headphone volume update flag.
    pub fn headphone_volume_update_flag(&self) -> crate::Result<bool> {
        get_bool(sys::setsysGetHeadphoneVolumeUpdateFlag)
    }

    /// Sets the headphone volume update flag.
    pub fn set_headphone_volume_update_flag(&self, flag: bool) -> crate::Result<()> {
        set_bool(sys::setsysSetHeadphoneVolumeUpdateFlag, flag)
    }

    /// Returns the push notification activity mode on sleep.
    pub fn push_notification_activity_mode_on_sleep(&self) -> crate::Result<u32> {
        get_u32(sys::setsysGetPushNotificationActivityModeOnSleep)
    }

    /// Sets the push notification activity mode on sleep.
    pub fn set_push_notification_activity_mode_on_sleep(&self, mode: u32) -> crate::Result<()> {
        set_u32(sys::setsysSetPushNotificationActivityModeOnSleep, mode)
    }

    /// Returns the applet launch flags.
    pub fn applet_launch_flags(&self) -> crate::Result<u32> {
        get_u32(sys::setsysGetAppletLaunchFlags)
    }

    /// Sets the applet launch flags.
    pub fn set_applet_launch_flags(&self, flags: u32) -> crate::Result<()> {
        set_u32(sys::setsysSetAppletLaunchFlags, flags)
    }

    /// Returns the console six-axis sensor acceleration bias.
    pub fn console_six_axis_sensor_acceleration_bias(
        &self,
    ) -> crate::Result<sys::SetSysConsoleSixAxisSensorAccelerationBias> {
        get_struct(sys::setsysGetConsoleSixAxisSensorAccelerationBias)
    }

    /// Sets the console six-axis sensor acceleration bias.
    pub fn set_console_six_axis_sensor_acceleration_bias(
        &self,
        bias: &sys::SetSysConsoleSixAxisSensorAccelerationBias,
    ) -> crate::Result<()> {
        set_struct(sys::setsysSetConsoleSixAxisSensorAccelerationBias, bias)
    }

    /// Returns the console six-axis sensor angular velocity bias.
    pub fn console_six_axis_sensor_angular_velocity_bias(
        &self,
    ) -> crate::Result<sys::SetSysConsoleSixAxisSensorAngularVelocityBias> {
        get_struct(sys::setsysGetConsoleSixAxisSensorAngularVelocityBias)
    }

    /// Sets the console six-axis sensor angular velocity bias.
    pub fn set_console_six_axis_sensor_angular_velocity_bias(
        &self,
        bias: &sys::SetSysConsoleSixAxisSensorAngularVelocityBias,
    ) -> crate::Result<()> {
        set_struct(sys::setsysSetConsoleSixAxisSensorAngularVelocityBias, bias)
    }

    /// Returns the keyboard layout.
    pub fn keyboard_layout(&self) -> crate::Result<sys::SetKeyboardLayout> {
        get_struct(sys::setsysGetKeyboardLayout)
    }

    /// Sets the keyboard layout.
    pub fn set_keyboard_layout(&self, layout: sys::SetKeyboardLayout) -> crate::Result<()> {
        let res = unsafe { sys::setsysSetKeyboardLayout(layout) };
        crate::result::check(res)
    }

    /// Returns the web inspector flag.
    pub fn web_inspector_flag(&self) -> crate::Result<bool> {
        get_bool(sys::setsysGetWebInspectorFlag)
    }

    /// Returns whether the repair time reviser must run.
    pub fn requires_run_repair_time_reviser(&self) -> crate::Result<bool> {
        get_bool(sys::setsysGetRequiresRunRepairTimeReviser)
    }

    /// Sets the repair time reviser requirement flag.
    pub fn set_requires_run_repair_time_reviser(&self, flag: bool) -> crate::Result<()> {
        set_bool(sys::setsysSetRequiresRunRepairTimeReviser, flag)
    }

    /// Returns the PCTL ready flag.
    pub fn pctl_ready_flag(&self) -> crate::Result<bool> {
        get_bool(sys::setsysGetPctlReadyFlag)
    }

    /// Sets the PCTL ready flag.
    pub fn set_pctl_ready_flag(&self, flag: bool) -> crate::Result<()> {
        set_bool(sys::setsysSetPctlReadyFlag, flag)
    }

    /// Returns the USB 3.0 host enable flag.
    pub fn usb30_host_enable_flag(&self) -> crate::Result<bool> {
        get_bool(sys::setsysGetUsb30HostEnableFlag)
    }

    /// Sets the USB 3.0 host enable flag.
    pub fn set_usb30_host_enable_flag(&self, flag: bool) -> crate::Result<()> {
        set_bool(sys::setsysSetUsb30HostEnableFlag, flag)
    }

    /// Returns the USB 3.0 device enable flag.
    pub fn usb30_device_enable_flag(&self) -> crate::Result<bool> {
        get_bool(sys::setsysGetUsb30DeviceEnableFlag)
    }

    /// Sets the USB 3.0 device enable flag.
    pub fn set_usb30_device_enable_flag(&self, flag: bool) -> crate::Result<()> {
        set_bool(sys::setsysSetUsb30DeviceEnableFlag, flag)
    }

    /// Returns the zoom flag.
    pub fn zoom_flag(&self) -> crate::Result<bool> {
        get_bool(sys::setsysGetZoomFlag)
    }

    /// Sets the zoom flag.
    pub fn set_zoom_flag(&self, flag: bool) -> crate::Result<()> {
        set_bool(sys::setsysSetZoomFlag, flag)
    }

    /// Returns the platform region.
    pub fn platform_region(&self) -> crate::Result<sys::SetSysPlatformRegion> {
        get_struct(sys::setsysGetPlatformRegion)
    }

    /// Sets the platform region.
    pub fn set_platform_region(&self, region: sys::SetSysPlatformRegion) -> crate::Result<()> {
        let res = unsafe { sys::setsysSetPlatformRegion(region) };
        crate::result::check(res)
    }

    /// Returns the home menu scheme model.
    pub fn home_menu_scheme_model(&self) -> crate::Result<u32> {
        get_u32(sys::setsysGetHomeMenuSchemeModel)
    }

    /// Returns the memory usage rate flag.
    pub fn memory_usage_rate_flag(&self) -> crate::Result<bool> {
        get_bool(sys::setsysGetMemoryUsageRateFlag)
    }

    /// Returns the touch screen mode.
    pub fn touch_screen_mode(&self) -> crate::Result<sys::SetSysTouchScreenMode> {
        get_struct(sys::setsysGetTouchScreenMode)
    }

    /// Sets the touch screen mode.
    pub fn set_touch_screen_mode(&self, mode: sys::SetSysTouchScreenMode) -> crate::Result<()> {
        let res = unsafe { sys::setsysSetTouchScreenMode(mode) };
        crate::result::check(res)
    }

    /// Returns the field testing flag.
    pub fn field_testing_flag(&self) -> crate::Result<bool> {
        get_bool(sys::setsysGetFieldTestingFlag)
    }

    /// Sets the field testing flag.
    pub fn set_field_testing_flag(&self, flag: bool) -> crate::Result<()> {
        set_bool(sys::setsysSetFieldTestingFlag, flag)
    }
}

impl Drop for SetSys {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `setsys` service.
        unsafe {
            sys::setsysExit();
        }
        SETSYS_OPEN.release();
    }
}

/// Exit setcal.
///
/// Calls `setcalExit`.
pub fn setcal_exit() {
    unsafe { sys::setcalExit() };
}

/// Gets the `SetCalAccelerometerOffset`.
///
/// Calls `setcalGetAccelerometerOffset`.
pub fn setcal_get_accelerometer_offset() -> crate::Result<sys::SetCalAccelerometerOffset> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out: sys::SetCalAccelerometerOffset = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::setcalGetAccelerometerOffset(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Gets the `SetCalAccelerometerScale`.
///
/// Calls `setcalGetAccelerometerScale`.
pub fn setcal_get_accelerometer_scale() -> crate::Result<sys::SetCalAccelerometerScale> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out: sys::SetCalAccelerometerScale = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::setcalGetAccelerometerScale(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Gets the `SetCalAmiiboEcdsaCertificate`.
///
/// Only available on 5.0.0+.
///
/// Calls `setcalGetAmiiboEcdsaCertificate`.
pub fn setcal_get_amiibo_ecdsa_certificate() -> crate::Result<sys::SetCalAmiiboEcdsaCertificate> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out: sys::SetCalAmiiboEcdsaCertificate = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::setcalGetAmiiboEcdsaCertificate(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Gets the `SetCalAmiiboEcqvBlsCertificate`.
///
/// Only available on 5.0.0+.
///
/// Calls `setcalGetAmiiboEcqvBlsCertificate`.
pub fn setcal_get_amiibo_ecqv_bls_certificate() -> crate::Result<sys::SetCalAmiiboEcqvBlsCertificate>
{
    // SAFETY: zero is a valid value for this plain struct.
    let mut out: sys::SetCalAmiiboEcqvBlsCertificate = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::setcalGetAmiiboEcqvBlsCertificate(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Gets the `SetCalAmiiboEcqvBlsKey`.
///
/// Only available on 5.0.0+.
///
/// Calls `setcalGetAmiiboEcqvBlsKey`.
pub fn setcal_get_amiibo_ecqv_bls_key() -> crate::Result<sys::SetCalAmiiboEcqvBlsKey> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out: sys::SetCalAmiiboEcqvBlsKey = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::setcalGetAmiiboEcqvBlsKey(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Gets the `SetCalAmiiboEcqvBlsRootCertificate`.
///
/// Only available on 5.0.0+.
///
/// Calls `setcalGetAmiiboEcqvBlsRootCertificate`.
pub fn setcal_get_amiibo_ecqv_bls_root_certificate()
-> crate::Result<sys::SetCalAmiiboEcqvBlsRootCertificate> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out: sys::SetCalAmiiboEcqvBlsRootCertificate = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::setcalGetAmiiboEcqvBlsRootCertificate(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Gets the `SetCalAmiiboEcqvCertificate`.
///
/// Only available on 5.0.0+.
///
/// Calls `setcalGetAmiiboEcqvCertificate`.
pub fn setcal_get_amiibo_ecqv_certificate() -> crate::Result<sys::SetCalAmiiboEcqvCertificate> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out: sys::SetCalAmiiboEcqvCertificate = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::setcalGetAmiiboEcqvCertificate(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Gets the `SetCalAmiiboKey`.
///
/// Only available on 5.0.0+.
///
/// Calls `setcalGetAmiiboKey`.
pub fn setcal_get_amiibo_key() -> crate::Result<sys::SetCalAmiiboKey> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out: sys::SetCalAmiiboKey = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::setcalGetAmiiboKey(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Gets the `SetCalAnalogStickFactoryCalibration`.
///
/// Only available on 8.1.1+.
///
/// Calls `setcalGetAnalogStickFactoryCalibrationL`.
pub fn setcal_get_analog_stick_factory_calibration_l()
-> crate::Result<sys::SetCalAnalogStickFactoryCalibration> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out: sys::SetCalAnalogStickFactoryCalibration = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::setcalGetAnalogStickFactoryCalibrationL(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Gets the `SetCalAnalogStickFactoryCalibration`.
///
/// Only available on 8.1.1+.
///
/// Calls `setcalGetAnalogStickFactoryCalibrationR`.
pub fn setcal_get_analog_stick_factory_calibration_r()
-> crate::Result<sys::SetCalAnalogStickFactoryCalibration> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out: sys::SetCalAnalogStickFactoryCalibration = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::setcalGetAnalogStickFactoryCalibrationR(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Gets the `SetCalAnalogStickModelParameter`.
///
/// Only available on 8.1.1+.
///
/// Calls `setcalGetAnalogStickModelParameterL`.
pub fn setcal_get_analog_stick_model_parameter_l()
-> crate::Result<sys::SetCalAnalogStickModelParameter> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out: sys::SetCalAnalogStickModelParameter = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::setcalGetAnalogStickModelParameterL(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Gets the `SetCalAnalogStickModelParameter`.
///
/// Only available on 8.1.1+.
///
/// Calls `setcalGetAnalogStickModelParameterR`.
pub fn setcal_get_analog_stick_model_parameter_r()
-> crate::Result<sys::SetCalAnalogStickModelParameter> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out: sys::SetCalAnalogStickModelParameter = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::setcalGetAnalogStickModelParameterR(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Gets the analog stick module type l.
///
/// Only available on 8.1.1+.
///
/// Calls `setcalGetAnalogStickModuleTypeL`.
pub fn setcal_get_analog_stick_module_type_l() -> crate::Result<u8> {
    let mut out_type: sys::u8_ = 0;
    let res = unsafe { sys::setcalGetAnalogStickModuleTypeL(&mut out_type) };
    crate::result::check(res)?;
    Ok(out_type)
}

/// Gets the analog stick module type r.
///
/// Only available on 8.1.1+.
///
/// Calls `setcalGetAnalogStickModuleTypeR`.
pub fn setcal_get_analog_stick_module_type_r() -> crate::Result<u8> {
    let mut out_type: sys::u8_ = 0;
    let res = unsafe { sys::setcalGetAnalogStickModuleTypeR(&mut out_type) };
    crate::result::check(res)?;
    Ok(out_type)
}

/// Gets the `SetBatteryLot`.
///
/// Calls `setcalGetBatteryLot`.
pub fn setcal_get_battery_lot() -> crate::Result<sys::SetBatteryLot> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out: sys::SetBatteryLot = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::setcalGetBatteryLot(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Gets the battery version.
///
/// Only available on 6.0.0+.
///
/// Calls `setcalGetBatteryVersion`.
pub fn setcal_get_battery_version() -> crate::Result<u8> {
    let mut out_version: sys::u8_ = 0;
    let res = unsafe { sys::setcalGetBatteryVersion(&mut out_version) };
    crate::result::check(res)?;
    Ok(out_version)
}

/// Gets the `SetCalBdAddress`.
///
/// Calls `setcalGetBdAddress`.
pub fn setcal_get_bd_address() -> crate::Result<sys::SetCalBdAddress> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out: sys::SetCalBdAddress = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::setcalGetBdAddress(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Gets the `SetCalConfigurationId1`.
///
/// Calls `setcalGetConfigurationId1`.
pub fn setcal_get_configuration_id1() -> crate::Result<sys::SetCalConfigurationId1> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out: sys::SetCalConfigurationId1 = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::setcalGetConfigurationId1(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Gets the `SetCalConsoleSixAxisSensorHorizontalOffset`.
///
/// Only available on 8.1.1+.
///
/// Calls `setcalGetConsoleSixAxisSensorHorizontalOffset`.
pub fn setcal_get_console_six_axis_sensor_horizontal_offset()
-> crate::Result<sys::SetCalConsoleSixAxisSensorHorizontalOffset> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out: sys::SetCalConsoleSixAxisSensorHorizontalOffset = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::setcalGetConsoleSixAxisSensorHorizontalOffset(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Gets the console six axis sensor module type.
///
/// Only available on 8.1.1+.
///
/// Calls `setcalGetConsoleSixAxisSensorModuleType`.
pub fn setcal_get_console_six_axis_sensor_module_type() -> crate::Result<u8> {
    let mut out_type: sys::u8_ = 0;
    let res = unsafe { sys::setcalGetConsoleSixAxisSensorModuleType(&mut out_type) };
    crate::result::check(res)?;
    Ok(out_type)
}

/// Gets the console six axis sensor mount type.
///
/// Only available on 10.0.0+.
///
/// Calls `setcalGetConsoleSixAxisSensorMountType`.
pub fn setcal_get_console_six_axis_sensor_mount_type() -> crate::Result<u8> {
    let mut out_type: sys::u8_ = 0;
    let res = unsafe { sys::setcalGetConsoleSixAxisSensorMountType(&mut out_type) };
    crate::result::check(res)?;
    Ok(out_type)
}

/// Gets the device id.
///
/// Only available on 10.0.0+.
///
/// Calls `setcalGetDeviceId`.
pub fn setcal_get_device_id() -> crate::Result<u64> {
    let mut out_device_id: sys::u64_ = 0;
    let res = unsafe { sys::setcalGetDeviceId(&mut out_device_id) };
    crate::result::check(res)?;
    Ok(out_device_id)
}

/// Gets the `SetCalEccB233DeviceCertificate`.
///
/// Calls `setcalGetEciDeviceCertificate`.
pub fn setcal_get_eci_device_certificate() -> crate::Result<sys::SetCalEccB233DeviceCertificate> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out: sys::SetCalEccB233DeviceCertificate = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::setcalGetEciDeviceCertificate(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Gets the `SetCalRsa2048DeviceCertificate`.
///
/// Only available on 5.0.0+.
///
/// Calls `setcalGetEciDeviceCertificate2`.
pub fn setcal_get_eci_device_certificate2() -> crate::Result<sys::SetCalRsa2048DeviceCertificate> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out: sys::SetCalRsa2048DeviceCertificate = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::setcalGetEciDeviceCertificate2(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Gets the `SetCalEccB233DeviceKey`.
///
/// Calls `setcalGetEciDeviceKey`.
pub fn setcal_get_eci_device_key() -> crate::Result<sys::SetCalEccB233DeviceKey> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out: sys::SetCalEccB233DeviceKey = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::setcalGetEciDeviceKey(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Gets the `SetCalRsa2048DeviceKey`.
///
/// Only available on 5.0.0+.
///
/// Calls `setcalGetEciDeviceKey2`.
pub fn setcal_get_eci_device_key2() -> crate::Result<sys::SetCalRsa2048DeviceKey> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out: sys::SetCalRsa2048DeviceKey = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::setcalGetEciDeviceKey2(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Gets the `SetCalRsa2048DeviceCertificate`.
///
/// Calls `setcalGetEticketDeviceCertificate`.
pub fn setcal_get_eticket_device_certificate() -> crate::Result<sys::SetCalRsa2048DeviceCertificate>
{
    // SAFETY: zero is a valid value for this plain struct.
    let mut out: sys::SetCalRsa2048DeviceCertificate = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::setcalGetEticketDeviceCertificate(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Gets the `SetCalRsa2048DeviceKey`.
///
/// Calls `setcalGetEticketDeviceKey`.
pub fn setcal_get_eticket_device_key() -> crate::Result<sys::SetCalRsa2048DeviceKey> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out: sys::SetCalRsa2048DeviceKey = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::setcalGetEticketDeviceKey(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Gets the `SetCalGameCardCertificate`.
///
/// Calls `setcalGetGameCardCertificate`.
pub fn setcal_get_game_card_certificate() -> crate::Result<sys::SetCalGameCardCertificate> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out: sys::SetCalGameCardCertificate = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::setcalGetGameCardCertificate(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Gets the `SetCalGameCardKey`.
///
/// Calls `setcalGetGameCardKey`.
pub fn setcal_get_game_card_key() -> crate::Result<sys::SetCalGameCardKey> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out: sys::SetCalGameCardKey = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::setcalGetGameCardKey(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Gets the `SetCalGyroscopeOffset`.
///
/// Calls `setcalGetGyroscopeOffset`.
pub fn setcal_get_gyroscope_offset() -> crate::Result<sys::SetCalGyroscopeOffset> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out: sys::SetCalGyroscopeOffset = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::setcalGetGyroscopeOffset(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Gets the `SetCalGyroscopeScale`.
///
/// Calls `setcalGetGyroscopeScale`.
pub fn setcal_get_gyroscope_scale() -> crate::Result<sys::SetCalGyroscopeScale> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out: sys::SetCalGyroscopeScale = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::setcalGetGyroscopeScale(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Gets the lcd vendor id.
///
/// Only available on 4.0.0+.
///
/// Calls `setcalGetLcdVendorId`.
pub fn setcal_get_lcd_vendor_id() -> crate::Result<u32> {
    let mut out_vendor_id: sys::u32_ = 0;
    let res = unsafe { sys::setcalGetLcdVendorId(&mut out_vendor_id) };
    crate::result::check(res)?;
    Ok(out_vendor_id)
}

/// Gets the `SetCalSerialNumber`.
///
/// Calls `setcalGetSerialNumber`.
pub fn setcal_get_serial_number() -> crate::Result<sys::SetCalSerialNumber> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out: sys::SetCalSerialNumber = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::setcalGetSerialNumber(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Gets the Service object for the actual setcal service session.
///
/// Calls `setcalGetServiceSession`.
pub fn setcal_get_service_session() -> *mut sys::Service {
    unsafe { sys::setcalGetServiceSession() }
}

/// Gets the `SetCalSpeakerParameter`.
///
/// Calls `setcalGetSpeakerParameter`.
pub fn setcal_get_speaker_parameter() -> crate::Result<sys::SetCalSpeakerParameter> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out: sys::SetCalSpeakerParameter = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::setcalGetSpeakerParameter(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Gets the `SetCalSslCertificate`.
///
/// Calls `setcalGetSslCertificate`.
pub fn setcal_get_ssl_certificate() -> crate::Result<sys::SetCalSslCertificate> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out: sys::SetCalSslCertificate = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::setcalGetSslCertificate(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Gets the `SetCalSslKey`.
///
/// Calls `setcalGetSslKey`.
pub fn setcal_get_ssl_key() -> crate::Result<sys::SetCalSslKey> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out: sys::SetCalSslKey = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::setcalGetSslKey(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Gets the usb type c power source circuit version.
///
/// Only available on 5.0.0+.
///
/// Calls `setcalGetUsbTypeCPowerSourceCircuitVersion`.
pub fn setcal_get_usb_type_c_power_source_circuit_version() -> crate::Result<u8> {
    let mut out_version: sys::u8_ = 0;
    let res = unsafe { sys::setcalGetUsbTypeCPowerSourceCircuitVersion(&mut out_version) };
    crate::result::check(res)?;
    Ok(out_version)
}

/// Gets the wireless lan country code count.
///
/// Calls `setcalGetWirelessLanCountryCodeCount`.
pub fn setcal_get_wireless_lan_country_code_count() -> crate::Result<i32> {
    let mut out_count: sys::s32 = 0;
    let res = unsafe { sys::setcalGetWirelessLanCountryCodeCount(&mut out_count) };
    crate::result::check(res)?;
    Ok(out_count)
}

/// Gets the wireless lan country codes.
///
/// Calls `setcalGetWirelessLanCountryCodes`.
pub fn setcal_get_wireless_lan_country_codes(
    codes: &mut [sys::SetCalCountryCode],
) -> crate::Result<usize> {
    let mut total: sys::s32 = 0;
    // SAFETY: the count passed to libnx is the length of the slice it is paired with.
    let res = unsafe {
        sys::setcalGetWirelessLanCountryCodes(
            &mut total,
            codes.as_mut_ptr(),
            crate::slice_len(codes),
        )
    };
    crate::result::check(res)?;
    Ok(total as usize)
}

/// Gets the `SetCalMacAddress`.
///
/// Calls `setcalGetWirelessLanMacAddress`.
pub fn setcal_get_wireless_lan_mac_address() -> crate::Result<sys::SetCalMacAddress> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out: sys::SetCalMacAddress = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::setcalGetWirelessLanMacAddress(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Initialize setcal.
///
/// Calls `setcalInitialize`.
pub fn setcal_initialize() -> crate::Result<()> {
    let res = unsafe { sys::setcalInitialize() };
    crate::result::check(res)
}

/// `SetInitialSystemAppletProgramId`.
///
/// Calls `setcalSetInitialSystemAppletProgramId`.
pub fn setcal_set_initial_system_applet_program_id(program_id: sys::u64_) -> crate::Result<()> {
    let res = unsafe { sys::setcalSetInitialSystemAppletProgramId(program_id) };
    crate::result::check(res)
}

/// `SetOverlayDispProgramId`.
///
/// Calls `setcalSetOverlayDispProgramId`.
pub fn setcal_set_overlay_disp_program_id(program_id: sys::u64_) -> crate::Result<()> {
    let res = unsafe { sys::setcalSetOverlayDispProgramId(program_id) };
    crate::result::check(res)
}

impl Set {
    /// Gets the Service object for the actual set service session.
    ///
    /// Calls `setGetServiceSession`.
    pub fn service_session(&self) -> *mut sys::Service {
        unsafe { sys::setGetServiceSession() }
    }
}

impl SetSys {
    /// Gets an event that settings will signal on flag change.
    ///
    /// Calls `setsysAcquireFatalDirtyFlagEventHandle`.
    pub fn acquire_fatal_dirty_flag_event_handle(&self) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::setsysAcquireFatalDirtyFlagEventHandle(&mut out_event) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out_event) })
    }

    /// Gets an event that settings will signal on flag change.
    ///
    /// Calls `setsysAcquireTelemetryDirtyFlagEventHandle`.
    pub fn acquire_telemetry_dirty_flag_event_handle(&self) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::setsysAcquireTelemetryDirtyFlagEventHandle(&mut out_event) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out_event) })
    }

    /// Gets the account notification settings.
    ///
    /// Calls `setsysGetAccountNotificationSettings`.
    pub fn account_notification_settings(
        &self,
        settings: &mut [sys::SetSysAccountNotificationSettings],
    ) -> crate::Result<usize> {
        let mut total: sys::s32 = 0;
        // SAFETY: the count passed to libnx is the length of the slice it is paired with.
        let res = unsafe {
            sys::setsysGetAccountNotificationSettings(
                &mut total,
                settings.as_mut_ptr(),
                crate::slice_len(settings),
            )
        };
        crate::result::check(res)?;
        Ok(total as usize)
    }

    /// Gets the account online storage settings.
    ///
    /// Only available on 6.0.0+.
    ///
    /// Calls `setsysGetAccountOnlineStorageSettings`.
    pub fn account_online_storage_settings(
        &self,
        settings: &mut [sys::SetSysAccountOnlineStorageSettings],
    ) -> crate::Result<usize> {
        let mut total: sys::s32 = 0;
        // SAFETY: the count passed to libnx is the length of the slice it is paired with.
        let res = unsafe {
            sys::setsysGetAccountOnlineStorageSettings(
                &mut total,
                settings.as_mut_ptr(),
                crate::slice_len(settings),
            )
        };
        crate::result::check(res)?;
        Ok(total as usize)
    }

    /// Gets the allowed ssl hosts.
    ///
    /// Only available on 4.0.0+.
    ///
    /// Calls `setsysGetAllowedSslHosts`.
    pub fn allowed_ssl_hosts(
        &self,
        out: &mut [sys::SetSysAllowedSslHosts],
    ) -> crate::Result<usize> {
        let mut total: sys::s32 = 0;
        // SAFETY: the count passed to libnx is the length of the slice it is paired with.
        let res = unsafe {
            sys::setsysGetAllowedSslHosts(&mut total, out.as_mut_ptr(), crate::slice_len(out))
        };
        crate::result::check(res)?;
        Ok(total as usize)
    }

    /// Gets the analog stick user calibration l.
    ///
    /// Only available on 8.1.1+.
    ///
    /// Calls `setsysGetAnalogStickUserCalibrationL`.
    pub fn analog_stick_user_calibration_l(
        &self,
    ) -> crate::Result<sys::SetSysAnalogStickUserCalibration> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out: sys::SetSysAnalogStickUserCalibration = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::setsysGetAnalogStickUserCalibrationL(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the analog stick user calibration r.
    ///
    /// Only available on 8.1.1+.
    ///
    /// Calls `setsysGetAnalogStickUserCalibrationR`.
    pub fn analog_stick_user_calibration_r(
        &self,
    ) -> crate::Result<sys::SetSysAnalogStickUserCalibration> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out: sys::SetSysAnalogStickUserCalibration = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::setsysGetAnalogStickUserCalibrationR(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the ble pairing settings.
    ///
    /// Only available on 5.0.0+.
    ///
    /// Calls `setsysGetBlePairingSettings`.
    pub fn ble_pairing_settings(
        &self,
        settings: &mut [sys::SetSysBlePairingSettings],
    ) -> crate::Result<usize> {
        let mut total: sys::s32 = 0;
        // SAFETY: the count passed to libnx is the length of the slice it is paired with.
        let res = unsafe {
            sys::setsysGetBlePairingSettings(
                &mut total,
                settings.as_mut_ptr(),
                crate::slice_len(settings),
            )
        };
        crate::result::check(res)?;
        Ok(total as usize)
    }

    /// Gets the bluetooth devices settings.
    ///
    /// Calls `setsysGetBluetoothDevicesSettings`.
    pub fn bluetooth_devices_settings(
        &self,
        settings: &mut [sys::SetSysBluetoothDevicesSettings],
    ) -> crate::Result<usize> {
        let mut total: sys::s32 = 0;
        // SAFETY: the count passed to libnx is the length of the slice it is paired with.
        let res = unsafe {
            sys::setsysGetBluetoothDevicesSettings(
                &mut total,
                settings.as_mut_ptr(),
                crate::slice_len(settings),
            )
        };
        crate::result::check(res)?;
        Ok(total as usize)
    }

    /// Gets the button config registered settings.
    ///
    /// Only available on 10.0.0+.
    ///
    /// Calls `setsysGetButtonConfigRegisteredSettings`.
    pub fn button_config_registered_settings(
        &self,
        settings: &mut [sys::SetSysButtonConfigRegisteredSettings],
    ) -> crate::Result<usize> {
        let mut total: sys::s32 = 0;
        // SAFETY: the count passed to libnx is the length of the slice it is paired with.
        let res = unsafe {
            sys::setsysGetButtonConfigRegisteredSettings(
                &mut total,
                settings.as_mut_ptr(),
                crate::slice_len(settings),
            )
        };
        crate::result::check(res)?;
        Ok(total as usize)
    }

    /// Gets the button config registered settings embedded.
    ///
    /// Only available on 10.0.0+.
    ///
    /// Calls `setsysGetButtonConfigRegisteredSettingsEmbedded`.
    pub fn button_config_registered_settings_embedded(
        &self,
    ) -> crate::Result<sys::SetSysButtonConfigRegisteredSettings> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut settings: sys::SetSysButtonConfigRegisteredSettings =
            unsafe { core::mem::zeroed() };
        let res = unsafe { sys::setsysGetButtonConfigRegisteredSettingsEmbedded(&mut settings) };
        crate::result::check(res)?;
        Ok(settings)
    }

    /// Gets the button config settings embedded.
    ///
    /// Only available on 10.0.0+.
    ///
    /// Calls `setsysGetButtonConfigSettingsEmbedded`.
    pub fn button_config_settings_embedded(
        &self,
        settings: &mut [sys::SetSysButtonConfigSettings],
    ) -> crate::Result<usize> {
        let mut total: sys::s32 = 0;
        // SAFETY: the count passed to libnx is the length of the slice it is paired with.
        let res = unsafe {
            sys::setsysGetButtonConfigSettingsEmbedded(
                &mut total,
                settings.as_mut_ptr(),
                crate::slice_len(settings),
            )
        };
        crate::result::check(res)?;
        Ok(total as usize)
    }

    /// Gets the button config settings full.
    ///
    /// Only available on 10.0.0+.
    ///
    /// Calls `setsysGetButtonConfigSettingsFull`.
    pub fn button_config_settings_full(
        &self,
        settings: &mut [sys::SetSysButtonConfigSettings],
    ) -> crate::Result<usize> {
        let mut total: sys::s32 = 0;
        // SAFETY: the count passed to libnx is the length of the slice it is paired with.
        let res = unsafe {
            sys::setsysGetButtonConfigSettingsFull(
                &mut total,
                settings.as_mut_ptr(),
                crate::slice_len(settings),
            )
        };
        crate::result::check(res)?;
        Ok(total as usize)
    }

    /// Gets the button config settings left.
    ///
    /// Only available on 10.0.0+.
    ///
    /// Calls `setsysGetButtonConfigSettingsLeft`.
    pub fn button_config_settings_left(
        &self,
        settings: &mut [sys::SetSysButtonConfigSettings],
    ) -> crate::Result<usize> {
        let mut total: sys::s32 = 0;
        // SAFETY: the count passed to libnx is the length of the slice it is paired with.
        let res = unsafe {
            sys::setsysGetButtonConfigSettingsLeft(
                &mut total,
                settings.as_mut_ptr(),
                crate::slice_len(settings),
            )
        };
        crate::result::check(res)?;
        Ok(total as usize)
    }

    /// Gets the button config settings right.
    ///
    /// Only available on 10.0.0+.
    ///
    /// Calls `setsysGetButtonConfigSettingsRight`.
    pub fn button_config_settings_right(
        &self,
        settings: &mut [sys::SetSysButtonConfigSettings],
    ) -> crate::Result<usize> {
        let mut total: sys::s32 = 0;
        // SAFETY: the count passed to libnx is the length of the slice it is paired with.
        let res = unsafe {
            sys::setsysGetButtonConfigSettingsRight(
                &mut total,
                settings.as_mut_ptr(),
                crate::slice_len(settings),
            )
        };
        crate::result::check(res)?;
        Ok(total as usize)
    }

    /// Gets the chinese traditional input method.
    ///
    /// Only available on 7.0.0+.
    ///
    /// Calls `setsysGetChineseTraditionalInputMethod`.
    pub fn chinese_traditional_input_method(
        &self,
    ) -> crate::Result<sys::SetChineseTraditionalInputMethod> {
        let mut out: sys::SetChineseTraditionalInputMethod = 0;
        let res = unsafe { sys::setsysGetChineseTraditionalInputMethod(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the console six axis sensor acceleration gain.
    ///
    /// Only available on 4.0.0+.
    ///
    /// Calls `setsysGetConsoleSixAxisSensorAccelerationGain`.
    pub fn console_six_axis_sensor_acceleration_gain(
        &self,
    ) -> crate::Result<sys::SetSysConsoleSixAxisSensorAccelerationGain> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out: sys::SetSysConsoleSixAxisSensorAccelerationGain =
            unsafe { core::mem::zeroed() };
        let res = unsafe { sys::setsysGetConsoleSixAxisSensorAccelerationGain(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the console six axis sensor angular acceleration.
    ///
    /// Only available on 5.0.0+.
    ///
    /// Calls `setsysGetConsoleSixAxisSensorAngularAcceleration`.
    pub fn console_six_axis_sensor_angular_acceleration(
        &self,
    ) -> crate::Result<sys::SetSysConsoleSixAxisSensorAngularAcceleration> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out: sys::SetSysConsoleSixAxisSensorAngularAcceleration =
            unsafe { core::mem::zeroed() };
        let res = unsafe { sys::setsysGetConsoleSixAxisSensorAngularAcceleration(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the console six axis sensor angular velocity gain.
    ///
    /// Only available on 4.0.0+.
    ///
    /// Calls `setsysGetConsoleSixAxisSensorAngularVelocityGain`.
    pub fn console_six_axis_sensor_angular_velocity_gain(
        &self,
    ) -> crate::Result<sys::SetSysConsoleSixAxisSensorAngularVelocityGain> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out: sys::SetSysConsoleSixAxisSensorAngularVelocityGain =
            unsafe { core::mem::zeroed() };
        let res = unsafe { sys::setsysGetConsoleSixAxisSensorAngularVelocityGain(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the console six axis sensor angular velocity time bias.
    ///
    /// Only available on 5.0.0+.
    ///
    /// Calls `setsysGetConsoleSixAxisSensorAngularVelocityTimeBias`.
    pub fn console_six_axis_sensor_angular_velocity_time_bias(
        &self,
    ) -> crate::Result<sys::SetSysConsoleSixAxisSensorAngularVelocityTimeBias> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out: sys::SetSysConsoleSixAxisSensorAngularVelocityTimeBias =
            unsafe { core::mem::zeroed() };
        let res = unsafe { sys::setsysGetConsoleSixAxisSensorAngularVelocityTimeBias(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the device time zone location updated time.
    ///
    /// Only available on 5.0.0+.
    ///
    /// Calls `setsysGetDeviceTimeZoneLocationUpdatedTime`.
    pub fn device_time_zone_location_updated_time(
        &self,
    ) -> crate::Result<sys::TimeSteadyClockTimePoint> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out: sys::TimeSteadyClockTimePoint = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::setsysGetDeviceTimeZoneLocationUpdatedTime(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the error report share permission.
    ///
    /// Only available on 4.0.0+.
    ///
    /// Calls `setsysGetErrorReportSharePermission`.
    pub fn error_report_share_permission(
        &self,
    ) -> crate::Result<sys::SetSysErrorReportSharePermission> {
        let mut out: sys::SetSysErrorReportSharePermission = 0;
        let res = unsafe { sys::setsysGetErrorReportSharePermission(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the eula versions.
    ///
    /// Calls `setsysGetEulaVersions`.
    pub fn eula_versions(&self, versions: &mut [sys::SetSysEulaVersion]) -> crate::Result<usize> {
        let mut total: sys::s32 = 0;
        // SAFETY: the count passed to libnx is the length of the slice it is paired with.
        let res = unsafe {
            sys::setsysGetEulaVersions(
                &mut total,
                versions.as_mut_ptr(),
                crate::slice_len(versions),
            )
        };
        crate::result::check(res)?;
        Ok(total as usize)
    }

    /// Gets the `SetSysHomeMenuScheme`.
    ///
    /// Only available on 8.1.1+.
    ///
    /// Calls `setsysGetHomeMenuScheme`.
    pub fn home_menu_scheme(&self) -> crate::Result<sys::SetSysHomeMenuScheme> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out: sys::SetSysHomeMenuScheme = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::setsysGetHomeMenuScheme(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the host fs mount point.
    ///
    /// Only available on 4.0.0+.
    ///
    /// Calls `setsysGetHostFsMountPoint`.
    pub fn host_fs_mount_point(&self) -> crate::Result<sys::SetSysHostFsMountPoint> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out: sys::SetSysHostFsMountPoint = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::setsysGetHostFsMountPoint(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the network settings.
    ///
    /// Calls `setsysGetNetworkSettings`.
    pub fn network_settings(
        &self,
        settings: &mut [sys::SetSysNetworkSettings],
    ) -> crate::Result<usize> {
        let mut total: sys::s32 = 0;
        // SAFETY: the count passed to libnx is the length of the slice it is paired with.
        let res = unsafe {
            sys::setsysGetNetworkSettings(
                &mut total,
                settings.as_mut_ptr(),
                crate::slice_len(settings),
            )
        };
        crate::result::check(res)?;
        Ok(total as usize)
    }

    /// Gets the nx controller settings.
    ///
    /// Calls `setsysGetNxControllerSettings`.
    pub fn nx_controller_settings(
        &self,
        settings: &mut [sys::SetSysNxControllerLegacySettings],
    ) -> crate::Result<usize> {
        let mut total: sys::s32 = 0;
        // SAFETY: the count passed to libnx is the length of the slice it is paired with.
        let res = unsafe {
            sys::setsysGetNxControllerSettings(
                &mut total,
                settings.as_mut_ptr(),
                crate::slice_len(settings),
            )
        };
        crate::result::check(res)?;
        Ok(total as usize)
    }

    /// Gets the nx controller settings ex.
    ///
    /// Calls `setsysGetNxControllerSettingsEx`.
    pub fn nx_controller_settings_ex(
        &self,
        settings: &mut [sys::SetSysNxControllerSettings],
    ) -> crate::Result<usize> {
        let mut total: sys::s32 = 0;
        // SAFETY: the count passed to libnx is the length of the slice it is paired with.
        let res = unsafe {
            sys::setsysGetNxControllerSettingsEx(
                &mut total,
                settings.as_mut_ptr(),
                crate::slice_len(settings),
            )
        };
        crate::result::check(res)?;
        Ok(total as usize)
    }

    /// Gets the ptm battery version.
    ///
    /// Only available on 6.0.0+.
    ///
    /// Calls `setsysGetPtmBatteryVersion`.
    pub fn ptm_battery_version(&self) -> crate::Result<u8> {
        let mut out: sys::u8_ = 0;
        let res = unsafe { sys::setsysGetPtmBatteryVersion(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the ptm cycle count reliability.
    ///
    /// Only available on 7.0.0+.
    ///
    /// Calls `setsysGetPtmCycleCountReliability`.
    pub fn ptm_cycle_count_reliability(
        &self,
    ) -> crate::Result<sys::SetSysPtmCycleCountReliability> {
        let mut out: sys::SetSysPtmCycleCountReliability = 0;
        let res = unsafe { sys::setsysGetPtmCycleCountReliability(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the rebootless system update version.
    ///
    /// Only available on 5.0.0+.
    ///
    /// Calls `setsysGetRebootlessSystemUpdateVersion`.
    pub fn rebootless_system_update_version(
        &self,
    ) -> crate::Result<sys::SetSysRebootlessSystemUpdateVersion> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out: sys::SetSysRebootlessSystemUpdateVersion = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::setsysGetRebootlessSystemUpdateVersion(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the service discovery control settings.
    ///
    /// Only available on 4.0.0+.
    ///
    /// Calls `setsysGetServiceDiscoveryControlSettings`.
    pub fn service_discovery_control_settings(
        &self,
    ) -> crate::Result<sys::SetSysServiceDiscoveryControlSettings> {
        let mut out: sys::SetSysServiceDiscoveryControlSettings = 0;
        let res = unsafe { sys::setsysGetServiceDiscoveryControlSettings(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the Service object for the actual setsys service session.
    ///
    /// Calls `setsysGetServiceSession`.
    pub fn service_session(&self) -> *mut sys::Service {
        unsafe { sys::setsysGetServiceSession() }
    }

    /// Gets a settings item value into `value_out` and returns the copied size.
    pub fn settings_item_value(
        &self,
        name: &core::ffi::CStr,
        item_key: &core::ffi::CStr,
        value_out: &mut [u8],
    ) -> crate::Result<u64> {
        let mut size_out = 0u64;
        let res = unsafe {
            sys::setsysGetSettingsItemValue(
                name.as_ptr(),
                item_key.as_ptr(),
                value_out.as_mut_ptr().cast(),
                value_out.len(),
                &mut size_out,
            )
        };
        crate::result::check(res)?;
        Ok(size_out)
    }

    /// Gets the size of a settings item value.
    ///
    /// Calls `setsysGetSettingsItemValueSize`.
    pub fn settings_item_value_size(
        &self,
        name: &core::ffi::CStr,
        item_key: &core::ffi::CStr,
    ) -> crate::Result<u64> {
        let mut size_out: sys::u64_ = 0;
        let res = unsafe {
            sys::setsysGetSettingsItemValueSize(name.as_ptr(), item_key.as_ptr(), &mut size_out)
        };
        crate::result::check(res)?;
        Ok(size_out)
    }

    /// Returns Terra platform type flag.
    ///
    /// Only available on 8.0.0+.
    ///
    /// Calls `setsysGetT`.
    pub fn t(&self) -> crate::Result<bool> {
        let mut out: bool = false;
        let res = unsafe { sys::setsysGetT(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the theme id.
    ///
    /// Only available on 7.0.0+.
    ///
    /// Calls `setsysGetThemeId`.
    pub fn theme_id(&self, type_: sys::s32) -> crate::Result<sys::SetSysThemeId> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out: sys::SetSysThemeId = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::setsysGetThemeId(type_, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the theme key.
    ///
    /// Only available on 7.0.0+.
    ///
    /// Calls `setsysGetThemeKey`.
    pub fn theme_key(&self) -> crate::Result<sys::FsArchiveMacKey> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out: sys::FsArchiveMacKey = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::setsysGetThemeKey(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the theme settings.
    ///
    /// Only available on 7.0.0+.
    ///
    /// Calls `setsysGetThemeSettings`.
    pub fn theme_settings(&self) -> crate::Result<sys::SetSysThemeSettings> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out: sys::SetSysThemeSettings = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::setsysGetThemeSettings(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the user system clock automatic correction updated time.
    ///
    /// Only available on 6.0.0+.
    ///
    /// Calls `setsysGetUserSystemClockAutomaticCorrectionUpdatedTime`.
    pub fn user_system_clock_automatic_correction_updated_time(
        &self,
    ) -> crate::Result<sys::TimeSteadyClockTimePoint> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out: sys::TimeSteadyClockTimePoint = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::setsysGetUserSystemClockAutomaticCorrectionUpdatedTime(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the wireless certification file into `buffer` and returns the
    /// written size.
    pub fn wireless_certification_file(&self, buffer: &mut [u8]) -> crate::Result<u64> {
        let mut out_size = 0u64;
        let res = unsafe {
            sys::setsysGetWirelessCertificationFile(
                buffer.as_mut_ptr().cast(),
                buffer.len(),
                &mut out_size,
            )
        };
        crate::result::check(res)?;
        Ok(out_size)
    }

    /// Gets the wireless certification file size.
    ///
    /// Calls `setsysGetWirelessCertificationFileSize`.
    pub fn wireless_certification_file_size(&self) -> crate::Result<u64> {
        let mut out_size: sys::u64_ = 0;
        let res = unsafe { sys::setsysGetWirelessCertificationFileSize(&mut out_size) };
        crate::result::check(res)?;
        Ok(out_size)
    }

    /// Returns whether it needs to update headphone volume.
    ///
    /// Only available on 3.0.0-14.1.2.
    ///
    /// Calls `setsysNeedsToUpdateHeadphoneVolume`.
    pub fn needs_to_update_headphone_volume(&self, flag: bool) -> crate::Result<(u8, u8, u8)> {
        let mut a0: sys::u8_ = 0;
        let mut a1: sys::u8_ = 0;
        let mut a2: sys::u8_ = 0;
        let res =
            unsafe { sys::setsysNeedsToUpdateHeadphoneVolume(&mut a0, &mut a1, &mut a2, flag) };
        crate::result::check(res)?;
        Ok((a0, a1, a2))
    }

    /// `SetAccountNotificationSettings`.
    ///
    /// Calls `setsysSetAccountNotificationSettings`.
    pub fn set_account_notification_settings(
        &self,
        settings: &[sys::SetSysAccountNotificationSettings],
    ) -> crate::Result<()> {
        // SAFETY: the count passed to libnx is the length of the slice it is paired with.
        let res = unsafe {
            sys::setsysSetAccountNotificationSettings(settings.as_ptr(), crate::slice_len(settings))
        };
        crate::result::check(res)
    }

    /// `SetAccountOnlineStorageSettings`.
    ///
    /// Only available on 6.0.0+.
    ///
    /// Calls `setsysSetAccountOnlineStorageSettings`.
    pub fn set_account_online_storage_settings(
        &self,
        settings: &[sys::SetSysAccountOnlineStorageSettings],
    ) -> crate::Result<()> {
        // SAFETY: the count passed to libnx is the length of the slice it is paired with.
        let res = unsafe {
            sys::setsysSetAccountOnlineStorageSettings(
                settings.as_ptr(),
                crate::slice_len(settings),
            )
        };
        crate::result::check(res)
    }

    /// `SetAnalogStickUserCalibrationL`.
    ///
    /// Only available on 8.1.1+.
    ///
    /// Calls `setsysSetAnalogStickUserCalibrationL`.
    pub fn set_analog_stick_user_calibration_l(
        &self,
        calibration: &sys::SetSysAnalogStickUserCalibration,
    ) -> crate::Result<()> {
        let res = unsafe { sys::setsysSetAnalogStickUserCalibrationL(calibration) };
        crate::result::check(res)
    }

    /// `SetAnalogStickUserCalibrationR`.
    ///
    /// Only available on 8.1.1+.
    ///
    /// Calls `setsysSetAnalogStickUserCalibrationR`.
    pub fn set_analog_stick_user_calibration_r(
        &self,
        calibration: &sys::SetSysAnalogStickUserCalibration,
    ) -> crate::Result<()> {
        let res = unsafe { sys::setsysSetAnalogStickUserCalibrationR(calibration) };
        crate::result::check(res)
    }

    /// `SetBlePairingSettings`.
    ///
    /// Only available on 5.0.0+.
    ///
    /// Calls `setsysSetBlePairingSettings`.
    pub fn set_ble_pairing_settings(
        &self,
        settings: &[sys::SetSysBlePairingSettings],
    ) -> crate::Result<()> {
        // SAFETY: the count passed to libnx is the length of the slice it is paired with.
        let res = unsafe {
            sys::setsysSetBlePairingSettings(settings.as_ptr(), crate::slice_len(settings))
        };
        crate::result::check(res)
    }

    /// `SetBluetoothDevicesSettings`.
    ///
    /// Calls `setsysSetBluetoothDevicesSettings`.
    pub fn set_bluetooth_devices_settings(
        &self,
        settings: &[sys::SetSysBluetoothDevicesSettings],
    ) -> crate::Result<()> {
        // SAFETY: the count passed to libnx is the length of the slice it is paired with.
        let res = unsafe {
            sys::setsysSetBluetoothDevicesSettings(settings.as_ptr(), crate::slice_len(settings))
        };
        crate::result::check(res)
    }

    /// `SetButtonConfigRegisteredSettings`.
    ///
    /// Only available on 10.0.0+.
    ///
    /// Calls `setsysSetButtonConfigRegisteredSettings`.
    pub fn set_button_config_registered_settings(
        &self,
        settings: &[sys::SetSysButtonConfigRegisteredSettings],
    ) -> crate::Result<()> {
        // SAFETY: the count passed to libnx is the length of the slice it is paired with.
        let res = unsafe {
            sys::setsysSetButtonConfigRegisteredSettings(
                settings.as_ptr(),
                crate::slice_len(settings),
            )
        };
        crate::result::check(res)
    }

    /// `SetButtonConfigRegisteredSettingsEmbedded`.
    ///
    /// Only available on 10.0.0+.
    ///
    /// Calls `setsysSetButtonConfigRegisteredSettingsEmbedded`.
    pub fn set_button_config_registered_settings_embedded(
        &self,
        settings: &sys::SetSysButtonConfigRegisteredSettings,
    ) -> crate::Result<()> {
        let res = unsafe { sys::setsysSetButtonConfigRegisteredSettingsEmbedded(settings) };
        crate::result::check(res)
    }

    /// `SetButtonConfigSettingsEmbedded`.
    ///
    /// Only available on 10.0.0+.
    ///
    /// Calls `setsysSetButtonConfigSettingsEmbedded`.
    pub fn set_button_config_settings_embedded(
        &self,
        settings: &[sys::SetSysButtonConfigSettings],
    ) -> crate::Result<()> {
        // SAFETY: the count passed to libnx is the length of the slice it is paired with.
        let res = unsafe {
            sys::setsysSetButtonConfigSettingsEmbedded(
                settings.as_ptr(),
                crate::slice_len(settings),
            )
        };
        crate::result::check(res)
    }

    /// `SetButtonConfigSettingsFull`.
    ///
    /// Only available on 10.0.0+.
    ///
    /// Calls `setsysSetButtonConfigSettingsFull`.
    pub fn set_button_config_settings_full(
        &self,
        settings: &[sys::SetSysButtonConfigSettings],
    ) -> crate::Result<()> {
        // SAFETY: the count passed to libnx is the length of the slice it is paired with.
        let res = unsafe {
            sys::setsysSetButtonConfigSettingsFull(settings.as_ptr(), crate::slice_len(settings))
        };
        crate::result::check(res)
    }

    /// `SetButtonConfigSettingsLeft`.
    ///
    /// Only available on 10.0.0+.
    ///
    /// Calls `setsysSetButtonConfigSettingsLeft`.
    pub fn set_button_config_settings_left(
        &self,
        settings: &[sys::SetSysButtonConfigSettings],
    ) -> crate::Result<()> {
        // SAFETY: the count passed to libnx is the length of the slice it is paired with.
        let res = unsafe {
            sys::setsysSetButtonConfigSettingsLeft(settings.as_ptr(), crate::slice_len(settings))
        };
        crate::result::check(res)
    }

    /// `SetButtonConfigSettingsRight`.
    ///
    /// Only available on 10.0.0+.
    ///
    /// Calls `setsysSetButtonConfigSettingsRight`.
    pub fn set_button_config_settings_right(
        &self,
        settings: &[sys::SetSysButtonConfigSettings],
    ) -> crate::Result<()> {
        // SAFETY: the count passed to libnx is the length of the slice it is paired with.
        let res = unsafe {
            sys::setsysSetButtonConfigSettingsRight(settings.as_ptr(), crate::slice_len(settings))
        };
        crate::result::check(res)
    }

    /// `SetChineseTraditionalInputMethod`.
    ///
    /// Only available on 7.0.0+.
    ///
    /// Calls `setsysSetChineseTraditionalInputMethod`.
    pub fn set_chinese_traditional_input_method(
        &self,
        method: sys::SetChineseTraditionalInputMethod,
    ) -> crate::Result<()> {
        let res = unsafe { sys::setsysSetChineseTraditionalInputMethod(method) };
        crate::result::check(res)
    }

    /// `SetConsoleSixAxisSensorAccelerationGain`.
    ///
    /// Only available on 4.0.0+.
    ///
    /// Calls `setsysSetConsoleSixAxisSensorAccelerationGain`.
    pub fn set_console_six_axis_sensor_acceleration_gain(
        &self,
        gain: &sys::SetSysConsoleSixAxisSensorAccelerationGain,
    ) -> crate::Result<()> {
        let res = unsafe { sys::setsysSetConsoleSixAxisSensorAccelerationGain(gain) };
        crate::result::check(res)
    }

    /// `SetConsoleSixAxisSensorAngularAcceleration`.
    ///
    /// Only available on 5.0.0+.
    ///
    /// Calls `setsysSetConsoleSixAxisSensorAngularAcceleration`.
    pub fn set_console_six_axis_sensor_angular_acceleration(
        &self,
        acceleration: &sys::SetSysConsoleSixAxisSensorAngularAcceleration,
    ) -> crate::Result<()> {
        let res = unsafe { sys::setsysSetConsoleSixAxisSensorAngularAcceleration(acceleration) };
        crate::result::check(res)
    }

    /// `SetConsoleSixAxisSensorAngularVelocityGain`.
    ///
    /// Only available on 4.0.0+.
    ///
    /// Calls `setsysSetConsoleSixAxisSensorAngularVelocityGain`.
    pub fn set_console_six_axis_sensor_angular_velocity_gain(
        &self,
        gain: &sys::SetSysConsoleSixAxisSensorAngularVelocityGain,
    ) -> crate::Result<()> {
        let res = unsafe { sys::setsysSetConsoleSixAxisSensorAngularVelocityGain(gain) };
        crate::result::check(res)
    }

    /// `SetConsoleSixAxisSensorAngularVelocityTimeBias`.
    ///
    /// Only available on 5.0.0+.
    ///
    /// Calls `setsysSetConsoleSixAxisSensorAngularVelocityTimeBias`.
    pub fn set_console_six_axis_sensor_angular_velocity_time_bias(
        &self,
        bias: &sys::SetSysConsoleSixAxisSensorAngularVelocityTimeBias,
    ) -> crate::Result<()> {
        let res = unsafe { sys::setsysSetConsoleSixAxisSensorAngularVelocityTimeBias(bias) };
        crate::result::check(res)
    }

    /// `SetDeviceTimeZoneLocationUpdatedTime`.
    ///
    /// Only available on 5.0.0+.
    ///
    /// Calls `setsysSetDeviceTimeZoneLocationUpdatedTime`.
    pub fn set_device_time_zone_location_updated_time(
        &self,
        time_point: &sys::TimeSteadyClockTimePoint,
    ) -> crate::Result<()> {
        let res = unsafe { sys::setsysSetDeviceTimeZoneLocationUpdatedTime(time_point) };
        crate::result::check(res)
    }

    /// `SetErrorReportSharePermission`.
    ///
    /// Only available on 4.0.0+.
    ///
    /// Calls `setsysSetErrorReportSharePermission`.
    pub fn set_error_report_share_permission(
        &self,
        permission: sys::SetSysErrorReportSharePermission,
    ) -> crate::Result<()> {
        let res = unsafe { sys::setsysSetErrorReportSharePermission(permission) };
        crate::result::check(res)
    }

    /// `SetEulaVersions`.
    ///
    /// Calls `setsysSetEulaVersions`.
    pub fn set_eula_versions(&self, versions: &[sys::SetSysEulaVersion]) -> crate::Result<()> {
        // SAFETY: the count passed to libnx is the length of the slice it is paired with.
        let res =
            unsafe { sys::setsysSetEulaVersions(versions.as_ptr(), crate::slice_len(versions)) };
        crate::result::check(res)
    }

    /// `SetNetworkSettings`.
    ///
    /// Calls `setsysSetNetworkSettings`.
    pub fn set_network_settings(
        &self,
        settings: &[sys::SetSysNetworkSettings],
    ) -> crate::Result<()> {
        // SAFETY: the count passed to libnx is the length of the slice it is paired with.
        let res =
            unsafe { sys::setsysSetNetworkSettings(settings.as_ptr(), crate::slice_len(settings)) };
        crate::result::check(res)
    }

    /// `SetNxControllerSettings`.
    ///
    /// Calls `setsysSetNxControllerSettings`.
    pub fn set_nx_controller_settings(
        &self,
        settings: &[sys::SetSysNxControllerLegacySettings],
    ) -> crate::Result<()> {
        // SAFETY: the count passed to libnx is the length of the slice it is paired with.
        let res = unsafe {
            sys::setsysSetNxControllerSettings(settings.as_ptr(), crate::slice_len(settings))
        };
        crate::result::check(res)
    }

    /// `SetNxControllerSettingsEx`.
    ///
    /// Calls `setsysSetNxControllerSettingsEx`.
    pub fn set_nx_controller_settings_ex(
        &self,
        settings: &[sys::SetSysNxControllerSettings],
    ) -> crate::Result<()> {
        // SAFETY: the count passed to libnx is the length of the slice it is paired with.
        let res = unsafe {
            sys::setsysSetNxControllerSettingsEx(settings.as_ptr(), crate::slice_len(settings))
        };
        crate::result::check(res)
    }

    /// `SetPtmBatteryVersion`.
    ///
    /// Only available on 6.0.0+.
    ///
    /// Calls `setsysSetPtmBatteryVersion`.
    pub fn set_ptm_battery_version(&self, version: sys::u8_) -> crate::Result<()> {
        let res = unsafe { sys::setsysSetPtmBatteryVersion(version) };
        crate::result::check(res)
    }

    /// `SetPtmCycleCountReliability`.
    ///
    /// Only available on 7.0.0+.
    ///
    /// Calls `setsysSetPtmCycleCountReliability`.
    pub fn set_ptm_cycle_count_reliability(
        &self,
        reliability: sys::SetSysPtmCycleCountReliability,
    ) -> crate::Result<()> {
        let res = unsafe { sys::setsysSetPtmCycleCountReliability(reliability) };
        crate::result::check(res)
    }

    /// `SetServiceDiscoveryControlSettings`.
    ///
    /// Only available on 4.0.0+.
    ///
    /// Calls `setsysSetServiceDiscoveryControlSettings`.
    pub fn set_service_discovery_control_settings(
        &self,
        settings: sys::SetSysServiceDiscoveryControlSettings,
    ) -> crate::Result<()> {
        let res = unsafe { sys::setsysSetServiceDiscoveryControlSettings(settings) };
        crate::result::check(res)
    }

    /// Sets Terra platform type flag.
    ///
    /// Only available on 8.0.0+.
    ///
    /// Calls `setsysSetT`.
    pub fn set_t(&self, flag: bool) -> crate::Result<()> {
        let res = unsafe { sys::setsysSetT(flag) };
        crate::result::check(res)
    }

    /// `SetThemeId`.
    ///
    /// Only available on 7.0.0+.
    ///
    /// Calls `setsysSetThemeId`.
    pub fn set_theme_id(
        &self,
        type_: sys::s32,
        theme_id: &sys::SetSysThemeId,
    ) -> crate::Result<()> {
        let res = unsafe { sys::setsysSetThemeId(type_, theme_id) };
        crate::result::check(res)
    }

    /// `SetThemeKey`.
    ///
    /// Only available on 7.0.0+.
    ///
    /// Calls `setsysSetThemeKey`.
    pub fn set_theme_key(&self, key: &sys::FsArchiveMacKey) -> crate::Result<()> {
        let res = unsafe { sys::setsysSetThemeKey(key) };
        crate::result::check(res)
    }

    /// `SetThemeSettings`.
    ///
    /// Only available on 7.0.0+.
    ///
    /// Calls `setsysSetThemeSettings`.
    pub fn set_theme_settings(&self, settings: &sys::SetSysThemeSettings) -> crate::Result<()> {
        let res = unsafe { sys::setsysSetThemeSettings(settings) };
        crate::result::check(res)
    }

    /// `SetUserSystemClockAutomaticCorrectionUpdatedTime`.
    ///
    /// Only available on 6.0.0+.
    ///
    /// Calls `setsysSetUserSystemClockAutomaticCorrectionUpdatedTime`.
    pub fn set_user_system_clock_automatic_correction_updated_time(
        &self,
        time_point: &sys::TimeSteadyClockTimePoint,
    ) -> crate::Result<()> {
        let res =
            unsafe { sys::setsysSetUserSystemClockAutomaticCorrectionUpdatedTime(time_point) };
        crate::result::check(res)
    }
}
