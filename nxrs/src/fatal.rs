//! Fatal error wrappers from `switch/services/fatal.h`.
//!
//! These functions hand an error to the system fatal handler. They do not
//! return in the usual case.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::fatal;
//!
//! fatal::throw(0x0000000000000000);
//! ```

use nxrs_sys as sys;

/// Throws a fatal error with `code`.
pub fn throw(code: u32) -> ! {
    // SAFETY: libnx does not return from this call.
    unsafe { sys::fatalThrow(code as sys::Result) }
}

/// Throws a fatal error with `code` and `policy`.
pub fn throw_with_policy(code: u32, policy: sys::FatalPolicy) {
    unsafe {
        sys::fatalThrowWithPolicy(code as sys::Result, policy);
    }
}

/// Throws a fatal error with `code`, `policy`, and CPU `context`.
pub fn throw_with_context(code: u32, policy: sys::FatalPolicy, context: &sys::FatalCpuContext) {
    unsafe {
        sys::fatalThrowWithContext(code as sys::Result, policy, context as *const _ as *mut _);
    }
}
