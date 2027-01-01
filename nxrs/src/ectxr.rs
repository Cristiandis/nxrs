//! Error context reader (`ectx:r`).
//!
//! [`EctxR`] reads extra details about a past error.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::ectxr::EctxR;
//!
//! let service = EctxR::open()?.expect("ectxr is already open");
//! # drop(service);
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

/// An exclusive guard for the `ectxr` service.
pub struct EctxR {
    _private: (),
}

impl EctxR {
    /// Opens the service.
    ///
    /// Returns `None` when another [`EctxR`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only guard.
        let res = unsafe { sys::ectxrInitialize() };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Reads the context of `error` into `out`.
    pub fn pull_context(
        &self,
        out: &mut [u8],
        descriptor: u32,
        error: crate::Error,
    ) -> crate::Result<PulledContext> {
        let (mut value, mut total_size, mut size) = (0, 0, 0);
        // SAFETY: `out` is writable for its length and the service is open.
        let res = unsafe {
            sys::ectxrPullContext(
                &mut value,
                &mut total_size,
                &mut size,
                out.as_mut_ptr().cast(),
                out.len(),
                descriptor,
                error.raw(),
            )
        };
        crate::result::check(res)?;
        Ok(PulledContext {
            value,
            total_size,
            size,
        })
    }
}

impl Drop for EctxR {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open service.
        unsafe { sys::ectxrExit() };
        OPEN.release();
    }
}

/// The sizes returned by [`EctxR::pull_context`].
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct PulledContext {
    /// The first output value. libnx does not document its meaning.
    pub value: i32,
    /// The full size of the context in bytes.
    pub total_size: u32,
    /// How many bytes were written.
    pub size: u32,
}
