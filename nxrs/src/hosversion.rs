//! Horizon OS version queries from `switch/hosversion.h`.
//!
//! libnx fills the version on startup from `set:sys`. The encoded form is
//! `(major << 16) | (minor << 8) | micro`. Use [`version`] to read it, or the
//! comparison helpers for range checks.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::hosversion;
//!
//! if hosversion::at_least(16, 0, 0) {
//!     // Use a 16.0.0+ feature.
//! }
//! ```

use nxrs_sys as sys;

/// Returns the current HOS version in libnx encoded form.
///
/// Calls `hosversionGet`. Returns zero when libnx could not read the
/// version at startup.
pub fn version() -> u32 {
    unsafe { sys::hosversionGet() }
}

/// Overrides the HOS version reported by [`version`].
///
/// Calls `hosversionSet`. libnx sets the version during startup. Change
/// it only for tests or compatibility shims.
pub fn set_version(version: u32) {
    // SAFETY: the function only writes the cached version value.
    unsafe { sys::hosversionSet(version) }
}

/// Returns `true` when the console runs Atmosphère.
pub fn is_atmosphere() -> bool {
    unsafe { sys::hosversionIsAtmosphere() }
}

/// Returns `true` when the HOS version is at least `major.minor.micro`.
///
/// Calls libnx's `hosversionAtLeast`.
pub fn at_least(major: u8, minor: u8, micro: u8) -> bool {
    unsafe { sys::nxrs_inline_hosversionAtLeast(major, minor, micro) }
}

/// Returns `true` when the HOS version is before `major.minor.micro`.
///
/// Calls libnx's `hosversionBefore`.
pub fn before(major: u8, minor: u8, micro: u8) -> bool {
    unsafe { sys::nxrs_inline_hosversionBefore(major, minor, micro) }
}

/// Returns `true` when the HOS major version is from `major1` to `major2`,
/// inclusive.
///
/// Calls libnx's `hosversionBetween`.
pub fn between(major1: u8, major2: u8) -> bool {
    unsafe { sys::nxrs_inline_hosversionBetween(major1, major2) }
}
