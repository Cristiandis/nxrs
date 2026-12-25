//! NACP helper from `switch/nacp.h`.
//!
//! `NacpStruct` holds the application control properties. [`language_entry`]
//! picks the entry for the current system language.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::nacp;
//!
//! let mut props: nxrs_sys::NacpStruct = unsafe { core::mem::zeroed() };
//! // Fill `props` from the application control data.
//! if let Some(entry) = nacp::language_entry(&mut props)? {
//!     let _title = &entry.name;
//! }
//! # Ok::<(), nxrs::Error>(())
//! ```

use nxrs_sys as sys;

/// Returns a copy of the NACP language entry for the current system language.
///
/// Calls `nacpGetLanguageEntry`. The mutable borrow matches libnx,
/// which updates fallback data inside `nacp`. The returned entry is a copy
/// and does not borrow `nacp`. Returns `Ok(None)` when libnx finds no entry
/// or the entry is empty.
pub fn language_entry(
    nacp: &mut sys::NacpStruct,
) -> crate::Result<Option<sys::NacpLanguageEntry>> {
    let mut ptr: *mut sys::NacpLanguageEntry = core::ptr::null_mut();
    // SAFETY: `nacp` is a valid mutable NACP and `ptr` is a writable out
    // pointer.
    let res = unsafe { sys::nacpGetLanguageEntry(nacp, &mut ptr) };
    crate::result::check(res)?;
    if ptr.is_null() {
        return Ok(None);
    }
    // SAFETY: on success libnx returns a pointer into `nacp`, which stays
    // borrowed during this call, so the entry is valid to copy.
    Ok(Some(unsafe { *ptr }))
}
