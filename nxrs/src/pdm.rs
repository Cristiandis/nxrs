//! Play log service wrappers from `switch/services/pdm.h`.
//!
//! [`Pdmqry`] is an exclusive guard for the global `pdm:qry` service.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::pdm::Pdmqry;
//!
//! let pdm = Pdmqry::open()?.expect("pdm already open");
//! let range = pdm.available_play_event_range()?;
//! # let _ = range;
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use core::mem;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

/// Converts a PDM play timestamp to a POSIX timestamp.
pub fn play_timestamp_to_posix(timestamp: u32) -> u64 {
    // SAFETY: the inline helper takes a plain integer.
    unsafe { sys::nxrs_inline_pdmPlayTimestampToPosix(timestamp) }
}

/// An exclusive guard for the global `pdm:qry` service.
pub struct Pdmqry {
    _private: (),
}

impl Pdmqry {
    /// Initializes the `pdm:qry` service.
    ///
    /// Returns `None` when another [`Pdmqry`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only `pdm:qry` guard.
        let res = unsafe { sys::pdmqryInitialize() };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Gets applet events into `events`.
    ///
    /// Returns the total number of output entries.
    pub fn query_applet_event(
        &self,
        entry_index: i32,
        flag: bool,
        events: &mut [sys::PdmAppletEvent],
    ) -> crate::Result<usize> {
        let count = events.len().min(i32::MAX as usize) as sys::s32;
        let mut total: sys::s32 = 0;
        let res = unsafe {
            sys::pdmqryQueryAppletEvent(entry_index, flag, events.as_mut_ptr(), count, &mut total)
        };
        crate::result::check(res)?;
        Ok(total.max(0) as usize)
    }

    /// Gets play statistics for `application_id`.
    pub fn query_play_statistics_by_application_id(
        &self,
        application_id: u64,
        flag: bool,
    ) -> crate::Result<sys::PdmPlayStatistics> {
        let mut stats: sys::PdmPlayStatistics = unsafe { mem::zeroed() };
        let res = unsafe {
            sys::pdmqryQueryPlayStatisticsByApplicationId(application_id, flag, &mut stats)
        };
        crate::result::check(res)?;
        Ok(stats)
    }

    /// Gets play statistics for `application_id` and `uid`.
    pub fn query_play_statistics_by_application_id_and_user(
        &self,
        application_id: u64,
        uid: sys::AccountUid,
        flag: bool,
    ) -> crate::Result<sys::PdmPlayStatistics> {
        let mut stats: sys::PdmPlayStatistics = unsafe { mem::zeroed() };
        let res = unsafe {
            sys::pdmqryQueryPlayStatisticsByApplicationIdAndUserAccountId(
                application_id,
                uid,
                flag,
                &mut stats,
            )
        };
        crate::result::check(res)?;
        Ok(stats)
    }

    /// Gets last play times for `application_ids`.
    ///
    /// Returns the total number of output entries.
    pub fn query_last_play_time(
        &self,
        flag: bool,
        playtimes: &mut [sys::PdmLastPlayTime],
        application_ids: &[u64],
    ) -> crate::Result<usize> {
        let count = playtimes.len().min(application_ids.len());
        let mut total: sys::s32 = 0;
        // SAFETY: both slices have at least `count` entries and `total` is
        // writable.
        let res = unsafe {
            sys::pdmqryQueryLastPlayTime(
                flag,
                playtimes.as_mut_ptr(),
                application_ids.as_ptr(),
                count.min(i32::MAX as usize) as sys::s32,
                &mut total,
            )
        };
        crate::result::check(res)?;
        Ok(total.max(0) as usize)
    }

    /// Gets play events into `events`.
    ///
    /// Returns the total number of output entries.
    pub fn query_play_event(
        &self,
        entry_index: i32,
        events: &mut [sys::PdmPlayEvent],
    ) -> crate::Result<usize> {
        let count = events.len().min(i32::MAX as usize) as sys::s32;
        let mut total: sys::s32 = 0;
        let res = unsafe {
            sys::pdmqryQueryPlayEvent(entry_index, events.as_mut_ptr(), count, &mut total)
        };
        crate::result::check(res)?;
        Ok(total.max(0) as usize)
    }

