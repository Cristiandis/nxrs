//! MTP responder service wrappers from `switch/services/capmtp.h`.
//!
//! [`Capmtp`] is an exclusive guard for the global `capmtp` service. The
//! guard borrows the service work buffer until it is dropped.
//! Events that the service hands out are returned as owned
//! [`Event`](crate::sync::Event) values.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::capmtp::Capmtp;
//!
//! let mut work = [0u8; 0x10000];
//! let cstr = c"nxrs";
//! let mtp = Capmtp::open(&mut work, 1, 1, 1, cstr)?.expect("capmtp already open");
//! # let _ = mtp;
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use core::ffi::CStr;
use core::marker::PhantomData;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

/// An exclusive guard for the global `capmtp` service.
pub struct Capmtp<'a> {
    _buffer: PhantomData<&'a mut [u8]>,
}

impl<'a> Capmtp<'a> {
    /// Initializes the `capmtp` service with a work buffer.
    ///
    /// Returns `None` when another [`Capmtp`] guard is already alive.
    pub fn open(
        mem: &'a mut [u8],
        app_count: u32,
        max_img: u32,
        max_vid: u32,
        other_name: &CStr,
    ) -> crate::Result<Option<Self>> {
        if !OPEN.acquire() {
            return Ok(None);
        }
        // C string, and this process holds the only `capmtp` guard.
        let res = unsafe {
            sys::capmtpInitialize(
                mem.as_mut_ptr().cast(),
                mem.len(),
                app_count,
                max_img,
                max_vid,
                other_name.as_ptr(),
            )
        };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self {
            _buffer: PhantomData,
        }))
    }

    /// Starts the command handler.
    pub fn start_command_handler(&self) -> crate::Result<()> {
        let res = unsafe { sys::capmtpStartCommandHandler() };
        crate::result::check(res)
    }

    /// Stops the command handler.
    pub fn stop_command_handler(&self) -> crate::Result<()> {
        let res = unsafe { sys::capmtpStopCommandHandler() };
        crate::result::check(res)
    }

    /// Returns whether the command handler is running.
    pub fn is_running(&self) -> bool {
        unsafe { sys::capmtpIsRunning() }
    }

    /// Returns whether a connection is active.
    pub fn is_connected(&self) -> bool {
        unsafe { sys::capmtpIsConnected() }
    }

    /// Gets the scan error.
    pub fn scan_error(&self) -> crate::Result<()> {
        let res = unsafe { sys::capmtpGetScanError() };
        crate::result::check(res)
    }
}

impl Drop for Capmtp<'_> {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `capmtp` service.
        unsafe {
            sys::capmtpExit();
        }
        OPEN.release();
    }
}

/// Gets the connection event.
///
/// Calls `capmtpGetConnectionEvent`.
pub fn capmtp_get_connection_event() -> *mut sys::Event {
    unsafe { sys::capmtpGetConnectionEvent() }
}

/// Gets the root service session.
///
/// Calls `capmtpGetRootServiceSession`.
pub fn capmtp_get_root_service_session() -> *mut sys::Service {
    unsafe { sys::capmtpGetRootServiceSession() }
}

/// Gets the scan error event.
///
/// Calls `capmtpGetScanErrorEvent`.
pub fn capmtp_get_scan_error_event() -> *mut sys::Event {
    unsafe { sys::capmtpGetScanErrorEvent() }
}

/// Gets the service session.
///
/// Calls `capmtpGetServiceSession`.
pub fn capmtp_get_service_session() -> *mut sys::Service {
    unsafe { sys::capmtpGetServiceSession() }
}
