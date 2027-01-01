//! Power control (`bpc`): shutdown, reboot and the power button.
//!
//! [`Bpc`] can turn the console off, so save your data before you use it.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::bpc::Bpc;
//!
//! let service = Bpc::open()?.expect("bpc is already open");
//! # drop(service);
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

/// An exclusive guard for the `bpc` service.
pub struct Bpc {
    _private: (),
}

impl Bpc {
    /// Opens the service.
    ///
    /// Returns `None` when another [`Bpc`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only guard.
        let res = unsafe { sys::bpcInitialize() };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Turns the console off.
    pub fn shutdown_system(&self) -> crate::Result<()> {
        // SAFETY: the service is open and the arguments are plain values.
        crate::result::check(unsafe { sys::bpcShutdownSystem() })
    }

    /// Restarts the console.
    pub fn reboot_system(&self) -> crate::Result<()> {
        // SAFETY: the service is open and the arguments are plain values.
        crate::result::check(unsafe { sys::bpcRebootSystem() })
    }

    /// Returns the sleep button state (2.0.0 to 13.2.1 only).
    pub fn sleep_button_state(&self) -> crate::Result<SleepButtonState> {
        let mut out: sys::BpcSleepButtonState = 0;
        // SAFETY: the service is open and `out` is writable.
        crate::result::check(unsafe { sys::bpcGetSleepButtonState(&mut out) })?;
        Ok(SleepButtonState::from_raw(out))
    }

    /// Returns `true` while the power button is pushed (6.0.0+).
    pub fn is_power_button_pushed(&self) -> crate::Result<bool> {
        let mut out: bool = false;
        // SAFETY: the service is open and `out` is writable.
        crate::result::check(unsafe { sys::bpcGetPowerButton(&mut out) })?;
        Ok(out)
    }
}

impl Drop for Bpc {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open service.
        unsafe { sys::bpcExit() };
        OPEN.release();
    }
}

/// Whether the sleep button is held.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum SleepButtonState {
    /// The button is held.
    Held,
    /// The button is released.
    Released,
    /// A value this wrapper does not know.
    Other(sys::BpcSleepButtonState),
}

impl SleepButtonState {
    fn from_raw(raw: sys::BpcSleepButtonState) -> Self {
        match raw {
            sys::BpcSleepButtonState_BpcSleepButtonState_Held => Self::Held,
            sys::BpcSleepButtonState_BpcSleepButtonState_Released => Self::Released,
            other => Self::Other(other),
        }
    }
}
