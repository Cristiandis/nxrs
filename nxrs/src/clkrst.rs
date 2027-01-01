//! Clock and reset session wrappers from `switch/services/clkrst.h`.
//!
//! [`Clkrst`] is an exclusive guard for the `clkrst` service. Each
//! [`Session`] opens a module session and closes it in `Drop`.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::clkrst::Clkrst;
//!
//! if let Some(clkrst) = Clkrst::open()? {
//!     let session = clkrst.open_session(module_id, 3)?;
//!     let rate = session.clock_rate()?;
//! #   let _ = rate;
//! }
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use core::marker::PhantomData;
use core::mem;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

/// An exclusive guard for the global `clkrst` service.
pub struct Clkrst {
    _private: (),
}

impl Clkrst {
    /// Initializes the `clkrst` service.
    ///
    /// Returns `None` when another [`Clkrst`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only `clkrst` guard.
        let res = unsafe { sys::clkrstInitialize() };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Opens a clock session for `module_id`.
    ///
    /// libnx does not know what `unknown` means.
    pub fn open_session(
        &self,
        module_id: sys::PcvModuleId,
        unknown: u32,
    ) -> crate::Result<Session<'_>> {
        let mut raw: sys::ClkrstSession = unsafe { mem::zeroed() };
        let res = unsafe { sys::clkrstOpenSession(&mut raw, module_id, unknown) };
        crate::result::check(res)?;
        Ok(Session {
            raw,
            _guard: PhantomData,
        })
    }
}

impl Drop for Clkrst {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `clkrst` service.
        unsafe {
            sys::clkrstExit();
        }
        OPEN.release();
    }
}

/// A clock and reset module session.
pub struct Session<'a> {
    raw: sys::ClkrstSession,
    _guard: PhantomData<&'a Clkrst>,
}

impl Session<'_> {
    /// Sets the clock rate.
    pub fn set_clock_rate(&mut self, hz: u32) -> crate::Result<()> {
        // SAFETY: the session is open.
        let res = unsafe { sys::clkrstSetClockRate(&mut self.raw as *mut _, hz) };
        crate::result::check(res)
    }

    /// Returns the clock rate.
    pub fn clock_rate(&mut self) -> crate::Result<u32> {
        let mut out = 0u32;
        let res = unsafe { sys::clkrstGetClockRate(&mut self.raw as *mut _, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Lists possible clock rates into `rates`.
    ///
    /// Returns the list type and the number of entries written.
    pub fn possible_clock_rates(
        &mut self,
        rates: &mut [u32],
    ) -> crate::Result<(sys::PcvClockRatesListType, usize)> {
        let max_count = rates.len().min(i32::MAX as usize) as sys::s32;
        let mut out_type: sys::PcvClockRatesListType = 0;
        let mut out_count: sys::s32 = 0;
        let res = unsafe {
            sys::clkrstGetPossibleClockRates(
                &mut self.raw as *mut _,
                rates.as_mut_ptr(),
                max_count,
                &mut out_type,
                &mut out_count,
            )
        };
        crate::result::check(res)?;
        Ok((out_type, out_count.max(0) as usize))
    }
}

impl Drop for Session<'_> {
    fn drop(&mut self) {
        // SAFETY: this session owns the open clock session.
        unsafe {
            sys::clkrstCloseSession(&mut self.raw as *mut _);
        }
    }
}

impl Clkrst {
    /// Gets the Service object for the actual clkrst service session.
    ///
    /// Calls `clkrstGetServiceSession`.
    pub fn service_session(&self) -> *mut sys::Service {
        unsafe { sys::clkrstGetServiceSession() }
    }
}
