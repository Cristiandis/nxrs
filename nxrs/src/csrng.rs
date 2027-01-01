//! Cryptographically secure random numbers (`csrng`).
//!
//! [`Csrng`] reads random bytes from the system. [`crate::random`] is faster
//! and needs no service.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::csrng::Csrng;
//!
//! let service = Csrng::open()?.expect("csrng is already open");
//! # drop(service);
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

/// An exclusive guard for the `csrng` service.
pub struct Csrng {
    _private: (),
}

impl Csrng {
    /// Opens the service.
    ///
    /// Returns `None` when another [`Csrng`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only guard.
        let res = unsafe { sys::csrngInitialize() };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Fills `out` with random bytes.
    pub fn random_bytes(&self, out: &mut [u8]) -> crate::Result<()> {
        // SAFETY: `out` is writable for its length and the service is open.
        let res = unsafe { sys::csrngGetRandomBytes(out.as_mut_ptr().cast(), out.len()) };
        crate::result::check(res)
    }
}

impl Drop for Csrng {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open service.
        unsafe { sys::csrngExit() };
        OPEN.release();
    }
}
