//! Small kernel syscall wrappers from `switch/kernel/svc.h`.
//!
//! These helpers cover sleeping, debug output, and `svcGetInfo`. No service
//! guard is needed.

use nxrs_sys as sys;

/// Sleeps for `ns` nanoseconds on the calling thread.
///
/// Calls `svcSleepThread`. Values larger than `i64::MAX` are clamped.
pub fn sleep(ns: u64) {
    let ns = ns.min(i64::MAX as u64) as sys::s64;
    unsafe { sys::svcSleepThread(ns) }
}

/// Writes `text` to the debug output.
///
/// Calls `svcOutputDebugString`. The text is used only for the duration
/// of the call.
pub fn debug_output(text: &str) -> crate::Result<()> {
    let len = text.len().min(u64::MAX as usize) as u64;
    let res = unsafe { sys::svcOutputDebugString(text.as_ptr().cast(), len) };
    crate::result::check(res)
}

/// Reads kernel information for `id0`, `handle`, and `id1`.
///
/// Calls `svcGetInfo`. Pass `handle` 0 when the info id does not use a
/// handle. Returns the value written by the kernel.
pub fn get_info(id0: u32, handle: u32, id1: u64) -> crate::Result<u64> {
    let mut out = 0u64;
    // handle.
    let res = unsafe { sys::svcGetInfo(&mut out, id0, handle, id1) };
    crate::result::check(res)?;
    Ok(out)
}
