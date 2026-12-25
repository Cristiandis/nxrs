//! DNS resolver service wrappers from `switch/services/sfdnsres.h`.
//!
//! These are free functions because libnx uses the shared resolver session.
//! Request buffers contain libnx serialized data. The caller parses them with
//! the matching libnx helpers.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::sfdnsres::get_cancel_handle_request;
//!
//! let handle = get_cancel_handle_request()?;
//! cancel_request(handle)?;
//! # Ok::<(), nxrs::Error>(())
//! ```

use core::ffi::{CStr, c_char};
use nxrs_sys as sys;

/// Requests host by name resolution.
///
/// Returns the host error, errno value, and serialized output size.
pub fn get_host_by_name_request(
    cancel_handle: u32,
    use_nsd: bool,
    name: &CStr,
    out_buffer: &mut [u8],
) -> crate::Result<(u32, u32, u32)> {
    let mut h_errno: u32 = 0;
    let mut errno: u32 = 0;
    let mut serialized: u32 = 0;
    // length, and all outputs are writable.
    let res = unsafe {
        sys::sfdnsresGetHostByNameRequest(
            cancel_handle,
            use_nsd,
            name.as_ptr(),
            &mut h_errno,
            &mut errno,
            out_buffer.as_mut_ptr().cast(),
            out_buffer.len(),
            &mut serialized,
        )
    };
    crate::result::check(res)?;
    Ok((h_errno, errno, serialized))
}

/// Requests host by address resolution.
///
/// Returns the host error, errno value, and serialized output size.
pub fn get_host_by_addr_request(
    in_addr: &[u8],
    type_: u32,
    cancel_handle: u32,
    out_buffer: &mut [u8],
) -> crate::Result<(u32, u32, u32)> {
    let mut h_errno: u32 = 0;
    let mut errno: u32 = 0;
    let mut serialized: u32 = 0;
    // length, and all outputs are writable.
    let res = unsafe {
        sys::sfdnsresGetHostByAddrRequest(
            in_addr.as_ptr().cast(),
            in_addr.len(),
            type_,
            cancel_handle,
            &mut h_errno,
            &mut errno,
            out_buffer.as_mut_ptr().cast(),
            out_buffer.len(),
            &mut serialized,
        )
    };
    crate::result::check(res)?;
    Ok((h_errno, errno, serialized))
}

/// Gets the host error string for `err` into `out_str`.
pub fn get_host_string_error(err: u32, out_str: &mut [c_char]) -> crate::Result<()> {
    let res = unsafe {
        sys::sfdnsresGetHostStringErrorRequest(err, out_str.as_mut_ptr(), out_str.len())
    };
    crate::result::check(res)
}

/// Gets the getaddrinfo error string for `err` into `out_str`.
pub fn get_gai_string_error(err: u32, out_str: &mut [c_char]) -> crate::Result<()> {
    let res = unsafe {
        sys::sfdnsresGetGaiStringErrorRequest(err, out_str.as_mut_ptr(), out_str.len())
    };
    crate::result::check(res)
}

/// Requests getaddrinfo resolution.
///
/// Returns the errno value, the result, and the serialized output size.
pub fn get_addr_info_request(
    cancel_handle: u32,
    use_nsd: bool,
    node: &CStr,
    service: &CStr,
    in_hints: &[u8],
    out_buffer: &mut [u8],
) -> crate::Result<(u32, i32, u32)> {
    let mut errno: u32 = 0;
    let mut ret: i32 = 0;
    let mut serialized: u32 = 0;
    // their lengths, and all outputs are writable.
    let res = unsafe {
        sys::sfdnsresGetAddrInfoRequest(
            cancel_handle,
            use_nsd,
            node.as_ptr(),
            service.as_ptr(),
            in_hints.as_ptr().cast(),
            in_hints.len(),
            out_buffer.as_mut_ptr().cast(),
            out_buffer.len(),
            &mut errno,
            &mut ret,
            &mut serialized,
        )
    };
    crate::result::check(res)?;
    Ok((errno, ret, serialized))
}

/// Requests getnameinfo resolution.
///
/// Returns the errno value and result.
pub fn get_name_info_request(
    flags: u32,
    in_sa: &[u8],
    out_host: &mut [c_char],
    out_serv: &mut [c_char],
    cancel_handle: u32,
) -> crate::Result<(u32, i32)> {
    let mut errno: u32 = 0;
    let mut ret: i32 = 0;
    // their lengths, and both outputs are writable.
    let res = unsafe {
        sys::sfdnsresGetNameInfoRequest(
            flags,
            in_sa.as_ptr().cast(),
            in_sa.len(),
            out_host.as_mut_ptr(),
            out_host.len(),
            out_serv.as_mut_ptr(),
            out_serv.len(),
            cancel_handle,
            &mut errno,
            &mut ret,
        )
    };
    crate::result::check(res)?;
    Ok((errno, ret))
}

/// Gets a cancel handle.
pub fn get_cancel_handle_request() -> crate::Result<u32> {
    let mut out: u32 = 0;
    let res = unsafe { sys::sfdnsresGetCancelHandleRequest(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Cancels a request by handle.
pub fn cancel_request(handle: u32) -> crate::Result<()> {
    let res = unsafe { sys::sfdnsresCancelRequest(handle) };
    crate::result::check(res)
}
