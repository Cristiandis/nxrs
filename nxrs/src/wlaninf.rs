//! Wi-Fi state (`wlan:inf`, system versions 1.0.0 to 14.1.2).
//!
//! [`WlanInf`] reports the connection state and signal strength.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::wlaninf::WlanInf;
//!
//! let service = WlanInf::open()?.expect("wlaninf is already open");
//! # drop(service);
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

/// An exclusive guard for the `wlaninf` service.
pub struct WlanInf {
    _private: (),
}

impl WlanInf {
    /// Opens the service.
    ///
    /// Returns `None` when another [`WlanInf`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only guard.
        let res = unsafe { sys::wlaninfInitialize() };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Returns the connection state.
    pub fn state(&self) -> crate::Result<WlanState> {
        let mut out: sys::WlanInfState = 0;
        // SAFETY: the service is open and `out` is writable.
        crate::result::check(unsafe { sys::wlaninfGetState(&mut out) })?;
        Ok(WlanState::from_raw(out))
    }

    /// Returns the signal strength, from -30 (very good) to -90 (barely
    /// connected).
    pub fn rssi(&self) -> crate::Result<i32> {
        let mut out: i32 = 0;
        // SAFETY: the service is open and `out` is writable.
        crate::result::check(unsafe { sys::wlaninfGetRSSI(&mut out) })?;
        Ok(out)
    }
}

impl Drop for WlanInf {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open service.
        unsafe { sys::wlaninfExit() };
        OPEN.release();
    }
}

/// Wi-Fi connection state.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum WlanState {
    /// Wi-Fi is off or not connected.
    NotConnected,
    /// A connection is being made.
    Connecting,
    /// Wi-Fi is connected.
    Connected,
    /// A value this wrapper does not know.
    Other(sys::WlanInfState),
}

impl WlanState {
    fn from_raw(raw: sys::WlanInfState) -> Self {
        match raw {
            sys::WlanInfState_WlanInfState_NotConnected => Self::NotConnected,
            sys::WlanInfState_WlanInfState_Connecting => Self::Connecting,
            sys::WlanInfState_WlanInfState_Connected => Self::Connected,
            other => Self::Other(other),
        }
    }
}
