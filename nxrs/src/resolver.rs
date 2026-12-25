//! Thread-local resolver helpers from `switch/services/sfdnsres.h`.
//!
//! The resolver state belongs to the calling thread. These functions read and
//! change the settings of that thread only. libnx sets up defaults.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::resolver;
//!
//! resolver::set_service_discovery_enabled(false);
//! let handle = resolver::cancel_handle();
//! // Start a name resolution command here, then cancel it with:
//! resolver::cancel(handle)?;
//! # Ok::<(), nxrs::Error>(())
//! ```

use core::ffi::CStr;
use nxrs_sys as sys;

/// Returns the last resolver result code for the calling thread.
pub fn last_result() -> crate::Result<()> {
    let res = unsafe { sys::resolverGetLastResult() };
    crate::result::check(res)
}

/// Returns a handle that cancels the next resolver command on this thread.
pub fn cancel_handle() -> u32 {
    unsafe { sys::resolverGetCancelHandle() }
}

/// Cancels a resolver command on this thread.
///
/// Calls `resolverCancel`. `handle` must come from [`cancel_handle`]
/// before the command starts.
pub fn cancel(handle: u32) -> crate::Result<()> {
    // SAFETY: the handle is a plain thread-local value.
    let res = unsafe { sys::resolverCancel(handle) };
    crate::result::check(res)
}

/// Returns `true` when service discovery is enabled for this thread.
pub fn service_discovery_enabled() -> bool {
    unsafe { sys::resolverGetEnableServiceDiscovery() }
}

/// Enables or disables service discovery for this thread.
pub fn set_service_discovery_enabled(enable: bool) {
    // SAFETY: the function writes thread-local state.
    unsafe { sys::resolverSetEnableServiceDiscovery(enable) }
}

/// Returns `true` when the DNS cache flag is enabled for this thread.
///
/// Calls `resolverGetEnableDnsCache`. The cache is not implemented in
/// libnx; this returns the stored flag.
pub fn dns_cache_enabled() -> bool {
    unsafe { sys::resolverGetEnableDnsCache() }
}

/// Enables or disables the DNS cache flag for this thread.
///
/// Calls `resolverSetEnableDnsCache`. The cache is not implemented in
/// libnx.
pub fn set_dns_cache_enabled(enable: bool) {
    // SAFETY: the function writes thread-local state.
    unsafe { sys::resolverSetEnableDnsCache(enable) }
}

/// Removes `hostname` from the DNS cache.
///
/// Calls `resolverRemoveHostnameFromCache`. The cache is not implemented
/// in libnx; current firmware may return an error.
pub fn remove_hostname_from_cache(hostname: &CStr) -> crate::Result<()> {
    // SAFETY: `hostname` is a valid NUL-terminated C string.
    let res = unsafe { sys::resolverRemoveHostnameFromCache(hostname.as_ptr()) };
    crate::result::check(res)
}

/// Removes an IPv4 address from the DNS cache.
///
/// Calls `resolverRemoveIpAddressFromCache`. The cache is not
/// implemented in libnx; current firmware may return an error.
pub fn remove_ip_address_from_cache(ip: u32) -> crate::Result<()> {
    let res = unsafe { sys::resolverRemoveIpAddressFromCache(ip) };
    crate::result::check(res)
}
