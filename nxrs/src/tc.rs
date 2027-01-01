//! Temperature control (`tc`).
//!
//! [`Tc`] reads the console temperature and controls the automatic fan.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::tc::Tc;
//!
//! let service = Tc::open()?.expect("tc is already open");
//! # drop(service);
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

/// An exclusive guard for the `tc` service.
pub struct Tc {
    _private: (),
}

impl Tc {
    /// Opens the service.
    ///
    /// Returns `None` when another [`Tc`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only guard.
        let res = unsafe { sys::tcInitialize() };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Lets the system control the fan. This is the default.
    pub fn enable_fan_control(&self) -> crate::Result<()> {
        // SAFETY: the service is open and the arguments are plain values.
        crate::result::check(unsafe { sys::tcEnableFanControl() })
    }

    /// Stops the system from controlling the fan.
    ///
    /// Running without a fan can damage the console. Turn fan control back on
    /// with [`enable_fan_control`](Self::enable_fan_control).
    pub fn disable_fan_control(&self) -> crate::Result<()> {
        // SAFETY: the service is open and the arguments are plain values.
        crate::result::check(unsafe { sys::tcDisableFanControl() })
    }

    /// Returns `true` when the system controls the fan.
    pub fn is_fan_control_enabled(&self) -> crate::Result<bool> {
        let mut out: bool = false;
        // SAFETY: the service is open and `out` is writable.
        crate::result::check(unsafe { sys::tcIsFanControlEnabled(&mut out) })?;
        Ok(out)
    }

    /// Returns the surface temperature in thousandths of a degree Celsius
    /// (5.0.0+).
    pub fn skin_temperature_milli_c(&self) -> crate::Result<i32> {
        let mut out: i32 = 0;
        // SAFETY: the service is open and `out` is writable.
        crate::result::check(unsafe { sys::tcGetSkinTemperatureMilliC(&mut out) })?;
        Ok(out)
    }
}

impl Drop for Tc {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open service.
        unsafe { sys::tcExit() };
        OPEN.release();
    }
}
