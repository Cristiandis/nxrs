//! Time service wrappers.
//!
//! This module wraps simple time queries from `switch/services/time.h`. libnx
//! initializes the time service during startup, so no guard type is needed.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::time::{self, Clock};
//!
//! let now = time::current_time(Clock::UserSystemClock)?;
//! let cal = time::calendar_time(now)?;
//! # let _ = (cal.year, cal.month, cal.day);
//! # Ok::<(), nxrs::Error>(())
//! ```

use core::mem;
use nxrs_sys as sys;

/// Selects a time clock.
///
/// The values match `TimeType` from libnx.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum Clock {
    /// The user system clock.
    #[default]
    UserSystemClock,
    /// The network system clock.
    NetworkSystemClock,
    /// The local system clock.
    LocalSystemClock,
}

impl Clock {
    fn raw(self) -> sys::TimeType {
        match self {
            Clock::UserSystemClock => sys::TimeType_TimeType_UserSystemClock,
            Clock::NetworkSystemClock => sys::TimeType_TimeType_NetworkSystemClock,
            Clock::LocalSystemClock => sys::TimeType_TimeType_LocalSystemClock,
        }
    }
}

/// A calendar date and time in the console's local time zone.
///
/// # Examples
///
/// ```rust,ignore
/// use nxrs::time;
///
/// let now = time::current_time(time::Clock::UserSystemClock)?;
/// let cal = time::calendar_time(now)?;
/// ```
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct CalendarTime {
    /// Full year, for example `2026`.
    pub year: u16,
    /// Month, from 1 to 12.
    pub month: u8,
    /// Day of the month, from 1 to 31.
    pub day: u8,
    /// Hour, from 0 to 23.
    pub hour: u8,
    /// Minute, from 0 to 59.
    pub minute: u8,
    /// Second, from 0 to 59.
    pub second: u8,
}

/// Returns the current POSIX timestamp in seconds for `clock`.
pub fn current_time(clock: Clock) -> crate::Result<u64> {
    let mut timestamp: u64 = 0;
    let res = unsafe { sys::timeGetCurrentTime(clock.raw(), &mut timestamp) };
    crate::result::check(res)?;
    Ok(timestamp)
}

/// Converts a POSIX timestamp to local calendar time using the console's
/// current time zone rule.
pub fn calendar_time(timestamp: u64) -> crate::Result<CalendarTime> {
    let mut caltime: sys::TimeCalendarTime = unsafe { mem::zeroed() };
    let mut info: sys::TimeCalendarAdditionalInfo = unsafe { mem::zeroed() };
    // SAFETY: both output structs are writable and libnx fills them on success.
    let res = unsafe { sys::timeToCalendarTimeWithMyRule(timestamp, &mut caltime, &mut info) };
    crate::result::check(res)?;
    let _ = info;
    Ok(CalendarTime {
        year: caltime.year,
        month: caltime.month,
        day: caltime.day,
        hour: caltime.hour,
        minute: caltime.minute,
        second: caltime.second,
    })
}

/// Sets `clock` to the POSIX timestamp `timestamp`.
///
/// Calls `timeSetCurrentTime`. Setting the user clock normally needs a
/// permission that homebrew processes do not have, so this can fail with a
/// libnx error.
pub fn set_current_time(clock: Clock, timestamp: u64) -> crate::Result<()> {
    let res = unsafe { sys::timeSetCurrentTime(clock.raw(), timestamp) };
    crate::result::check(res)
}

/// Returns the internal offset of the standard steady clock in nanoseconds.
pub fn standard_steady_clock_internal_offset() -> crate::Result<i64> {
    let mut offset: sys::s64 = 0;
    let res = unsafe { sys::timeGetStandardSteadyClockInternalOffset(&mut offset) };
    crate::result::check(res)?;
    Ok(offset as i64)
}

/// A time zone location name.
///
/// The name is at most 35 bytes plus a NUL terminator.
#[repr(transparent)]
#[derive(Copy, Clone, Debug)]
pub struct LocationName {
    raw: sys::TimeLocationName,
}

impl LocationName {
    /// Creates a location name from `name`.
    ///
    /// Returns `None` when `name` is 36 bytes or longer, because libnx needs
    /// room for a NUL terminator.
    pub fn new(name: &[u8]) -> Option<Self> {
        if name.len() >= 36 {
            return None;
        }
        let mut raw: sys::TimeLocationName = unsafe { mem::zeroed() };
        for (dst, src) in raw.name.iter_mut().zip(name.iter()) {
            *dst = *src as core::ffi::c_char;
        }
        Some(Self { raw })
    }

    /// Returns the location name bytes before the first NUL terminator.
    pub fn bytes(&self) -> &[u8] {
        let len = self
            .raw
            .name
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(self.raw.name.len());
        // SAFETY: `raw.name` is an initialized array and `len` is within it.
        unsafe { core::slice::from_raw_parts(self.raw.name.as_ptr().cast::<u8>(), len) }
    }
}

