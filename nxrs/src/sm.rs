//! Service manager wrapper from `switch/services/sm.h`.
//!
//! libnx initializes the service manager during startup, so this module does
//! not initialize or close the global `sm` session. [`Service`] owns one
//! requested service session and closes it in `Drop`.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::sm;
//!
//! let mut service = sm::service("hid")?;
//! # service.as_raw_mut();
//! # Ok::<(), nxrs::Error>(())
//! ```

use core::mem;
use nxrs_sys as sys;

/// An open libnx `Service` session.
///
/// The session is closed with `serviceClose` in `Drop`. Do not copy or close
/// the raw handle.
pub struct Service {
    raw: sys::Service,
}

impl Service {
    /// Returns the raw libnx service for calls through `nxrs-sys`.
    ///
    /// The session stays owned by this value. Do not close it.
    pub fn as_raw_mut(&mut self) -> &mut sys::Service {
        &mut self.raw
    }

    /// Returns the raw IPC session handle.
    pub fn handle(&self) -> u32 {
        self.raw.session
    }
}

impl Drop for Service {
    fn drop(&mut self) {
        // SAFETY: `self.raw` was opened by the service manager and is owned
        // by this value.
        unsafe {
            sys::nxrs_inline_serviceClose(&mut self.raw);
        }
    }
}

/// Requests a service from the service manager.
///
/// This builds an `SmServiceName` and calls `smGetServiceWrapper`. Service
/// names are short ASCII names such as `"hid"` or `"fs"`.
///
/// # Panics
///
/// Panics if `name` is empty or longer than 7 bytes. libnx service names need
/// a terminating null byte inside an 8-byte field.
pub fn service(name: &str) -> crate::Result<Service> {
    let bytes = name.as_bytes();
    assert!(
        !bytes.is_empty() && bytes.len() <= 7,
        "libnx service names must have 1 to 7 bytes"
    );
    let mut encoded: sys::SmServiceName = unsafe { mem::zeroed() };
    for (i, byte) in bytes.iter().enumerate() {
        encoded.name[i] = *byte as core::ffi::c_char;
    }
    let mut raw: sys::Service = unsafe { mem::zeroed() };
    // name.
    let res = unsafe { sys::smGetServiceWrapper(&mut raw, encoded) };
    crate::result::check(res)?;
    Ok(Service { raw })
}

/// Adds an override handle for `name`.
pub fn add_override_handle(name: sys::SmServiceName, handle: sys::Handle) {
    // SAFETY: the caller owns both values.
    unsafe {
        sys::smAddOverrideHandle(name, handle);
    }
}

/// Detaches the current client from the service manager.
pub fn detach_client() -> crate::Result<()> {
    let res = unsafe { sys::smDetachClient() };
    crate::result::check(res)
}

/// Detaches the current CMIF client.
pub fn detach_client_cmif() -> crate::Result<()> {
    let res = unsafe { sys::smDetachClientCmif() };
    crate::result::check(res)
}

/// Detaches the current TIPC client.
pub fn detach_client_tipc() -> crate::Result<()> {
    let res = unsafe { sys::smDetachClientTipc() };
    crate::result::check(res)
}

/// Exits the service manager.
pub fn exit() {
    // SAFETY: libnx initialized the service manager.
    unsafe {
        sys::smExit();
    }
}

/// Gets the original service handle for `name`.
pub fn get_service_original(name: sys::SmServiceName) -> crate::Result<sys::Handle> {
    let mut handle: sys::Handle = 0;
    let res = unsafe { sys::smGetServiceOriginal(&mut handle, name) };
    crate::result::check(res)?;
    Ok(handle)
}

/// Gets the override handle for `name`.
pub fn get_service_override(name: sys::SmServiceName) -> sys::Handle {
    // SAFETY: libnx owns the returned handle.
    unsafe { sys::smGetServiceOverride(name) }
}

/// Returns the raw service manager session.
pub fn service_session() -> *mut sys::Service {
    unsafe { sys::smGetServiceSession() }
}

/// Returns the raw TIPC service manager session.
pub fn service_session_tipc() -> *mut sys::TipcService {
    unsafe { sys::smGetServiceSessionTipc() }
}

/// Initializes the service manager.
pub fn initialize() -> crate::Result<()> {
    // SAFETY: libnx manages the service manager lifecycle.
    let res = unsafe { sys::smInitialize() };
    crate::result::check(res)
}

/// Registers a service named `name`.
pub fn register_service(
    name: sys::SmServiceName,
    is_light: bool,
    max_sessions: i32,
) -> crate::Result<sys::Handle> {
    let mut handle: sys::Handle = 0;
    let res = unsafe {
        sys::smRegisterService(&mut handle, name, is_light, max_sessions as sys::s32)
    };
    crate::result::check(res)?;
    Ok(handle)
}

/// Registers a CMIF service named `name`.
pub fn register_service_cmif(
    name: sys::SmServiceName,
    is_light: bool,
    max_sessions: i32,
) -> crate::Result<sys::Handle> {
    let mut handle: sys::Handle = 0;
    let res = unsafe {
        sys::smRegisterServiceCmif(&mut handle, name, is_light, max_sessions as sys::s32)
    };
    crate::result::check(res)?;
    Ok(handle)
}

/// Registers a TIPC service named `name`.
pub fn register_service_tipc(
    name: sys::SmServiceName,
    is_light: bool,
    max_sessions: i32,
) -> crate::Result<sys::Handle> {
    let mut handle: sys::Handle = 0;
    let res = unsafe {
        sys::smRegisterServiceTipc(&mut handle, name, is_light, max_sessions as sys::s32)
    };
    crate::result::check(res)?;
    Ok(handle)
}

/// Unregisters a service named `name`.
pub fn unregister_service(name: sys::SmServiceName) -> crate::Result<()> {
    // SAFETY: `name` is valid.
    let res = unsafe { sys::smUnregisterService(name) };
    crate::result::check(res)
}

/// Unregisters a CMIF service named `name`.
pub fn unregister_service_cmif(name: sys::SmServiceName) -> crate::Result<()> {
    // SAFETY: `name` is valid.
    let res = unsafe { sys::smUnregisterServiceCmif(name) };
    crate::result::check(res)
}

/// Unregisters a TIPC service named `name`.
pub fn unregister_service_tipc(name: sys::SmServiceName) -> crate::Result<()> {
    // SAFETY: `name` is valid.
    let res = unsafe { sys::smUnregisterServiceTipc(name) };
    crate::result::check(res)
}
