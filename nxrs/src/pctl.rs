//! Parental controls service wrappers from `switch/services/pctl.h`.
//!
//! [`Pctl`] is an exclusive guard for the global `pctl` service.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::pctl::Pctl;
//!
//! let pctl = Pctl::open()?.expect("pctl already open");
//! let enabled = pctl.is_restriction_enabled()?;
//! # let _ = enabled;
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use core::mem;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

/// An exclusive guard for the global `pctl` service.
pub struct Pctl {
    _private: (),
}

impl Pctl {
    /// Initializes the `pctl` service.
    ///
    /// Returns `None` when another [`Pctl`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only `pctl` guard.
        let res = unsafe { sys::pctlInitialize() };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Returns whether the restrictions are temporarily unlocked.
    pub fn is_restriction_temporary_unlocked(&self) -> crate::Result<bool> {
        let mut flag = false;
        let res = unsafe { sys::pctlIsRestrictionTemporaryUnlocked(&mut flag) };
        crate::result::check(res)?;
        Ok(flag)
    }

    /// Confirms the stereo vision permission.
    pub fn confirm_stereo_vision_permission(&self) -> crate::Result<()> {
        let res = unsafe { sys::pctlConfirmStereoVisionPermission() };
        crate::result::check(res)
    }

    /// Returns whether parental controls restrictions are enabled.
    pub fn is_restriction_enabled(&self) -> crate::Result<bool> {
        let mut flag = false;
        let res = unsafe { sys::pctlIsRestrictionEnabled(&mut flag) };
        crate::result::check(res)?;
        Ok(flag)
    }

    /// Gets the safety level.
    pub fn safety_level(&self) -> crate::Result<u32> {
        let mut out: u32 = 0;
        let res = unsafe { sys::pctlGetSafetyLevel(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the current restriction settings.
    pub fn current_settings(&self) -> crate::Result<sys::PctlRestrictionSettings> {
        let mut out: sys::PctlRestrictionSettings = unsafe { mem::zeroed() };
        let res = unsafe { sys::pctlGetCurrentSettings(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the count of applications that have free communication.
    pub fn free_communication_application_list_count(&self) -> crate::Result<u32> {
        let mut count: u32 = 0;
        let res = unsafe { sys::pctlGetFreeCommunicationApplicationListCount(&mut count) };
        crate::result::check(res)?;
        Ok(count)
    }

    /// Resets the confirmed stereo vision permission.
    pub fn reset_confirmed_stereo_vision_permission(&self) -> crate::Result<()> {
        let res = unsafe { sys::pctlResetConfirmedStereoVisionPermission() };
        crate::result::check(res)
    }

    /// Returns whether stereo vision is permitted.
    pub fn is_stereo_vision_permitted(&self) -> crate::Result<bool> {
        let mut flag = false;
        let res = unsafe { sys::pctlIsStereoVisionPermitted(&mut flag) };
        crate::result::check(res)?;
        Ok(flag)
    }

    /// Returns whether pairing is active.
    pub fn is_pairing_active(&self) -> crate::Result<bool> {
        let mut flag = false;
        let res = unsafe { sys::pctlIsPairingActive(&mut flag) };
        crate::result::check(res)?;
        Ok(flag)
    }

    /// Returns whether the play timer alarm is disabled.
    pub fn is_play_timer_alarm_disabled(&self) -> crate::Result<bool> {
        let mut flag = false;
        let res = unsafe { sys::pctlIsPlayTimerAlarmDisabled(&mut flag) };
        crate::result::check(res)?;
        Ok(flag)
    }
}

impl Drop for Pctl {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `pctl` service.
        unsafe {
            sys::pctlExit();
        }
        OPEN.release();
    }
}

impl Pctl {
    /// Returns the supension event.
    ///
    /// Calls `pctlGetPlayTimerEventToRequestSuspension`.
    pub fn play_timer_event_to_request_suspension(&self) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::pctlGetPlayTimerEventToRequestSuspension(&mut out_event) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out_event) })
    }

    /// Gets the Service object for the actual pctl service session.
    ///
    /// Calls `pctlGetServiceSession`.
    pub fn service_session(&self) -> *mut sys::Service {
        unsafe { sys::pctlGetServiceSession() }
    }

    /// Gets the Service object for IParentalControlService.
    ///
    /// Calls `pctlGetServiceSession_Service`.
    pub fn service_session_service(&self) -> *mut sys::Service {
        unsafe { sys::pctlGetServiceSession_Service() }
    }

    /// Returns the synchronization event.
    ///
    /// Calls `pctlGetSynchronizationEvent`.
    pub fn synchronization_event(&self) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::pctlGetSynchronizationEvent(&mut out_event) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out_event) })
    }

    /// Returns the unlinked event.
    ///
    /// Calls `pctlGetUnlinkedEvent`.
    pub fn unlinked_event(&self) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::pctlGetUnlinkedEvent(&mut out_event) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out_event) })
    }
}
