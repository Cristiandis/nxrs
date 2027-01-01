//! Notification service wrappers from `switch/services/notif.h`.
//!
//! [`Notif`] is an exclusive guard for the global `notif` service. Alarm
//! setting helpers fill and query a libnx `NotifAlarmSetting`.
//!
//! Events that the service hands out are returned as owned
//! [`Event`](crate::sync::Event) values.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::notif::{alarm_setting_create, Notif};
//!
//! let notif = Notif::open(nxrs_sys::NotifServiceType_NotifServiceType_System)?
//!     .expect("notif already open");
//! let mut setting = alarm_setting_create();
//! let _ = &mut setting;
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

/// Creates an alarm setting with default values.
pub fn alarm_setting_create() -> sys::NotifAlarmSetting {
    let mut setting: sys::NotifAlarmSetting = unsafe { core::mem::zeroed() };
    unsafe {
        sys::notifAlarmSettingCreate(&mut setting);
    }
    setting
}

/// Sets the muted flag of an alarm setting.
pub fn alarm_setting_set_is_muted(setting: &mut sys::NotifAlarmSetting, flag: bool) {
    setting.muted = u8::from(flag);
}

/// Sets the user id of an alarm setting.
pub fn alarm_setting_set_uid(setting: &mut sys::NotifAlarmSetting, uid: sys::AccountUid) {
    setting.uid = uid;
}

/// Returns whether an alarm setting is enabled for a day of the week.
pub fn alarm_setting_is_enabled(
    setting: &mut sys::NotifAlarmSetting,
    day_of_week: u32,
) -> crate::Result<bool> {
    let mut out = false;
    let res = unsafe { sys::notifAlarmSettingIsEnabled(setting, day_of_week, &mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Gets the alarm time for a day of the week.
pub fn alarm_setting_get(
    setting: &mut sys::NotifAlarmSetting,
    day_of_week: u32,
) -> crate::Result<sys::NotifAlarmTime> {
    let mut out: sys::NotifAlarmTime = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::notifAlarmSettingGet(setting, day_of_week, &mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Enables an alarm setting for a day of the week.
pub fn alarm_setting_enable(
    setting: &mut sys::NotifAlarmSetting,
    day_of_week: u32,
    hour: i32,
    minute: i32,
) -> crate::Result<()> {
    // SAFETY: `setting` is valid.
    let res = unsafe { sys::notifAlarmSettingEnable(setting, day_of_week, hour, minute) };
    crate::result::check(res)
}

/// Disables an alarm setting for a day of the week.
pub fn alarm_setting_disable(
    setting: &mut sys::NotifAlarmSetting,
    day_of_week: u32,
) -> crate::Result<()> {
    // SAFETY: `setting` is valid.
    let res = unsafe { sys::notifAlarmSettingDisable(setting, day_of_week) };
    crate::result::check(res)
}

/// An exclusive guard for the global `notif` service.
pub struct Notif {
    _private: (),
}

impl Notif {
    /// Initializes the `notif` service for `service_type`.
    ///
    /// Returns `None` when another [`Notif`] guard is already alive.
    pub fn open(service_type: sys::NotifServiceType) -> crate::Result<Option<Self>> {
        if !OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only `notif` guard.
        let res = unsafe { sys::notifInitialize(service_type) };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Registers an alarm setting.
    ///
    /// Returns the alarm setting id.
    pub fn register_alarm_setting(
        &self,
        setting: &sys::NotifAlarmSetting,
        buffer: &[u8],
    ) -> crate::Result<u16> {
        let mut id: u16 = 0;
        let res = unsafe {
            sys::notifRegisterAlarmSetting(&mut id, setting, buffer.as_ptr().cast(), buffer.len())
        };
        crate::result::check(res)?;
        Ok(id)
    }

    /// Updates an alarm setting.
    pub fn update_alarm_setting(
        &self,
        setting: &sys::NotifAlarmSetting,
        buffer: &[u8],
    ) -> crate::Result<()> {
        let res =
            unsafe { sys::notifUpdateAlarmSetting(setting, buffer.as_ptr().cast(), buffer.len()) };
        crate::result::check(res)
    }

    /// Lists alarm settings into `settings`.
    ///
    /// Returns the total number of output entries.
    pub fn list_alarm_settings(
        &self,
        settings: &mut [sys::NotifAlarmSetting],
    ) -> crate::Result<usize> {
        let count = settings.len().min(i32::MAX as usize) as i32;
        let mut total: i32 = 0;
        let res = unsafe { sys::notifListAlarmSettings(settings.as_mut_ptr(), count, &mut total) };
        crate::result::check(res)?;
        Ok(total.max(0) as usize)
    }

    /// Loads an application parameter into `buffer`.
    ///
    /// Returns the actual size.
    pub fn load_application_parameter(
        &self,
        alarm_setting_id: u16,
        buffer: &mut [u8],
    ) -> crate::Result<u32> {
        let mut actual: u32 = 0;
        let res = unsafe {
            sys::notifLoadApplicationParameter(
                alarm_setting_id,
                buffer.as_mut_ptr().cast(),
                buffer.len(),
                &mut actual,
            )
        };
        crate::result::check(res)?;
        Ok(actual)
    }

    /// Deletes an alarm setting.
    pub fn delete_alarm_setting(&self, alarm_setting_id: u16) -> crate::Result<()> {
        let res = unsafe { sys::notifDeleteAlarmSetting(alarm_setting_id) };
        crate::result::check(res)
    }

    /// Tries to pop a notified application parameter into `buffer`.
    ///
    /// Returns the output size.
    pub fn try_pop_notified_application_parameter(&self, buffer: &mut [u8]) -> crate::Result<u64> {
        let mut out_size: u64 = 0;
        let res = unsafe {
            sys::notifTryPopNotifiedApplicationParameter(
                buffer.as_mut_ptr().cast(),
                buffer.len() as u64,
                &mut out_size,
            )
        };
        crate::result::check(res)?;
        Ok(out_size)
    }
}

impl Drop for Notif {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `notif` service.
        unsafe {
            sys::notifExit();
        }
        OPEN.release();
    }
}

/// Writes the notification system event into `out_event`.
///
/// Calls libnx's `notifGetNotificationSystemEvent`.
pub fn notification_system_event() -> crate::Result<crate::sync::Event> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::nxrs_inline_notifGetNotificationSystemEvent(&mut out_event) };
    crate::result::check(res)?;
    // SAFETY: libnx filled in the event and this is its only owner.
    Ok(unsafe { crate::sync::Event::from_raw(out_event) })
}

impl Notif {
    /// Gets the Service object for the actual notif:* service session.
    ///
    /// Calls `notifGetServiceSession`.
    pub fn service_session(&self) -> *mut sys::Service {
        unsafe { sys::notifGetServiceSession() }
    }
}
