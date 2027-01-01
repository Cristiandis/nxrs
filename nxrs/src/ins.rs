//! Input service wrappers from `switch/services/ins.h`.
//!
//! [`Insr`] is an exclusive guard for the global `insr` service. [`Inss`] is
//! an exclusive guard for the global `inss` service.
//! Events that the service hands out are returned as owned
//! [`Event`](crate::sync::Event) values.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::ins::Insr;
//!
//! let insr = Insr::open()?.expect("insr already open");
//! let tick = insr.last_tick(0)?;
//! # let _ = tick;
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use nxrs_sys as sys;

static INSR_OPEN: Guard = Guard::new();
static INSS_OPEN: Guard = Guard::new();

/// An exclusive guard for the global `insr` service.
pub struct Insr {
    _private: (),
}

impl Insr {
    /// Initializes the `insr` service.
    ///
    /// Returns `None` when another [`Insr`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !INSR_OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only `insr` guard.
        let res = unsafe { sys::insrInitialize() };
        if let Err(err) = crate::result::check(res) {
            INSR_OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Gets the last tick for `id`.
    pub fn last_tick(&self, id: u32) -> crate::Result<u64> {
        let mut tick: u64 = 0;
        let res = unsafe { sys::insrGetLastTick(id, &mut tick) };
        crate::result::check(res)?;
        Ok(tick)
    }
}

impl Drop for Insr {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `insr` service.
        unsafe {
            sys::insrExit();
        }
        INSR_OPEN.release();
    }
}

/// An exclusive guard for the global `inss` service.
pub struct Inss {
    _private: (),
}

impl Inss {
    /// Initializes the `inss` service.
    ///
    /// Returns `None` when another [`Inss`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !INSS_OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only `inss` guard.
        let res = unsafe { sys::inssInitialize() };
        if let Err(err) = crate::result::check(res) {
            INSS_OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }
}

impl Drop for Inss {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `inss` service.
        unsafe {
            sys::inssExit();
        }
        INSS_OPEN.release();
    }
}

impl Insr {
    /// Retrieves the event corresponding to the ID.
    ///
    /// The event is only signaled once per second at minimum.
    ///
    /// Calls `insrGetReadableEvent`.
    pub fn readable_event(&self, id: sys::u32_) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::insrGetReadableEvent(id, &mut out) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out) })
    }

    /// Gets the Service object for the actual ins:r service session.
    ///
    /// Calls `insrGetServiceSession`.
    pub fn service_session(&self) -> *mut sys::Service {
        unsafe { sys::insrGetServiceSession() }
    }
}

impl Inss {
    /// Gets the Service object for the actual ins:s service session.
    ///
    /// Calls `inssGetServiceSession`.
    pub fn service_session(&self) -> *mut sys::Service {
        unsafe { sys::inssGetServiceSession() }
    }

    /// Retrieves the event corresponding to the ID.
    ///
    /// The returned event cannot be waited on, only signaled. Clearing is handled by the
    /// service.
    ///
    /// Calls `inssGetWritableEvent`.
    pub fn writable_event(&self, id: sys::u32_) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::inssGetWritableEvent(id, &mut out) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out) })
    }
}
