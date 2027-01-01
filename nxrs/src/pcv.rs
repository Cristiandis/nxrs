//! Power control wrappers from `switch/services/pcv.h`.
//!
//! [`Pcv`] is an exclusive guard for the `pcv` service.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::pcv::Pcv;
//!
//! if let Some(pcv) = Pcv::open()? {
//!     let rate = pcv.clock_rate(nxrs_sys::PcvModule_PcvModule_CpuBus)?;
//! #   let _ = rate;
//! }
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

/// An exclusive guard for the global `pcv` service.
pub struct Pcv {
    _private: (),
}

impl Pcv {
    /// Initializes the `pcv` service.
    ///
    /// Returns `None` when another [`Pcv`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only `pcv` guard.
        let res = unsafe { sys::pcvInitialize() };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Returns the module id for `module`.
    pub fn module_id(&self, module: sys::PcvModule) -> crate::Result<sys::PcvModuleId> {
        let mut out: sys::PcvModuleId = 0;
        let res = unsafe { sys::pcvGetModuleId(&mut out, module) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns the clock rate for `module`.
    pub fn clock_rate(&self, module: sys::PcvModule) -> crate::Result<u32> {
        let mut out = 0u32;
        let res = unsafe { sys::pcvGetClockRate(module, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Sets the clock rate for `module`.
    pub fn set_clock_rate(&self, module: sys::PcvModule, hz: u32) -> crate::Result<()> {
        let res = unsafe { sys::pcvSetClockRate(module, hz) };
        crate::result::check(res)
    }

    /// Enables or disables voltage for `power_domain`.
    pub fn set_voltage_enabled(&self, power_domain: u32, state: bool) -> crate::Result<()> {
        let res = unsafe { sys::pcvSetVoltageEnabled(power_domain, state) };
        crate::result::check(res)
    }

    /// Returns whether voltage is enabled for `power_domain`.
    pub fn voltage_enabled(&self, power_domain: u32) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::pcvGetVoltageEnabled(&mut out, power_domain) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Lists possible clock rates into `rates`.
    ///
    /// Returns the list type and the number of entries written.
    pub fn possible_clock_rates(
        &self,
        module: sys::PcvModule,
        rates: &mut [u32],
    ) -> crate::Result<(sys::PcvClockRatesListType, usize)> {
        let max_count = rates.len().min(i32::MAX as usize) as sys::s32;
        let mut out_type: sys::PcvClockRatesListType = 0;
        let mut out_count: sys::s32 = 0;
        let res = unsafe {
            sys::pcvGetPossibleClockRates(
                module,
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

impl Drop for Pcv {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `pcv` service.
        unsafe {
            sys::pcvExit();
        }
        OPEN.release();
    }
}

impl Pcv {
    /// Gets the Service object for the actual pcv service session.
    ///
    /// Calls `pcvGetServiceSession`.
    pub fn service_session(&self) -> *mut sys::Service {
        unsafe { sys::pcvGetServiceSession() }
    }
}
