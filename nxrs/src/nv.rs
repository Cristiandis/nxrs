//! NVIDIA driver service wrappers from `switch/services/nv.h`.
//!
//! [`Nv`] is an exclusive guard for the global `nv` service. The ioctl
//! methods take byte slices for the driver arguments. The caller must give a
//! buffer with the size that the ioctl request expects.
//!
//! Events that the service hands out are returned as owned
//! [`Event`](crate::sync::Event) values.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::nv::Nv;
//!
//! let nv = Nv::open()?.expect("nv already open");
//! let rc = nv.convert_error(0)?;
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use core::ffi::CStr;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

/// An exclusive guard for the global `nv` service.
pub struct Nv {
    _private: (),
}

impl Nv {
    /// Initializes the `nv` service.
    ///
    /// Returns `None` when another [`Nv`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only `nv` guard.
        let res = unsafe { sys::nvInitialize() };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Opens a device path and returns the file descriptor.
    pub fn open_device(&self, devicepath: &CStr) -> crate::Result<u32> {
        let mut fd: u32 = 0;
        let res = unsafe { sys::nvOpen(&mut fd, devicepath.as_ptr()) };
        crate::result::check(res)?;
        Ok(fd)
    }

    /// Runs an ioctl with a mutable argument buffer.
    ///
    /// The buffer must be at least as large as the size encoded in `request`.
    ///
    /// # Panics
    ///
    /// Panics if `argp` is shorter than the size encoded in `request`.
    pub fn ioctl(&self, fd: u32, request: u32, argp: &mut [u8]) -> crate::Result<()> {
        let expected = ((request >> 16) & 0x3fff) as usize;
        assert!(
            argp.len() >= expected,
            "ioctl argument buffer is smaller than the size encoded in the request"
        );
        let res = unsafe { sys::nvIoctl(fd, request, argp.as_mut_ptr().cast()) };
        crate::result::check(res)
    }

    /// Runs an ioctl with an input buffer.
    ///
    /// `argp` must be at least as large as the size encoded in `request`.
    ///
    /// # Panics
    ///
    /// Panics if `argp` is shorter than the size encoded in `request`.
    pub fn ioctl2(
        &self,
        fd: u32,
        request: u32,
        argp: &mut [u8],
        inbuf: &[u8],
    ) -> crate::Result<()> {
        let expected = ((request >> 16) & 0x3fff) as usize;
        assert!(
            argp.len() >= expected,
            "ioctl argument buffer is smaller than the size encoded in the request"
        );
        let res = unsafe {
            sys::nvIoctl2(
                fd,
                request,
                argp.as_mut_ptr().cast(),
                inbuf.as_ptr().cast(),
                inbuf.len(),
            )
        };
        crate::result::check(res)
    }

    /// Runs an ioctl with an output buffer.
    ///
    /// `argp` must be at least as large as the size encoded in `request`.
    ///
    /// # Panics
    ///
    /// Panics if `argp` is shorter than the size encoded in `request`.
    pub fn ioctl3(
        &self,
        fd: u32,
        request: u32,
        argp: &mut [u8],
        outbuf: &mut [u8],
    ) -> crate::Result<()> {
        let expected = ((request >> 16) & 0x3fff) as usize;
        assert!(
            argp.len() >= expected,
            "ioctl argument buffer is smaller than the size encoded in the request"
        );
        let res = unsafe {
            sys::nvIoctl3(
                fd,
                request,
                argp.as_mut_ptr().cast(),
                outbuf.as_mut_ptr().cast(),
                outbuf.len(),
            )
        };
        crate::result::check(res)
    }

    /// Closes a file descriptor.
    pub fn close(&self, fd: u32) -> crate::Result<()> {
        let res = unsafe { sys::nvClose(fd) };
        crate::result::check(res)
    }

    /// Converts a driver return code to a libnx result.
    pub fn convert_error(&self, rc: i32) -> crate::Result<()> {
        let res = unsafe { sys::nvConvertError(rc) };
        crate::result::check(res)
    }
}

impl Drop for Nv {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `nv` service.
        unsafe {
            sys::nvExit();
        }
        OPEN.release();
    }
}

impl Nv {
    /// Gets the Service object for the actual nvdrv* service session.
    ///
    /// Calls `nvGetServiceSession`.
    pub fn service_session(&self) -> *mut sys::Service {
        unsafe { sys::nvGetServiceSession() }
    }

    /// Queries event.
    ///
    /// Calls `nvQueryEvent`.
    pub fn query_event(
        &self,
        fd: sys::u32_,
        event_id: sys::u32_,
        event_out: &mut sys::Event,
    ) -> crate::Result<()> {
        let res = unsafe { sys::nvQueryEvent(fd, event_id, event_out) };
        crate::result::check(res)
    }
}
