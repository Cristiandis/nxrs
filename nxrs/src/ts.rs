//! Temperature sensor service wrappers from `switch/services/ts.h`.
//!
//! [`Ts`] is an exclusive guard for the global `ts` service. [`Session`]
//! wraps a temperature sensor session and closes in `Drop`.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::ts::Ts;
//!
//! let ts = Ts::open()?.expect("ts already open");
//! let temp = ts.temperature_millic(nxrs_sys::TsLocation_TsLocation_Internal)?;
//! # let _ = temp;
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use core::marker::PhantomData;
use core::mem;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

/// An exclusive guard for the global `ts` service.
pub struct Ts {
    _private: (),
}

impl Ts {
    /// Initializes the `ts` service.
    ///
    /// Returns `None` when another [`Ts`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only `ts` guard.
        let res = unsafe { sys::tsInitialize() };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Gets the temperature range for `location`.
    ///
    /// Returns the minimum and maximum temperature.
    pub fn temperature_range(&self, location: sys::TsLocation) -> crate::Result<(i32, i32)> {
        let mut min: i32 = 0;
        let mut max: i32 = 0;
        let res = unsafe { sys::tsGetTemperatureRange(location, &mut min, &mut max) };
        crate::result::check(res)?;
        Ok((min, max))
    }

    /// Gets the temperature for `location`.
    pub fn temperature(&self, location: sys::TsLocation) -> crate::Result<i32> {
        let mut out: i32 = 0;
        let res = unsafe { sys::tsGetTemperature(location, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the temperature in millidegrees Celsius for `location`.
    pub fn temperature_millic(&self, location: sys::TsLocation) -> crate::Result<i32> {
        let mut out: i32 = 0;
        let res = unsafe { sys::tsGetTemperatureMilliC(location, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Opens a temperature sensor session.
    pub fn open_session(&self, device_code: u32) -> crate::Result<Session<'_>> {
        let mut raw: sys::TsSession = unsafe { mem::zeroed() };
        let res = unsafe { sys::tsOpenSession(&mut raw, device_code) };
        crate::result::check(res)?;
        Ok(Session {
            raw,
            _guard: PhantomData,
        })
    }
}

impl Drop for Ts {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `ts` service.
        unsafe {
            sys::tsExit();
        }
        OPEN.release();
    }
}

/// An owned temperature sensor session.
pub struct Session<'a> {
    raw: sys::TsSession,
    _guard: PhantomData<&'a Ts>,
}

impl Session<'_> {
    /// Gets the session temperature in degrees Celsius.
    pub fn temperature(&mut self) -> crate::Result<f32> {
        let mut out: f32 = 0.0;
        let res = unsafe { sys::tsSessionGetTemperature(&mut self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }
}

impl Drop for Session<'_> {
    fn drop(&mut self) {
        // SAFETY: this value owns the session.
        unsafe {
            sys::tsSessionClose(&mut self.raw);
        }
    }
}

impl Ts {
    /// Gets the Service for ts.
    ///
    /// Calls `tsGetServiceSession`.
    pub fn service_session(&self) -> *mut sys::Service {
        unsafe { sys::tsGetServiceSession() }
    }
}