    /// Gets the available play event range.
    ///
    /// Returns the total entries, start index, and end index.
    pub fn available_play_event_range(&self) -> crate::Result<(i32, i32, i32)> {
        let mut total: sys::s32 = 0;
        let mut start: sys::s32 = 0;
        let mut end: sys::s32 = 0;
        let res =
            unsafe { sys::pdmqryGetAvailablePlayEventRange(&mut total, &mut start, &mut end) };
        crate::result::check(res)?;
        Ok((total, start, end))
    }

    /// Gets account events into `events`.
    ///
    /// Returns the total number of output entries.
    pub fn query_account_event(
        &self,
        entry_index: i32,
        events: &mut [sys::PdmAccountEvent],
    ) -> crate::Result<usize> {
        let count = events.len().min(i32::MAX as usize) as sys::s32;
        let mut total: sys::s32 = 0;
        let res = unsafe {
            sys::pdmqryQueryAccountEvent(entry_index, events.as_mut_ptr(), count, &mut total)
        };
        crate::result::check(res)?;
        Ok(total.max(0) as usize)
    }

    /// Gets account play events for `uid` into `events`.
    ///
    /// Returns the total number of output entries.
    pub fn query_account_play_event(
        &self,
        entry_index: i32,
        uid: sys::AccountUid,
        events: &mut [sys::PdmAccountPlayEvent],
    ) -> crate::Result<usize> {
        let count = events.len().min(i32::MAX as usize) as sys::s32;
        let mut total: sys::s32 = 0;
        let res = unsafe {
            sys::pdmqryQueryAccountPlayEvent(
                entry_index,
                uid,
                events.as_mut_ptr(),
                count,
                &mut total,
            )
        };
        crate::result::check(res)?;
        Ok(total.max(0) as usize)
    }

    /// Gets the available account play event range for `uid`.
    pub fn available_account_play_event_range(
        &self,
        uid: sys::AccountUid,
    ) -> crate::Result<(i32, i32, i32)> {
        let mut total: sys::s32 = 0;
        let mut start: sys::s32 = 0;
        let mut end: sys::s32 = 0;
        let res = unsafe {
            sys::pdmqryGetAvailableAccountPlayEventRange(uid, &mut total, &mut start, &mut end)
        };
        crate::result::check(res)?;
        Ok((total, start, end))
    }

    /// Gets applications recently played by `uid`.
    ///
    /// Returns the total number of output entries.
    pub fn query_recently_played_application(
        &self,
        uid: sys::AccountUid,
        flag: bool,
        application_ids: &mut [u64],
    ) -> crate::Result<usize> {
        let count = application_ids.len().min(i32::MAX as usize) as sys::s32;
        let mut total: sys::s32 = 0;
        let res = unsafe {
            sys::pdmqryQueryRecentlyPlayedApplication(
                uid,
                flag,
                application_ids.as_mut_ptr(),
                count,
                &mut total,
            )
        };
        crate::result::check(res)?;
        Ok(total.max(0) as usize)
    }
}

impl Drop for Pdmqry {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `pdm:qry` service.
        unsafe {
            sys::pdmqryExit();
        }
        OPEN.release();
    }
}

impl Pdmqry {
    /// Gets an Event which is signaled when logging a new `PdmPlayEvent` which would be
    /// available via `pdmqryQueryAccountEvent`, where PdmPlayEvent::event_data::account::type
    /// is 0.
    ///
    /// Only available with 6.0.0-14.1.2.
    ///
    /// Calls `pdmqryGetRecentlyPlayedApplicationUpdateEvent`.
    pub fn recently_played_application_update_event(&self) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::pdmqryGetRecentlyPlayedApplicationUpdateEvent(&mut out_event) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out_event) })
    }

    /// Gets the Service object for the actual pdm:qry service session.
    ///
    /// Calls `pdmqryGetServiceSession`.
    pub fn service_session(&self) -> *mut sys::Service {
        unsafe { sys::pdmqryGetServiceSession() }
    }
}
