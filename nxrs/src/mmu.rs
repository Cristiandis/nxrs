//! Clock requests for memory and video hardware (`mm:u`).
//!
//! [`Mmu`] opens a [`Request`] that asks for a minimum clock speed.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::mmu::Mmu;
//!
//! let service = Mmu::open()?.expect("mmu is already open");
//! # drop(service);
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

/// An exclusive guard for the `mmu` service.
pub struct Mmu {
    _private: (),
}

impl Mmu {
    /// Opens the service.
    ///
    /// Returns `None` when another [`Mmu`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only guard.
        let res = unsafe { sys::mmuInitialize() };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Opens a clock request for `module`.
    pub fn request(&self, module: Module, autoclear: bool) -> crate::Result<Request<'_>> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut raw: sys::MmuRequest = unsafe { core::mem::zeroed() };
        // SAFETY: `raw` is writable and the service is open. The system
        // ignores the third argument.
        let res = unsafe { sys::mmuRequestInitialize(&mut raw, module.raw(), 0, autoclear) };
        crate::result::check(res)?;
        Ok(Request {
            raw,
            _guard: core::marker::PhantomData,
        })
    }
}

impl Drop for Mmu {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open service.
        unsafe { sys::mmuExit() };
        OPEN.release();
    }
}

/// Hardware whose clock can be requested.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Module {
    /// Main memory.
    Ram,
    /// Video encoder.
    Nvenc,
    /// Video decoder.
    Nvdec,
    /// JPEG decoder.
    Nvjpg,
}

impl Module {
    fn raw(self) -> sys::MmuModuleId {
        match self {
            Self::Ram => sys::MmuModuleId_MmuModuleId_Ram,
            Self::Nvenc => sys::MmuModuleId_MmuModuleId_Nvenc,
            Self::Nvdec => sys::MmuModuleId_MmuModuleId_Nvdec,
            Self::Nvjpg => sys::MmuModuleId_MmuModuleId_Nvjpg,
        }
    }
}

/// An open clock request. Dropping it ends the request.
pub struct Request<'a> {
    raw: sys::MmuRequest,
    _guard: core::marker::PhantomData<&'a Mmu>,
}

impl Request<'_> {
    /// Returns the current clock speed in hertz.
    pub fn get(&self) -> crate::Result<u32> {
        let mut out = 0;
        // SAFETY: the request is open and `out` is writable.
        crate::result::check(unsafe { sys::mmuRequestGet(&self.raw, &mut out) })?;
        Ok(out)
    }

    /// Requests a clock speed in hertz and waits until it is set.
    ///
    /// `timeout` is passed to the system unchanged; `-1` waits forever.
    pub fn set_and_wait(&self, freq_hz: u32, timeout: i32) -> crate::Result<()> {
        // SAFETY: the request is open.
        crate::result::check(unsafe { sys::mmuRequestSetAndWait(&self.raw, freq_hz, timeout) })
    }
}

impl Drop for Request<'_> {
    fn drop(&mut self) {
        // SAFETY: this value owns the open request.
        let _ = unsafe { sys::mmuRequestFinalize(&self.raw) };
    }
}
