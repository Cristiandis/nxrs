//! Random numbers from the libnx `random.h` API.
//!
//! libnx seeds its generator from the OS during startup, so these functions
//! need no initialization.
//!
//! # Examples
//!
//! ```rust,ignore
//! let mut key = [0u8; 16];
//! nxrs::random::fill_bytes(&mut key);
//! let nonce = nxrs::random::next_u64();
//! # let _ = nonce;
//! ```

use nxrs_sys as sys;

/// Fills `buf` with random bytes.
pub fn fill_bytes(buf: &mut [u8]) {
    // SAFETY: `buf` is a writable slice and the length comes from that slice.
    unsafe {
        sys::randomGet(buf.as_mut_ptr().cast(), buf.len());
    }
}

/// Returns a random 64-bit value.
pub fn next_u64() -> u64 {
    // SAFETY: `randomGet64` takes no pointers and uses the OS-seeded generator.
    unsafe { sys::randomGet64() }
}
