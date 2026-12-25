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

use core::mem;
use crate::guard::Guard;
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
        if !SET_OPEN.acquire()
        {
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
        let res = unsafe {
            sys::setGetAvailableLanguageCodes(&mut total, out.as_mut_ptr(), count)
        };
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
        if !SETSYS_OPEN.acquire()
        {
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
        set_bool(sys::setsysSetUserSystemClockAutomaticCorrectionEnabled, flag)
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
pub fn set_get_service_session() -> *mut sys::Service {
    unsafe { sys::setGetServiceSession() }
}
pub fn setcal_exit() {
    unsafe { sys::setcalExit() };
}
pub fn setcal_get_accelerometer_offset(out: &mut sys::SetCalAccelerometerOffset) -> crate::Result<()> {
    let res = unsafe { sys::setcalGetAccelerometerOffset(out) };
    crate::result::check(res)
}
pub fn setcal_get_accelerometer_scale(out: &mut sys::SetCalAccelerometerScale) -> crate::Result<()> {
    let res = unsafe { sys::setcalGetAccelerometerScale(out) };
    crate::result::check(res)
}
pub fn setcal_get_amiibo_ecdsa_certificate(out: &mut sys::SetCalAmiiboEcdsaCertificate) -> crate::Result<()> {
    let res = unsafe { sys::setcalGetAmiiboEcdsaCertificate(out) };
    crate::result::check(res)
}
pub fn setcal_get_amiibo_ecqv_bls_certificate(out: &mut sys::SetCalAmiiboEcqvBlsCertificate) -> crate::Result<()> {
    let res = unsafe { sys::setcalGetAmiiboEcqvBlsCertificate(out) };
    crate::result::check(res)
}
pub fn setcal_get_amiibo_ecqv_bls_key(out: &mut sys::SetCalAmiiboEcqvBlsKey) -> crate::Result<()> {
    let res = unsafe { sys::setcalGetAmiiboEcqvBlsKey(out) };
    crate::result::check(res)
}
pub fn setcal_get_amiibo_ecqv_bls_root_certificate(out: &mut sys::SetCalAmiiboEcqvBlsRootCertificate) -> crate::Result<()> {
    let res = unsafe { sys::setcalGetAmiiboEcqvBlsRootCertificate(out) };
    crate::result::check(res)
}
pub fn setcal_get_amiibo_ecqv_certificate(out: &mut sys::SetCalAmiiboEcqvCertificate) -> crate::Result<()> {
    let res = unsafe { sys::setcalGetAmiiboEcqvCertificate(out) };
    crate::result::check(res)
}
pub fn setcal_get_amiibo_key(out: &mut sys::SetCalAmiiboKey) -> crate::Result<()> {
    let res = unsafe { sys::setcalGetAmiiboKey(out) };
    crate::result::check(res)
}
pub fn setcal_get_analog_stick_factory_calibration_l(out: &mut sys::SetCalAnalogStickFactoryCalibration) -> crate::Result<()> {
    let res = unsafe { sys::setcalGetAnalogStickFactoryCalibrationL(out) };
    crate::result::check(res)
}
pub fn setcal_get_analog_stick_factory_calibration_r(out: &mut sys::SetCalAnalogStickFactoryCalibration) -> crate::Result<()> {
    let res = unsafe { sys::setcalGetAnalogStickFactoryCalibrationR(out) };
    crate::result::check(res)
}
pub fn setcal_get_analog_stick_model_parameter_l(out: &mut sys::SetCalAnalogStickModelParameter) -> crate::Result<()> {
    let res = unsafe { sys::setcalGetAnalogStickModelParameterL(out) };
    crate::result::check(res)
}
pub fn setcal_get_analog_stick_model_parameter_r(out: &mut sys::SetCalAnalogStickModelParameter) -> crate::Result<()> {
    let res = unsafe { sys::setcalGetAnalogStickModelParameterR(out) };
    crate::result::check(res)
}
pub fn setcal_get_analog_stick_module_type_l(out_type: &mut sys::u8_) -> crate::Result<()> {
    let res = unsafe { sys::setcalGetAnalogStickModuleTypeL(out_type) };
    crate::result::check(res)
}
pub fn setcal_get_analog_stick_module_type_r(out_type: &mut sys::u8_) -> crate::Result<()> {
    let res = unsafe { sys::setcalGetAnalogStickModuleTypeR(out_type) };
    crate::result::check(res)
}
pub fn setcal_get_battery_lot(out: &mut sys::SetBatteryLot) -> crate::Result<()> {
    let res = unsafe { sys::setcalGetBatteryLot(out) };
    crate::result::check(res)
}
pub fn setcal_get_battery_version(out_version: &mut sys::u8_) -> crate::Result<()> {
    let res = unsafe { sys::setcalGetBatteryVersion(out_version) };
    crate::result::check(res)
}
pub fn setcal_get_bd_address(out: &mut sys::SetCalBdAddress) -> crate::Result<()> {
    let res = unsafe { sys::setcalGetBdAddress(out) };
    crate::result::check(res)
}
pub fn setcal_get_configuration_id1(out: &mut sys::SetCalConfigurationId1) -> crate::Result<()> {
    let res = unsafe { sys::setcalGetConfigurationId1(out) };
    crate::result::check(res)
}
pub fn setcal_get_console_six_axis_sensor_horizontal_offset(out: &mut sys::SetCalConsoleSixAxisSensorHorizontalOffset) -> crate::Result<()> {
    let res = unsafe { sys::setcalGetConsoleSixAxisSensorHorizontalOffset(out) };
    crate::result::check(res)
}
pub fn setcal_get_console_six_axis_sensor_module_type(out_type: &mut sys::u8_) -> crate::Result<()> {
    let res = unsafe { sys::setcalGetConsoleSixAxisSensorModuleType(out_type) };
    crate::result::check(res)
}
pub fn setcal_get_console_six_axis_sensor_mount_type(out_type: &mut sys::u8_) -> crate::Result<()> {
    let res = unsafe { sys::setcalGetConsoleSixAxisSensorMountType(out_type) };
    crate::result::check(res)
}
pub fn setcal_get_device_id(out_device_id: &mut sys::u64_) -> crate::Result<()> {
    let res = unsafe { sys::setcalGetDeviceId(out_device_id) };
    crate::result::check(res)
}
pub fn setcal_get_eci_device_certificate(out: &mut sys::SetCalEccB233DeviceCertificate) -> crate::Result<()> {
    let res = unsafe { sys::setcalGetEciDeviceCertificate(out) };
    crate::result::check(res)
}
pub fn setcal_get_eci_device_certificate2(out: &mut sys::SetCalRsa2048DeviceCertificate) -> crate::Result<()> {
    let res = unsafe { sys::setcalGetEciDeviceCertificate2(out) };
    crate::result::check(res)
}
pub fn setcal_get_eci_device_key(out: &mut sys::SetCalEccB233DeviceKey) -> crate::Result<()> {
    let res = unsafe { sys::setcalGetEciDeviceKey(out) };
    crate::result::check(res)
}
pub fn setcal_get_eci_device_key2(out: &mut sys::SetCalRsa2048DeviceKey) -> crate::Result<()> {
    let res = unsafe { sys::setcalGetEciDeviceKey2(out) };
    crate::result::check(res)
}
pub fn setcal_get_eticket_device_certificate(out: &mut sys::SetCalRsa2048DeviceCertificate) -> crate::Result<()> {
    let res = unsafe { sys::setcalGetEticketDeviceCertificate(out) };
    crate::result::check(res)
}
pub fn setcal_get_eticket_device_key(out: &mut sys::SetCalRsa2048DeviceKey) -> crate::Result<()> {
    let res = unsafe { sys::setcalGetEticketDeviceKey(out) };
    crate::result::check(res)
}
pub fn setcal_get_game_card_certificate(out: &mut sys::SetCalGameCardCertificate) -> crate::Result<()> {
    let res = unsafe { sys::setcalGetGameCardCertificate(out) };
    crate::result::check(res)
}
pub fn setcal_get_game_card_key(out: &mut sys::SetCalGameCardKey) -> crate::Result<()> {
    let res = unsafe { sys::setcalGetGameCardKey(out) };
    crate::result::check(res)
}
pub fn setcal_get_gyroscope_offset(out: &mut sys::SetCalGyroscopeOffset) -> crate::Result<()> {
    let res = unsafe { sys::setcalGetGyroscopeOffset(out) };
    crate::result::check(res)
}
pub fn setcal_get_gyroscope_scale(out: &mut sys::SetCalGyroscopeScale) -> crate::Result<()> {
    let res = unsafe { sys::setcalGetGyroscopeScale(out) };
    crate::result::check(res)
}
pub fn setcal_get_lcd_vendor_id(out_vendor_id: &mut sys::u32_) -> crate::Result<()> {
    let res = unsafe { sys::setcalGetLcdVendorId(out_vendor_id) };
    crate::result::check(res)
}
pub fn setcal_get_serial_number(out: &mut sys::SetCalSerialNumber) -> crate::Result<()> {
    let res = unsafe { sys::setcalGetSerialNumber(out) };
    crate::result::check(res)
}
pub fn setcal_get_service_session() -> *mut sys::Service {
    unsafe { sys::setcalGetServiceSession() }
}
pub fn setcal_get_speaker_parameter(out: &mut sys::SetCalSpeakerParameter) -> crate::Result<()> {
    let res = unsafe { sys::setcalGetSpeakerParameter(out) };
    crate::result::check(res)
}
pub fn setcal_get_ssl_certificate(out: &mut sys::SetCalSslCertificate) -> crate::Result<()> {
    let res = unsafe { sys::setcalGetSslCertificate(out) };
    crate::result::check(res)
}
pub fn setcal_get_ssl_key(out: &mut sys::SetCalSslKey) -> crate::Result<()> {
    let res = unsafe { sys::setcalGetSslKey(out) };
    crate::result::check(res)
}
pub fn setcal_get_usb_type_c_power_source_circuit_version(out_version: &mut sys::u8_) -> crate::Result<()> {
    let res = unsafe { sys::setcalGetUsbTypeCPowerSourceCircuitVersion(out_version) };
    crate::result::check(res)
}
pub fn setcal_get_wireless_lan_country_code_count(out_count: &mut sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::setcalGetWirelessLanCountryCodeCount(out_count) };
    crate::result::check(res)
}
pub fn setcal_get_wireless_lan_country_codes(total_out: &mut sys::s32, codes: &mut sys::SetCalCountryCode, count: sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::setcalGetWirelessLanCountryCodes(total_out, codes, count) };
    crate::result::check(res)
}
pub fn setcal_get_wireless_lan_mac_address(out: &mut sys::SetCalMacAddress) -> crate::Result<()> {
    let res = unsafe { sys::setcalGetWirelessLanMacAddress(out) };
    crate::result::check(res)
}
pub fn setcal_initialize() -> crate::Result<()> {
    let res = unsafe { sys::setcalInitialize() };
    crate::result::check(res)
}
pub fn setcal_set_initial_system_applet_program_id(program_id: sys::u64_) -> crate::Result<()> {
    let res = unsafe { sys::setcalSetInitialSystemAppletProgramId(program_id) };
    crate::result::check(res)
}
pub fn setcal_set_overlay_disp_program_id(program_id: sys::u64_) -> crate::Result<()> {
    let res = unsafe { sys::setcalSetOverlayDispProgramId(program_id) };
    crate::result::check(res)
}
pub fn setsys_acquire_fatal_dirty_flag_event_handle(out_event: &mut sys::Event) -> crate::Result<()> {
    let res = unsafe { sys::setsysAcquireFatalDirtyFlagEventHandle(out_event) };
    crate::result::check(res)
}
pub fn setsys_acquire_telemetry_dirty_flag_event_handle(out_event: &mut sys::Event) -> crate::Result<()> {
    let res = unsafe { sys::setsysAcquireTelemetryDirtyFlagEventHandle(out_event) };
    crate::result::check(res)
}
pub fn setsys_get_account_notification_settings(total_out: &mut sys::s32, settings: &mut sys::SetSysAccountNotificationSettings, count: sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::setsysGetAccountNotificationSettings(total_out, settings, count) };
    crate::result::check(res)
}
pub fn setsys_get_account_online_storage_settings(total_out: &mut sys::s32, settings: &mut sys::SetSysAccountOnlineStorageSettings, count: sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::setsysGetAccountOnlineStorageSettings(total_out, settings, count) };
    crate::result::check(res)
}
pub fn setsys_get_allowed_ssl_hosts(total_out: &mut sys::s32, out: &mut sys::SetSysAllowedSslHosts, count: sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::setsysGetAllowedSslHosts(total_out, out, count) };
    crate::result::check(res)
}
pub fn setsys_get_analog_stick_user_calibration_l(out: &mut sys::SetSysAnalogStickUserCalibration) -> crate::Result<()> {
    let res = unsafe { sys::setsysGetAnalogStickUserCalibrationL(out) };
    crate::result::check(res)
}
pub fn setsys_get_analog_stick_user_calibration_r(out: &mut sys::SetSysAnalogStickUserCalibration) -> crate::Result<()> {
    let res = unsafe { sys::setsysGetAnalogStickUserCalibrationR(out) };
    crate::result::check(res)
}
pub fn setsys_get_ble_pairing_settings(total_out: &mut sys::s32, settings: &mut sys::SetSysBlePairingSettings, count: sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::setsysGetBlePairingSettings(total_out, settings, count) };
    crate::result::check(res)
}
pub fn setsys_get_bluetooth_devices_settings(total_out: &mut sys::s32, settings: &mut sys::SetSysBluetoothDevicesSettings, count: sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::setsysGetBluetoothDevicesSettings(total_out, settings, count) };
    crate::result::check(res)
}
pub fn setsys_get_button_config_registered_settings(total_out: &mut sys::s32, settings: &mut sys::SetSysButtonConfigRegisteredSettings, count: sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::setsysGetButtonConfigRegisteredSettings(total_out, settings, count) };
    crate::result::check(res)
}
pub fn setsys_get_button_config_registered_settings_embedded(settings: &mut sys::SetSysButtonConfigRegisteredSettings) -> crate::Result<()> {
    let res = unsafe { sys::setsysGetButtonConfigRegisteredSettingsEmbedded(settings) };
    crate::result::check(res)
}
pub fn setsys_get_button_config_settings_embedded(total_out: &mut sys::s32, settings: &mut sys::SetSysButtonConfigSettings, count: sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::setsysGetButtonConfigSettingsEmbedded(total_out, settings, count) };
    crate::result::check(res)
}
pub fn setsys_get_button_config_settings_full(total_out: &mut sys::s32, settings: &mut sys::SetSysButtonConfigSettings, count: sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::setsysGetButtonConfigSettingsFull(total_out, settings, count) };
    crate::result::check(res)
}
pub fn setsys_get_button_config_settings_left(total_out: &mut sys::s32, settings: &mut sys::SetSysButtonConfigSettings, count: sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::setsysGetButtonConfigSettingsLeft(total_out, settings, count) };
    crate::result::check(res)
}
pub fn setsys_get_button_config_settings_right(total_out: &mut sys::s32, settings: &mut sys::SetSysButtonConfigSettings, count: sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::setsysGetButtonConfigSettingsRight(total_out, settings, count) };
    crate::result::check(res)
}
pub fn setsys_get_chinese_traditional_input_method(out: &mut sys::SetChineseTraditionalInputMethod) -> crate::Result<()> {
    let res = unsafe { sys::setsysGetChineseTraditionalInputMethod(out) };
    crate::result::check(res)
}
pub fn setsys_get_console_six_axis_sensor_acceleration_gain(out: &mut sys::SetSysConsoleSixAxisSensorAccelerationGain) -> crate::Result<()> {
    let res = unsafe { sys::setsysGetConsoleSixAxisSensorAccelerationGain(out) };
    crate::result::check(res)
}
pub fn setsys_get_console_six_axis_sensor_angular_acceleration(out: &mut sys::SetSysConsoleSixAxisSensorAngularAcceleration) -> crate::Result<()> {
    let res = unsafe { sys::setsysGetConsoleSixAxisSensorAngularAcceleration(out) };
    crate::result::check(res)
}
pub fn setsys_get_console_six_axis_sensor_angular_velocity_gain(out: &mut sys::SetSysConsoleSixAxisSensorAngularVelocityGain) -> crate::Result<()> {
    let res = unsafe { sys::setsysGetConsoleSixAxisSensorAngularVelocityGain(out) };
    crate::result::check(res)
}
pub fn setsys_get_console_six_axis_sensor_angular_velocity_time_bias(out: &mut sys::SetSysConsoleSixAxisSensorAngularVelocityTimeBias) -> crate::Result<()> {
    let res = unsafe { sys::setsysGetConsoleSixAxisSensorAngularVelocityTimeBias(out) };
    crate::result::check(res)
}
pub fn setsys_get_device_time_zone_location_updated_time(out: &mut sys::TimeSteadyClockTimePoint) -> crate::Result<()> {
    let res = unsafe { sys::setsysGetDeviceTimeZoneLocationUpdatedTime(out) };
    crate::result::check(res)
}
pub fn setsys_get_error_report_share_permission(out: &mut sys::SetSysErrorReportSharePermission) -> crate::Result<()> {
    let res = unsafe { sys::setsysGetErrorReportSharePermission(out) };
    crate::result::check(res)
}
pub fn setsys_get_eula_versions(total_out: &mut sys::s32, versions: &mut sys::SetSysEulaVersion, count: sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::setsysGetEulaVersions(total_out, versions, count) };
    crate::result::check(res)
}
pub fn setsys_get_home_menu_scheme(out: &mut sys::SetSysHomeMenuScheme) -> crate::Result<()> {
    let res = unsafe { sys::setsysGetHomeMenuScheme(out) };
    crate::result::check(res)
}
pub fn setsys_get_host_fs_mount_point(out: &mut sys::SetSysHostFsMountPoint) -> crate::Result<()> {
    let res = unsafe { sys::setsysGetHostFsMountPoint(out) };
    crate::result::check(res)
}
pub fn setsys_get_network_settings(total_out: &mut sys::s32, settings: &mut sys::SetSysNetworkSettings, count: sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::setsysGetNetworkSettings(total_out, settings, count) };
    crate::result::check(res)
}
pub fn setsys_get_nx_controller_settings(total_out: &mut sys::s32, settings: &mut sys::SetSysNxControllerLegacySettings, count: sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::setsysGetNxControllerSettings(total_out, settings, count) };
    crate::result::check(res)
}
pub fn setsys_get_nx_controller_settings_ex(total_out: &mut sys::s32, settings: &mut sys::SetSysNxControllerSettings, count: sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::setsysGetNxControllerSettingsEx(total_out, settings, count) };
    crate::result::check(res)
}
pub fn setsys_get_ptm_battery_version(out: &mut sys::u8_) -> crate::Result<()> {
    let res = unsafe { sys::setsysGetPtmBatteryVersion(out) };
    crate::result::check(res)
}
pub fn setsys_get_ptm_cycle_count_reliability(out: &mut sys::SetSysPtmCycleCountReliability) -> crate::Result<()> {
    let res = unsafe { sys::setsysGetPtmCycleCountReliability(out) };
    crate::result::check(res)
}
pub fn setsys_get_rebootless_system_update_version(out: &mut sys::SetSysRebootlessSystemUpdateVersion) -> crate::Result<()> {
    let res = unsafe { sys::setsysGetRebootlessSystemUpdateVersion(out) };
    crate::result::check(res)
}
pub fn setsys_get_service_discovery_control_settings(out: &mut sys::SetSysServiceDiscoveryControlSettings) -> crate::Result<()> {
    let res = unsafe { sys::setsysGetServiceDiscoveryControlSettings(out) };
    crate::result::check(res)
}
pub fn setsys_get_service_session() -> *mut sys::Service {
    unsafe { sys::setsysGetServiceSession() }
}
/// Gets a settings item value into `value_out` and returns the copied size.
pub fn setsys_get_settings_item_value(
    name: &core::ffi::CStr,
    item_key: &core::ffi::CStr,
    value_out: &mut [u8],
) -> crate::Result<u64> {
    let mut size_out = 0u64;
    // length; `size_out` is writable.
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
pub fn setsys_get_settings_item_value_size(name: &core::ffi::CStr, item_key: &core::ffi::CStr, size_out: &mut sys::u64_) -> crate::Result<()> {
    let res = unsafe { sys::setsysGetSettingsItemValueSize(name.as_ptr(), item_key.as_ptr(), size_out) };
    crate::result::check(res)
}
pub fn setsys_get_t(out: &mut bool) -> crate::Result<()> {
    let res = unsafe { sys::setsysGetT(out) };
    crate::result::check(res)
}
pub fn setsys_get_theme_id(type_: sys::s32, out: &mut sys::SetSysThemeId) -> crate::Result<()> {
    let res = unsafe { sys::setsysGetThemeId(type_, out) };
    crate::result::check(res)
}
pub fn setsys_get_theme_key(out: &mut sys::FsArchiveMacKey) -> crate::Result<()> {
    let res = unsafe { sys::setsysGetThemeKey(out) };
    crate::result::check(res)
}
pub fn setsys_get_theme_settings(out: &mut sys::SetSysThemeSettings) -> crate::Result<()> {
    let res = unsafe { sys::setsysGetThemeSettings(out) };
    crate::result::check(res)
}
pub fn setsys_get_user_system_clock_automatic_correction_updated_time(out: &mut sys::TimeSteadyClockTimePoint) -> crate::Result<()> {
    let res = unsafe { sys::setsysGetUserSystemClockAutomaticCorrectionUpdatedTime(out) };
    crate::result::check(res)
}
/// Gets the wireless certification file into `buffer` and returns the
/// written size.
pub fn setsys_get_wireless_certification_file(buffer: &mut [u8]) -> crate::Result<u64> {
    let mut out_size = 0u64;
    // writable.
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
pub fn setsys_get_wireless_certification_file_size(out_size: &mut sys::u64_) -> crate::Result<()> {
    let res = unsafe { sys::setsysGetWirelessCertificationFileSize(out_size) };
    crate::result::check(res)
}
pub fn setsys_needs_to_update_headphone_volume(a0: &mut sys::u8_, a1: &mut sys::u8_, a2: &mut sys::u8_, flag: bool) -> crate::Result<()> {
    let res = unsafe { sys::setsysNeedsToUpdateHeadphoneVolume(a0, a1, a2, flag) };
    crate::result::check(res)
}
pub fn setsys_set_account_notification_settings(settings: &sys::SetSysAccountNotificationSettings, count: sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::setsysSetAccountNotificationSettings(settings, count) };
    crate::result::check(res)
}
pub fn setsys_set_account_online_storage_settings(settings: &sys::SetSysAccountOnlineStorageSettings, count: sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::setsysSetAccountOnlineStorageSettings(settings, count) };
    crate::result::check(res)
}
pub fn setsys_set_analog_stick_user_calibration_l(calibration: &sys::SetSysAnalogStickUserCalibration) -> crate::Result<()> {
    let res = unsafe { sys::setsysSetAnalogStickUserCalibrationL(calibration) };
    crate::result::check(res)
}
pub fn setsys_set_analog_stick_user_calibration_r(calibration: &sys::SetSysAnalogStickUserCalibration) -> crate::Result<()> {
    let res = unsafe { sys::setsysSetAnalogStickUserCalibrationR(calibration) };
    crate::result::check(res)
}
pub fn setsys_set_ble_pairing_settings(settings: &sys::SetSysBlePairingSettings, count: sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::setsysSetBlePairingSettings(settings, count) };
    crate::result::check(res)
}
pub fn setsys_set_bluetooth_devices_settings(settings: &sys::SetSysBluetoothDevicesSettings, count: sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::setsysSetBluetoothDevicesSettings(settings, count) };
    crate::result::check(res)
}
pub fn setsys_set_button_config_registered_settings(settings: &sys::SetSysButtonConfigRegisteredSettings, count: sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::setsysSetButtonConfigRegisteredSettings(settings, count) };
    crate::result::check(res)
}
pub fn setsys_set_button_config_registered_settings_embedded(settings: &sys::SetSysButtonConfigRegisteredSettings) -> crate::Result<()> {
    let res = unsafe { sys::setsysSetButtonConfigRegisteredSettingsEmbedded(settings) };
    crate::result::check(res)
}
pub fn setsys_set_button_config_settings_embedded(settings: &sys::SetSysButtonConfigSettings, count: sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::setsysSetButtonConfigSettingsEmbedded(settings, count) };
    crate::result::check(res)
}
pub fn setsys_set_button_config_settings_full(settings: &sys::SetSysButtonConfigSettings, count: sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::setsysSetButtonConfigSettingsFull(settings, count) };
    crate::result::check(res)
}
pub fn setsys_set_button_config_settings_left(settings: &sys::SetSysButtonConfigSettings, count: sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::setsysSetButtonConfigSettingsLeft(settings, count) };
    crate::result::check(res)
}
pub fn setsys_set_button_config_settings_right(settings: &sys::SetSysButtonConfigSettings, count: sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::setsysSetButtonConfigSettingsRight(settings, count) };
    crate::result::check(res)
}
pub fn setsys_set_chinese_traditional_input_method(method: sys::SetChineseTraditionalInputMethod) -> crate::Result<()> {
    let res = unsafe { sys::setsysSetChineseTraditionalInputMethod(method) };
    crate::result::check(res)
}
pub fn setsys_set_console_six_axis_sensor_acceleration_gain(gain: &sys::SetSysConsoleSixAxisSensorAccelerationGain) -> crate::Result<()> {
    let res = unsafe { sys::setsysSetConsoleSixAxisSensorAccelerationGain(gain) };
    crate::result::check(res)
}
pub fn setsys_set_console_six_axis_sensor_angular_acceleration(acceleration: &sys::SetSysConsoleSixAxisSensorAngularAcceleration) -> crate::Result<()> {
    let res = unsafe { sys::setsysSetConsoleSixAxisSensorAngularAcceleration(acceleration) };
    crate::result::check(res)
}
pub fn setsys_set_console_six_axis_sensor_angular_velocity_gain(gain: &sys::SetSysConsoleSixAxisSensorAngularVelocityGain) -> crate::Result<()> {
    let res = unsafe { sys::setsysSetConsoleSixAxisSensorAngularVelocityGain(gain) };
    crate::result::check(res)
}
pub fn setsys_set_console_six_axis_sensor_angular_velocity_time_bias(bias: &sys::SetSysConsoleSixAxisSensorAngularVelocityTimeBias) -> crate::Result<()> {
    let res = unsafe { sys::setsysSetConsoleSixAxisSensorAngularVelocityTimeBias(bias) };
    crate::result::check(res)
}
pub fn setsys_set_device_time_zone_location_updated_time(time_point: &sys::TimeSteadyClockTimePoint) -> crate::Result<()> {
    let res = unsafe { sys::setsysSetDeviceTimeZoneLocationUpdatedTime(time_point) };
    crate::result::check(res)
}
pub fn setsys_set_error_report_share_permission(permission: sys::SetSysErrorReportSharePermission) -> crate::Result<()> {
    let res = unsafe { sys::setsysSetErrorReportSharePermission(permission) };
    crate::result::check(res)
}
pub fn setsys_set_eula_versions(versions: &sys::SetSysEulaVersion, count: sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::setsysSetEulaVersions(versions, count) };
    crate::result::check(res)
}
pub fn setsys_set_network_settings(settings: &sys::SetSysNetworkSettings, count: sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::setsysSetNetworkSettings(settings, count) };
    crate::result::check(res)
}
pub fn setsys_set_nx_controller_settings(settings: &sys::SetSysNxControllerLegacySettings, count: sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::setsysSetNxControllerSettings(settings, count) };
    crate::result::check(res)
}
pub fn setsys_set_nx_controller_settings_ex(settings: &sys::SetSysNxControllerSettings, count: sys::s32) -> crate::Result<()> {
    let res = unsafe { sys::setsysSetNxControllerSettingsEx(settings, count) };
    crate::result::check(res)
}
pub fn setsys_set_ptm_battery_version(version: sys::u8_) -> crate::Result<()> {
    let res = unsafe { sys::setsysSetPtmBatteryVersion(version) };
    crate::result::check(res)
}
pub fn setsys_set_ptm_cycle_count_reliability(reliability: sys::SetSysPtmCycleCountReliability) -> crate::Result<()> {
    let res = unsafe { sys::setsysSetPtmCycleCountReliability(reliability) };
    crate::result::check(res)
}
pub fn setsys_set_service_discovery_control_settings(settings: sys::SetSysServiceDiscoveryControlSettings) -> crate::Result<()> {
    let res = unsafe { sys::setsysSetServiceDiscoveryControlSettings(settings) };
    crate::result::check(res)
}
pub fn setsys_set_t(flag: bool) -> crate::Result<()> {
    let res = unsafe { sys::setsysSetT(flag) };
    crate::result::check(res)
}
pub fn setsys_set_theme_id(type_: sys::s32, theme_id: &sys::SetSysThemeId) -> crate::Result<()> {
    let res = unsafe { sys::setsysSetThemeId(type_, theme_id) };
    crate::result::check(res)
}
pub fn setsys_set_theme_key(key: &sys::FsArchiveMacKey) -> crate::Result<()> {
    let res = unsafe { sys::setsysSetThemeKey(key) };
    crate::result::check(res)
}
pub fn setsys_set_theme_settings(settings: &sys::SetSysThemeSettings) -> crate::Result<()> {
    let res = unsafe { sys::setsysSetThemeSettings(settings) };
    crate::result::check(res)
}
pub fn setsys_set_user_system_clock_automatic_correction_updated_time(time_point: &sys::TimeSteadyClockTimePoint) -> crate::Result<()> {
    let res = unsafe { sys::setsysSetUserSystemClockAutomaticCorrectionUpdatedTime(time_point) };
    crate::result::check(res)
}