/// The standard steady clock time point.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct SteadyClockTimePoint {
    /// Monotonic count in seconds.
    pub time_point: i64,
    /// Identifier of the clock source.
    pub source_id: [u8; 16],
}

/// Additional calendar information for a time zone.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct CalendarAdditionalInfo {
    /// Day of the week, from 0 to 6.
    pub wday: u32,
    /// Day of the year, from 0 to 365.
    pub yday: u32,
    /// Time zone name bytes, up to 8 bytes, with no NUL guarantee.
    pub timezone_name: [u8; 8],
    /// `true` when daylight saving time is active.
    pub is_dst: bool,
    /// Offset from UTC in seconds.
    pub utc_offset_seconds: i32,
}

impl CalendarAdditionalInfo {
    fn from_raw(raw: &sys::TimeCalendarAdditionalInfo) -> Self {
        let mut timezone_name = [0u8; 8];
        for (dst, src) in timezone_name.iter_mut().zip(raw.timezoneName.iter()) {
            *dst = *src as u8;
        }
        Self {
            wday: raw.wday,
            yday: raw.yday,
            timezone_name,
            is_dst: raw.DST != 0,
            utc_offset_seconds: raw.offset,
        }
    }
}

impl CalendarTime {
    fn to_raw(&self) -> sys::TimeCalendarTime {
        let mut raw: sys::TimeCalendarTime = unsafe { mem::zeroed() };
        raw.year = self.year;
        raw.month = self.month;
        raw.day = self.day;
        raw.hour = self.hour;
        raw.minute = self.minute;
        raw.second = self.second;
        raw
    }
}

/// A time zone rule loaded from the time zone service.
#[derive(Copy, Clone)]
pub struct TimeZoneRule {
    raw: sys::TimeZoneRule,
}

/// Returns the standard steady clock time point.
pub fn steady_clock_time_point() -> crate::Result<SteadyClockTimePoint> {
    let mut raw: sys::TimeSteadyClockTimePoint = unsafe { mem::zeroed() };
    let res = unsafe { sys::timeGetStandardSteadyClockTimePoint(&mut raw) };
    crate::result::check(res)?;
    Ok(SteadyClockTimePoint {
        time_point: raw.time_point,
        source_id: raw.source_id.uuid,
    })
}

/// Returns the device location name.
pub fn device_location_name() -> crate::Result<LocationName> {
    let mut raw: sys::TimeLocationName = unsafe { mem::zeroed() };
    let res = unsafe { sys::timeGetDeviceLocationName(&mut raw) };
    crate::result::check(res)?;
    Ok(LocationName { raw })
}

/// Sets the device location name.
pub fn set_device_location_name(name: &LocationName) -> crate::Result<()> {
    // SAFETY: `name.raw` is a valid libnx location name.
    let res = unsafe { sys::timeSetDeviceLocationName(&name.raw) };
    crate::result::check(res)
}

/// Returns the total number of location names.
pub fn total_location_name_count() -> crate::Result<u32> {
    let mut count: sys::s32 = 0;
    let res = unsafe { sys::timeGetTotalLocationNameCount(&mut count) };
    crate::result::check(res)?;
    Ok(count.max(0) as u32)
}

/// Loads a page of location names starting at `index` into `out`.
///
/// Calls `timeLoadLocationNameList`. Returns the number of entries
/// written, at most `out.len()`.
pub fn load_location_name_list(index: i32, out: &mut [LocationName]) -> crate::Result<usize> {
    let mut count: sys::s32 = 0;
    let max = out.len().min(i32::MAX as usize) as sys::s32;
    // SAFETY: `LocationName` is `#[repr(transparent)]` around the libnx
    // struct, `out` is writable for `max` entries, and `count` is writable.
    let res = unsafe {
        sys::timeLoadLocationNameList(
            index as sys::s32,
            out.as_mut_ptr().cast::<sys::TimeLocationName>(),
            max,
            &mut count,
        )
    };
    crate::result::check(res)?;
    Ok((count.max(0) as usize).min(out.len()))
}

/// Loads the time zone rule for `name`.
pub fn load_time_zone_rule(name: &LocationName) -> crate::Result<TimeZoneRule> {
    let mut raw: sys::TimeZoneRule = unsafe { mem::zeroed() };
    let res = unsafe { sys::timeLoadTimeZoneRule(&name.raw, &mut raw) };
    crate::result::check(res)?;
    Ok(TimeZoneRule { raw })
}

/// Converts `timestamp` to calendar time with `rule`.
///
/// Calls `timeToCalendarTime` and returns the calendar time together
/// with its additional time zone information.
pub fn to_calendar_time(
    rule: &TimeZoneRule,
    timestamp: u64,
) -> crate::Result<(CalendarTime, CalendarAdditionalInfo)> {
    let mut caltime: sys::TimeCalendarTime = unsafe { mem::zeroed() };
    let mut info: sys::TimeCalendarAdditionalInfo = unsafe { mem::zeroed() };
    let res = unsafe { sys::timeToCalendarTime(&rule.raw, timestamp, &mut caltime, &mut info) };
    crate::result::check(res)?;
    Ok((
        calendar_from_raw(&caltime),
        CalendarAdditionalInfo::from_raw(&info),
    ))
}

