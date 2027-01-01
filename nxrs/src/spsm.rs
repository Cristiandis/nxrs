//! System power state (`spsm`).
//!
//! [`Spsm`] can turn the console off, so save your data before you use it.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::spsm::Spsm;
//!
//! let service = Spsm::open()?.expect("spsm is already open");
//! # drop(service);
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

/// An exclusive guard for the `spsm` service.
pub struct Spsm {
    _private: (),
}

impl Spsm {
    /// Opens the service.
    ///
    /// Returns `None` when another [`Spsm`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only guard.
        let res = unsafe { sys::spsmInitialize() };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Turns the console off, or restarts it when `reboot` is `true`.
    pub fn shutdown(&self, reboot: bool) -> crate::Result<()> {
        // SAFETY: the service is open and the arguments are plain values.
        crate::result::check(unsafe { sys::spsmShutdown(reboot) })
    }

    /// Puts the system into its error state.
    pub fn put_error_state(&self) -> crate::Result<()> {
        // SAFETY: the service is open and the arguments are plain values.
        crate::result::check(unsafe { sys::spsmPutErrorState() })
    }
}

impl Drop for Spsm {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open service.
        unsafe { sys::spsmExit() };
        OPEN.release();
    }
}
