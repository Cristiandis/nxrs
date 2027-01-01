//! CPU and GPU performance settings (`apm`).
//!
//! [`Apm`] reads and changes the performance configuration of each mode.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::apm::Apm;
//!
//! let service = Apm::open()?.expect("apm is already open");
//! # drop(service);
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

/// An exclusive guard for the `apm` service.
pub struct Apm {
    _private: (),
}

impl Apm {
    /// Opens the service.
    ///
    /// Returns `None` when another [`Apm`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only guard.
        let res = unsafe { sys::apmInitialize() };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Returns the current performance mode.
    pub fn performance_mode(&self) -> crate::Result<PerformanceMode> {
        let mut out: sys::ApmPerformanceMode = 0;
        // SAFETY: the service is open and `out` is writable.
        crate::result::check(unsafe { sys::apmGetPerformanceMode(&mut out) })?;
        Ok(PerformanceMode::from_raw(out))
    }

    /// Returns the performance configuration id that `mode` uses.
    pub fn performance_configuration(&self, mode: PerformanceMode) -> crate::Result<u32> {
        let mut out: u32 = 0;
        // SAFETY: the service is open and `out` is writable.
        crate::result::check(unsafe { sys::apmGetPerformanceConfiguration(mode.raw(), &mut out) })?;
        Ok(out)
    }

    /// Sets the performance configuration id that `mode` uses.
    pub fn set_performance_configuration(
        &self,
        mode: PerformanceMode,
        configuration: u32,
    ) -> crate::Result<()> {
        // SAFETY: the service is open and the arguments are plain values.
        crate::result::check(unsafe {
            sys::apmSetPerformanceConfiguration(mode.raw(), configuration)
        })
    }
}

impl Drop for Apm {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open service.
        unsafe { sys::apmExit() };
        OPEN.release();
    }
}

/// How the console is running.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum PerformanceMode {
    /// No valid mode.
    Invalid,
    /// Handheld performance.
    Normal,
    /// Docked performance.
    Boost,
    /// A value this wrapper does not know.
    Other(sys::ApmPerformanceMode),
}

impl PerformanceMode {
    fn from_raw(raw: sys::ApmPerformanceMode) -> Self {
        match raw {
            sys::ApmPerformanceMode_ApmPerformanceMode_Invalid => Self::Invalid,
            sys::ApmPerformanceMode_ApmPerformanceMode_Normal => Self::Normal,
            sys::ApmPerformanceMode_ApmPerformanceMode_Boost => Self::Boost,
            other => Self::Other(other),
        }
    }

    fn raw(self) -> sys::ApmPerformanceMode {
        match self {
            Self::Invalid => sys::ApmPerformanceMode_ApmPerformanceMode_Invalid,
            Self::Normal => sys::ApmPerformanceMode_ApmPerformanceMode_Normal,
            Self::Boost => sys::ApmPerformanceMode_ApmPerformanceMode_Boost,
            Self::Other(other) => other,
        }
    }
}
