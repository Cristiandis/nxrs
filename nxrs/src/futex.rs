//! Waiting for an atomic value to change.
//!
//! A futex is the building block for your own locks: a thread sleeps while an
//! [`AtomicU32`] has some value, and another thread changes the value and wakes
//! it. For ready-made locks, see [`crate::sync`].
//!
//! Needs system version 4.0.0 or later.
//!
//! # Examples
//!
//! ```rust,ignore
//! use core::sync::atomic::{AtomicU32, Ordering};
//! use nxrs::futex;
//!
//! static READY: AtomicU32 = AtomicU32::new(0);
//!
//! // One thread waits. Always check the value again after waking up:
//! while READY.load(Ordering::Acquire) == 0 {
//!     futex::wait(&READY, 0, u64::MAX)?;
//! }
//!
//! // Another thread changes the value first and then wakes the waiter:
//! READY.store(1, Ordering::Release);
//! futex::wake_all(&READY)?;
//! # Ok::<(), nxrs::Error>(())
//! ```

use core::sync::atomic::AtomicU32;
use nxrs_sys as sys;

/// Why [`wait`] returned.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum WaitResult {
    /// The thread was woken. This can also happen for no reason, so check the
    /// value again.
    Woken,
    /// The timeout ran out.
    TimedOut,
    /// The value was already different, so the thread did not sleep.
    ValueChanged,
}

fn from_code(code: u32) -> crate::Result<WaitResult> {
    const TIMED_OUT: u32 = crate::Error::kernel(sys::KernelError_TimedOut);
    const CANCELLED: u32 = crate::Error::kernel(sys::KernelError_Cancelled);
    const INVALID_STATE: u32 = crate::Error::kernel(sys::KernelError_InvalidState);
    match code {
        // A cancelled wait is a wakeup without a reason.
        0 | CANCELLED => Ok(WaitResult::Woken),
        TIMED_OUT => Ok(WaitResult::TimedOut),
        INVALID_STATE => Ok(WaitResult::ValueChanged),
        other => crate::result::check(other).map(|()| WaitResult::Woken),
    }
}

/// Sleeps while `value` is `expected`, until another thread wakes this one.
///
/// Comparing and falling asleep is one step, so a wakeup between them is never
/// lost. `timeout_ns` is in nanoseconds, and `u64::MAX` waits forever.
///
/// Calls `svcWaitForAddress`.
pub fn wait(value: &AtomicU32, expected: u32, timeout_ns: u64) -> crate::Result<WaitResult> {
    let timeout =
        i64::try_from(timeout_ns).unwrap_or(if timeout_ns == u64::MAX { -1 } else { i64::MAX });
    // SAFETY: `value` is a live, aligned 32-bit atomic, and the kernel only
    // reads it.
    from_code(unsafe {
        sys::svcWaitForAddress(
            value.as_ptr().cast(),
            sys::ArbitrationType_ArbitrationType_WaitIfEqual,
            expected as i32 as i64,
            timeout,
        )
    })
}

/// Wakes up to `count` threads that [`wait`] on `value`.
///
/// Calls `svcSignalToAddress`.
pub fn wake(value: &AtomicU32, count: u32) -> crate::Result<()> {
    if count == 0 {
        // The kernel would wake every thread.
        return Ok(());
    }
    signal(value, i32::try_from(count).unwrap_or(i32::MAX))
}

/// Wakes one thread that [`wait`]s on `value`.
pub fn wake_one(value: &AtomicU32) -> crate::Result<()> {
    signal(value, 1)
}

/// Wakes every thread that [`wait`]s on `value`.
pub fn wake_all(value: &AtomicU32) -> crate::Result<()> {
    signal(value, -1)
}

fn signal(value: &AtomicU32, count: i32) -> crate::Result<()> {
    // SAFETY: the kernel only uses the address to find waiting threads.
    crate::result::check(unsafe {
        sys::svcSignalToAddress(
            value.as_ptr().cast(),
            sys::SignalType_SignalType_Signal,
            0,
            count,
        )
    })
}

#[cfg(test)]
mod tests {
    use super::{WaitResult, from_code};

    #[test]
    fn kernel_codes() {
        assert_eq!(from_code(0), Ok(WaitResult::Woken));
        assert_eq!(from_code(0xEA01), Ok(WaitResult::TimedOut));
        assert_eq!(from_code(0xFA01), Ok(WaitResult::ValueChanged));
        assert_eq!(from_code(0xEC01), Ok(WaitResult::Woken));
        assert_eq!(from_code(0xCC01).unwrap_err().raw(), 0xCC01);
    }
}
