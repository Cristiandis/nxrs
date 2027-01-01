//! BSD socket service wrappers from `switch/services/bsd.h`.
//!
//! [`Bsd`] is an exclusive guard for the global `bsd` service. The remaining
//! helpers are free functions that operate on file descriptors returned by
//! [`socket`] or [`open`].
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::bsd::Bsd;
//!
//! let bsd = Bsd::open(1, 0)?.expect("bsd already open");
//! let fd = nxrs::bsd::socket(2, 1, 0);
//! # let _ = (bsd, fd);
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use core::ffi::c_int;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

/// An exclusive guard for the global `bsd` service.
pub struct Bsd {
    _private: (),
}

impl Bsd {
    /// Initializes the `bsd` service.
    ///
    /// `num_sessions` and `service_type` are passed to libnx. Returns `None`
    /// when another [`Bsd`] guard is already alive.
    pub fn open(num_sessions: u32, service_type: u32) -> crate::Result<Option<Self>> {
        if !OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: libnx owns the returned default configuration pointer.
        let config = unsafe { sys::bsdGetDefaultInitConfig() };
        // SAFETY: `config` is valid for the lifetime of this call and the
        // guard is being created.
        let res = unsafe { sys::bsdInitialize(config, num_sessions, service_type) };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Returns the raw `bsd` service session.
    pub fn service_session() -> *mut sys::Service {
        unsafe { sys::bsdGetServiceSession() }
    }
}

impl Drop for Bsd {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `bsd` service.
        unsafe {
            sys::bsdExit();
        }
        OPEN.release();
    }
}

/// Returns the default BSD initialization configuration.
pub fn default_init_config() -> *const sys::BsdInitConfig {
    // SAFETY: libnx returns a static configuration pointer.
    unsafe { sys::bsdGetDefaultInitConfig() }
}

/// Opens a file through the BSD service.
pub fn open(pathname: &core::ffi::CStr, flags: c_int) -> c_int {
    unsafe { sys::bsdOpen(pathname.as_ptr(), flags) }
}

/// Polls file descriptors through the BSD service.
pub fn poll(fds: &mut [sys::pollfd], timeout: c_int) -> c_int {
    unsafe { sys::bsdPoll(fds.as_mut_ptr(), fds.len() as sys::nfds_t, timeout) }
}

/// Receives multiple messages on `sockfd`.
///
/// # Safety
///
/// `buf` must hold the message structures that libnx expects for `vlen`
/// messages. Every pointer stored in them must be valid for its length.
pub unsafe fn recv_mmsg(
    sockfd: c_int,
    buf: &mut [u8],
    vlen: u32,
    flags: c_int,
    timeout: &mut sys::timespec,
) -> c_int {
    // SAFETY: the caller promises that `buf` holds valid message structures.
    unsafe {
        sys::bsdRecvMMsg(
            sockfd,
            buf.as_mut_ptr().cast(),
            buf.len(),
            vlen,
            flags,
            timeout,
        )
    }
}

/// Selects ready file descriptors.
pub fn select(
    nfds: c_int,
    readfds: &mut sys::fd_set,
    writefds: &mut sys::fd_set,
    exceptfds: &mut sys::fd_set,
    timeout: &mut sys::timeval,
) -> c_int {
    // SAFETY: all sets and `timeout` are writable.
    unsafe { sys::bsdSelect(nfds, readfds, writefds, exceptfds, timeout) }
}

/// Sends multiple messages on `sockfd`.
///
/// # Safety
///
/// `buf` must hold the message structures that libnx expects for `vlen`
/// messages. Every pointer stored in them must be valid for its length.
pub unsafe fn send_mmsg(sockfd: c_int, buf: &mut [u8], vlen: u32, flags: c_int) -> c_int {
    // SAFETY: the caller promises that `buf` holds valid message structures.
    unsafe { sys::bsdSendMMsg(sockfd, buf.as_mut_ptr().cast(), buf.len(), vlen, flags) }
}

/// Creates a socket that is exempt from BSD accounting.
pub fn socket_exempt(domain: c_int, type_: c_int, protocol: c_int) -> c_int {
    unsafe { sys::bsdSocketExempt(domain, type_, protocol) }
}

/// Runs a BSD sysctl query.
pub fn sysctl(name: &[core::ffi::c_int], oldp: &mut [u8], newp: &[u8]) -> c_int {
    let mut oldlen = oldp.len();
    // SAFETY: `name`, `oldp`, and `newp` are valid for their lengths.
    unsafe {
        sys::bsdSysctl(
            name.as_ptr(),
            name.len() as u32,
            oldp.as_mut_ptr().cast(),
            &mut oldlen,
            newp.as_ptr().cast(),
            newp.len(),
        )
    }
}

/// Creates a BSD socket.
pub fn socket(domain: c_int, type_: c_int, protocol: c_int) -> c_int {
    unsafe { sys::socket(domain, type_, protocol) }
}