/// Converts `timestamp` to local calendar time and additional info using the
/// console's current time zone rule.
pub fn calendar_time_with_info(
    timestamp: u64,
) -> crate::Result<(CalendarTime, CalendarAdditionalInfo)> {
    let mut caltime: sys::TimeCalendarTime = unsafe { mem::zeroed() };
    let mut info: sys::TimeCalendarAdditionalInfo = unsafe { mem::zeroed() };
    let res = unsafe { sys::timeToCalendarTimeWithMyRule(timestamp, &mut caltime, &mut info) };
    crate::result::check(res)?;
    Ok((
        calendar_from_raw(&caltime),
        CalendarAdditionalInfo::from_raw(&info),
    ))
}

fn calendar_from_raw(raw: &sys::TimeCalendarTime) -> CalendarTime {
    CalendarTime {
        year: raw.year,
        month: raw.month,
        day: raw.day,
        hour: raw.hour,
        minute: raw.minute,
        second: raw.second,
    }
}

/// Converts calendar time to POSIX timestamps with `rule` into `out`.
///
/// Calls `timeToPosixTime`. An ambiguous local time can produce more
/// than one timestamp. Returns the number of timestamps written, at most
/// `out.len()`.
///
/// # Panics
///
/// Panics if `out` is empty.
pub fn to_posix_time(
    rule: &TimeZoneRule,
    time: &CalendarTime,
    out: &mut [u64],
) -> crate::Result<usize> {
    assert!(!out.is_empty(), "output timestamp buffer must not be empty");
    let raw = time.to_raw();
    let mut count: sys::s32 = 0;
    let max = out.len().min(i32::MAX as usize) as sys::s32;
    let res = unsafe { sys::timeToPosixTime(&rule.raw, &raw, out.as_mut_ptr(), max, &mut count) };
    crate::result::check(res)?;
    Ok((count.max(0) as usize).min(out.len()))
}

/// Converts calendar time to POSIX timestamps into `out` using the console's
/// current time zone rule.
///
/// Calls `timeToPosixTimeWithMyRule`. An ambiguous local time can
/// produce more than one timestamp. Returns the number of timestamps written,
/// at most `out.len()`.
///
/// # Panics
///
/// Panics if `out` is empty.
pub fn to_posix_time_with_my_rule(time: &CalendarTime, out: &mut [u64]) -> crate::Result<usize> {
    assert!(!out.is_empty(), "output timestamp buffer must not be empty");
    let raw = time.to_raw();
    let mut count: sys::s32 = 0;
    let max = out.len().min(i32::MAX as usize) as sys::s32;
    let res = unsafe { sys::timeToPosixTimeWithMyRule(&raw, out.as_mut_ptr(), max, &mut count) };
    crate::result::check(res)?;
    Ok((count.max(0) as usize).min(out.len()))
}

/// Exit time. Used automatically during app startup.
///
/// Calls `timeExit`.
pub fn exit() {
    unsafe { sys::timeExit() };
}

/// Gets the Service object for the actual time service session.
///
/// Calls `timeGetServiceSession`.
pub fn service_session() -> *mut sys::Service {
    unsafe { sys::timeGetServiceSession() }
}

/// Gets the Service object for ISteadyClock.
///
/// Calls `timeGetServiceSession_SteadyClock`.
pub fn service_session_steady_clock() -> *mut sys::Service {
    unsafe { sys::timeGetServiceSession_SteadyClock() }
}

/// Gets the Service object for ISystemClock with the specified `TimeType`. This will return
/// NULL when the type is invalid.
///
/// Calls `timeGetServiceSession_SystemClock`.
pub fn service_session_system_clock(type_: sys::TimeType) -> *mut sys::Service {
    unsafe { sys::timeGetServiceSession_SystemClock(type_) }
}

/// Gets the Service object for ITimeZoneService.
///
/// Calls `timeGetServiceSession_TimeZoneService`.
pub fn service_session_time_zone_service() -> *mut sys::Service {
    unsafe { sys::timeGetServiceSession_TimeZoneService() }
}

/// 6.0.0+ Gets the address of the SharedMemory.
///
/// Calls `timeGetSharedmemAddr`.
pub fn sharedmem_addr() -> *mut core::ffi::c_void {
    unsafe { sys::timeGetSharedmemAddr() }
}

/// Gets the timepoint for the standard steady clock.
///
/// Calls `timeGetStandardSteadyClockTimePoint`.
pub fn standard_steady_clock_time_point() -> crate::Result<sys::TimeSteadyClockTimePoint> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out: sys::TimeSteadyClockTimePoint = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::timeGetStandardSteadyClockTimePoint(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Initialize time. Used automatically during app startup.
///
/// Calls `timeInitialize`.
pub fn initialize() -> crate::Result<()> {
    let res = unsafe { sys::timeInitialize() };
    crate::result::check(res)
}
