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

/// Buffer sizes for sockets. See [`Bsd::open_with_config`].
///
/// Start from [`Config::default`] and change what you need:
///
/// ```rust,ignore
/// use nxrs::bsd::{Bsd, Config};
///
/// let config = Config {
///     tcp_rx_buf_size: 0x40000,
///     tcp_rx_buf_max_size: 0x80000,
///     ..Config::default()
/// };
/// let bsd = Bsd::open_with_config(&config, 3, 0)?;
/// # Ok::<(), nxrs::Error>(())
/// ```
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Config {
    /// The version of the service interface. Keep the default.
    pub version: u32,
    /// The size of a TCP send buffer in bytes.
    pub tcp_tx_buf_size: u32,
    /// The size of a TCP receive buffer in bytes.
    pub tcp_rx_buf_size: u32,
    /// How large a TCP send buffer can grow, or 0 to keep its size fixed.
    pub tcp_tx_buf_max_size: u32,
    /// How large a TCP receive buffer can grow, or 0 to keep its size fixed.
    pub tcp_rx_buf_max_size: u32,
    /// The size of a UDP send buffer in bytes.
    pub udp_tx_buf_size: u32,
    /// The size of a UDP receive buffer in bytes.
    pub udp_rx_buf_size: u32,
    /// How many buffers to set aside for each socket, usually 1 to 8.
    pub buffers_per_socket: u32,
}

impl Default for Config {
    /// Returns libnx's default. Calls `bsdGetDefaultInitConfig`.
    fn default() -> Self {
        // SAFETY: libnx returns a pointer to a static configuration.
        let raw = unsafe { &*sys::bsdGetDefaultInitConfig() };
        Self {
            version: raw.version,
            tcp_tx_buf_size: raw.tcp_tx_buf_size,
            tcp_rx_buf_size: raw.tcp_rx_buf_size,
            tcp_tx_buf_max_size: raw.tcp_tx_buf_max_size,
            tcp_rx_buf_max_size: raw.tcp_rx_buf_max_size,
            udp_tx_buf_size: raw.udp_tx_buf_size,
            udp_rx_buf_size: raw.udp_rx_buf_size,
            buffers_per_socket: raw.sb_efficiency,
        }
    }
}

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
        Self::open_with_config(&Config::default(), num_sessions, service_type)
    }

    /// Initializes the `bsd` service with your own buffer sizes.
    ///
    /// libnx allocates the memory for the buffers, so larger sizes use more of
    /// the heap. The configuration has no effect if libnx already opened the
    /// service, for example through [`Socket`](crate::socket::Socket).
    /// Returns `None` when another [`Bsd`] guard is already alive.
    pub fn open_with_config(
        config: &Config,
        num_sessions: u32,
        service_type: u32,
    ) -> crate::Result<Option<Self>> {
        if !OPEN.acquire() {
            return Ok(None);
        }
        let raw = sys::BsdInitConfig {
            version: config.version,
            // libnx allocates the buffer itself when this is null.
            tmem_buffer: core::ptr::null_mut(),
            tmem_buffer_size: 0,
            tcp_tx_buf_size: config.tcp_tx_buf_size,
            tcp_rx_buf_size: config.tcp_rx_buf_size,
            tcp_tx_buf_max_size: config.tcp_tx_buf_max_size,
            tcp_rx_buf_max_size: config.tcp_rx_buf_max_size,
            udp_tx_buf_size: config.udp_tx_buf_size,
            udp_rx_buf_size: config.udp_rx_buf_size,
            sb_efficiency: config.buffers_per_socket,
        };
        // SAFETY: `raw` is valid for this call, and libnx does not keep it.
        let res = unsafe { sys::bsdInitialize(&raw, num_sessions, service_type) };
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
///
/// Needs an open [`Bsd`]. Returns -1 on an error. Calls `bsdSocket`.
pub fn socket(domain: c_int, type_: c_int, protocol: c_int) -> c_int {
    // SAFETY: the call only takes plain values.
    unsafe { sys::bsdSocket(domain, type_, protocol) }
}
