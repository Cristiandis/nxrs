//! ARM system counter helpers from `switch/arm/counter.h`.
//!
//! The system tick counter is free running. Use [`system_tick`] and
//! [`system_tick_freq`] to measure short intervals. No service guard is
//! needed.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::arm;
//!
//! let start = arm::system_tick();
//! // Do some work.
//! let ns = arm::ticks_to_ns(arm::system_tick() - start);
//! # let _ = ns;
//! ```

use nxrs_sys as sys;

/// Returns the current value of the system tick counter.
///
/// Calls libnx's `armGetSystemTick`.
pub fn system_tick() -> u64 {
    // SAFETY: the system tick counter needs no arguments or setup.
    unsafe { sys::nxrs_inline_armGetSystemTick() }
}

/// Returns the system tick counter frequency in hertz.
///
/// Calls libnx's `armGetSystemTickFreq`.
pub fn system_tick_freq() -> u64 {
    // SAFETY: the counter frequency is a fixed hardware value.
    unsafe { sys::nxrs_inline_armGetSystemTickFreq() }
}

/// Converts nanoseconds to system ticks, rounding down.
///
/// Calls libnx's `armNsToTicks`.
pub fn ns_to_ticks(ns: u64) -> u64 {
    // SAFETY: the conversion only uses plain integer arithmetic.
    unsafe { sys::nxrs_inline_armNsToTicks(ns) }
}

/// Converts system ticks to nanoseconds, rounding down.
///
/// Calls libnx's `armTicksToNs`.
pub fn ticks_to_ns(ticks: u64) -> u64 {
    // SAFETY: the conversion only uses plain integer arithmetic.
    unsafe { sys::nxrs_inline_armTicksToNs(ticks) }
}
