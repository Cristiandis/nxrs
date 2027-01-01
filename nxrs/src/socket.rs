//! Socket driver wrapper from `switch/runtime/devices/socket.h`.
//!
//! [`Socket`] is an exclusive guard for the global libnx socket driver. It
//! initializes the driver with the default configuration on creation and
//! exits it in `Drop`. The standard BSD socket functions remain available
//! through libc while this guard is alive.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::socket::Socket;
//!
//! let socket = Socket::open()?.expect("socket driver already open");
//! # drop(socket);
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

/// Error from a socket call.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum SocketError {
    /// A non-zero libnx result code from `socketGetLastResult`.
    Libnx(crate::Error),
    /// The call failed with `-1`, but the last libnx result code was zero.
    Unknown,
}

/// Result type for socket calls.
pub type SocketResult<T> = core::result::Result<T, SocketError>;

fn last_error() -> SocketError {
    // SAFETY: the socket driver is open and this reads thread-local state.
    let code = unsafe { sys::socketGetLastResult() };
    match crate::Error::from_raw(code) {
        Some(err) => SocketError::Libnx(err),
        None => SocketError::Unknown,
    }
}

use core::marker::PhantomData;

/// An owned BSD socket descriptor.
///
/// `Drop` calls `bsdClose`. The descriptor borrows the [`Socket`] guard that
/// created it, so the driver stays open while any descriptor exists.
pub struct SocketFd<'a> {
    fd: i32,
    _guard: PhantomData<&'a Socket>,
}

impl<'a> SocketFd<'a> {
    /// Creates a socket with raw libc domain, type, and protocol values.
    ///
    /// `_guard` keeps the socket driver alive for the lifetime of this
    /// descriptor.
    pub fn new(
        _guard: &'a Socket,
        domain: i32,
        socket_type: i32,
        protocol: i32,
    ) -> SocketResult<Self> {
        let fd = unsafe { sys::bsdSocket(domain, socket_type, protocol) };
        if fd < 0 {
            return Err(last_error());
        }
        Ok(Self {
            fd,
            _guard: PhantomData,
        })
    }

    /// Returns the raw descriptor.
    pub fn raw(&self) -> i32 {
        self.fd
    }

    /// Sends bytes and returns the sent count.
    pub fn send(&self, data: &[u8], flags: i32) -> SocketResult<usize> {
        let ret = unsafe { sys::bsdSend(self.fd, data.as_ptr().cast(), data.len(), flags) };
        if ret < 0 {
            return Err(last_error());
        }
        Ok(ret as usize)
    }

    /// Receives bytes into `buf` and returns the received count. A count of
    /// `0` means the other side closed the connection.
    pub fn recv(&mut self, buf: &mut [u8], flags: i32) -> SocketResult<usize> {
        let ret = unsafe { sys::bsdRecv(self.fd, buf.as_mut_ptr().cast(), buf.len(), flags) };
        if ret < 0 {
            return Err(last_error());
        }
        Ok(ret as usize)
    }

    /// Sends bytes to an address given as raw address bytes.
    pub fn send_to(&self, data: &[u8], flags: i32, addr: &[u8]) -> SocketResult<usize> {
        let len = addr.len().min(sys::socklen_t::MAX as usize) as sys::socklen_t;
        let ret = unsafe {
            sys::bsdSendTo(
                self.fd,
                data.as_ptr().cast(),
                data.len(),
                flags,
                addr.as_ptr().cast(),
                len,
            )
        };
        if ret < 0 {
            return Err(last_error());
        }
        Ok(ret as usize)
    }

    /// Receives bytes and a peer address given as raw address bytes.
    ///
    /// Calls `bsdRecvFrom`. It returns the byte count and the peer
    /// address length written into `addr`.
    pub fn recv_from(
        &mut self,
        buf: &mut [u8],
        flags: i32,
        addr: &mut [u8],
    ) -> SocketResult<(usize, usize)> {
        let mut len = addr.len().min(sys::socklen_t::MAX as usize) as sys::socklen_t;
        // SAFETY: `buf` and `addr` are writable, their lengths are passed to
        // libnx, and `self.fd` is owned.
        let ret = unsafe {
            sys::bsdRecvFrom(
                self.fd,
                buf.as_mut_ptr().cast(),
                buf.len(),
                flags,
                addr.as_mut_ptr().cast(),
                &mut len,
            )
        };
        if ret < 0 {
            return Err(last_error());
        }
        Ok((ret as usize, len as usize))
    }

    /// Binds the socket to an address given as raw address bytes.
    pub fn bind(&self, addr: &[u8]) -> SocketResult<()> {
        let len = addr.len().min(sys::socklen_t::MAX as usize) as sys::socklen_t;
        let ret = unsafe { sys::bsdBind(self.fd, addr.as_ptr().cast(), len) };
        if ret < 0 {
            return Err(last_error());
        }
        Ok(())
    }

    /// Connects the socket to an address given as raw address bytes.
    pub fn connect(&self, addr: &[u8]) -> SocketResult<()> {
        let len = addr.len().min(sys::socklen_t::MAX as usize) as sys::socklen_t;
        let ret = unsafe { sys::bsdConnect(self.fd, addr.as_ptr().cast(), len) };
        if ret < 0 {
            return Err(last_error());
        }
        Ok(())
    }

    /// Starts listening on the socket.
    pub fn listen(&self, backlog: i32) -> SocketResult<()> {
        // SAFETY: `self.fd` is owned.
        let ret = unsafe { sys::bsdListen(self.fd, backlog) };
        if ret < 0 {
            return Err(last_error());
        }
        Ok(())
    }

    /// Accepts one connection and returns the new socket.
    ///
    /// Calls `bsdAccept` without peer address output.
    pub fn accept(&self) -> SocketResult<SocketFd<'a>> {
        // SAFETY: `self.fd` is owned and null address pointers ask libnx for
        // no peer address output.
        let fd = unsafe { sys::bsdAccept(self.fd, core::ptr::null_mut(), core::ptr::null_mut()) };
        if fd < 0 {
            return Err(last_error());
        }
        Ok(SocketFd {
            fd,
            _guard: PhantomData,
        })
    }

    /// Returns a socket option into `buf` and returns its byte length.
    pub fn get_sock_opt(&self, level: i32, optname: i32, buf: &mut [u8]) -> SocketResult<usize> {
        let mut len = buf.len().min(sys::socklen_t::MAX as usize) as sys::socklen_t;
        let ret = unsafe {
            sys::bsdGetSockOpt(self.fd, level, optname, buf.as_mut_ptr().cast(), &mut len)
        };
        if ret < 0 {
            return Err(last_error());
        }
        Ok(len as usize)
    }

    /// Sets a socket option from `value`.
    pub fn set_sock_opt(&self, level: i32, optname: i32, value: &[u8]) -> SocketResult<()> {
        let len = value.len().min(sys::socklen_t::MAX as usize) as sys::socklen_t;
        let ret =
            unsafe { sys::bsdSetSockOpt(self.fd, level, optname, value.as_ptr().cast(), len) };
        if ret < 0 {
            return Err(last_error());
        }
        Ok(())
    }

    /// Returns the peer address into `buf` and returns its byte length.
    pub fn peer_name(&self, buf: &mut [u8]) -> SocketResult<usize> {
        let mut len = buf.len().min(sys::socklen_t::MAX as usize) as sys::socklen_t;
        let ret = unsafe { sys::bsdGetPeerName(self.fd, buf.as_mut_ptr().cast(), &mut len) };
        if ret < 0 {
            return Err(last_error());
        }
        Ok(len as usize)
    }

    /// Returns the local address into `buf` and returns its byte length.
    pub fn sock_name(&self, buf: &mut [u8]) -> SocketResult<usize> {
        let mut len = buf.len().min(sys::socklen_t::MAX as usize) as sys::socklen_t;
        let ret = unsafe { sys::bsdGetSockName(self.fd, buf.as_mut_ptr().cast(), &mut len) };
        if ret < 0 {
            return Err(last_error());
        }
        Ok(len as usize)
    }

    /// Turns non-blocking mode on or off.
    ///
    /// In non-blocking mode, calls that would wait return an error instead.
    pub fn set_nonblocking(&self, nonblocking: bool) -> SocketResult<()> {
        // `F_GETFL`, `F_SETFL` and `O_NONBLOCK` as libnx's BSD service defines them.
        const F_GETFL: i32 = 3;
        const F_SETFL: i32 = 4;
        const O_NONBLOCK: i32 = 0x800;
        let flags = self.fcntl(F_GETFL, 0)?;
        let flags = if nonblocking {
            flags | O_NONBLOCK
        } else {
            flags & !O_NONBLOCK
        };
        self.fcntl(F_SETFL, flags).map(|_| ())
    }

    /// Calls a socket ioctl with a writable `data` buffer.
    ///
    /// # Safety
    ///
    /// `data` must be as large as `request` needs, correctly aligned, and any
    /// pointer stored in it must be valid for what the request does with it.
    pub unsafe fn ioctl(&self, request: i32, data: &mut [u8]) -> SocketResult<()> {
        let ret = unsafe { sys::bsdIoctl(self.fd, request, data.as_mut_ptr().cast()) };
        if ret < 0 {
            return Err(last_error());
        }
        Ok(())
    }

    /// Calls the socket fcntl command with `flags`.
    pub fn fcntl(&self, cmd: i32, flags: i32) -> SocketResult<i32> {
        let ret = unsafe { sys::bsdFcntl(self.fd, cmd, flags) };
        if ret < 0 {
            return Err(last_error());
        }
        Ok(ret)
    }

    /// Reads bytes into `buf` and returns the read count.
    pub fn read(&mut self, buf: &mut [u8]) -> SocketResult<usize> {
        let ret = unsafe { sys::bsdRead(self.fd, buf.as_mut_ptr().cast(), buf.len()) };
        if ret < 0 {
            return Err(last_error());
        }
        Ok(ret as usize)
    }

    /// Writes bytes and returns the written count.
    pub fn write(&self, data: &[u8]) -> SocketResult<usize> {
        let ret = unsafe { sys::bsdWrite(self.fd, data.as_ptr().cast(), data.len()) };
        if ret < 0 {
            return Err(last_error());
        }
        Ok(ret as usize)
    }

    /// Duplicates the socket and returns a new owned descriptor.
    pub fn duplicate(&self) -> SocketResult<SocketFd<'a>> {
        // SAFETY: `self.fd` is an open descriptor.
        let fd = unsafe { sys::bsdDuplicateSocket(self.fd) };
        if fd < 0 {
            return Err(last_error());
        }
        Ok(SocketFd {
            fd,
            _guard: PhantomData,
        })
    }

    /// Shuts down part of the socket connection.
    pub fn shutdown(&self, how: i32) -> SocketResult<()> {
        // SAFETY: `self.fd` is owned.
        let ret = unsafe { sys::bsdShutdown(self.fd, how) };
        if ret < 0 {
            return Err(last_error());
        }
        Ok(())
    }
}

impl<'a> Drop for SocketFd<'a> {
    fn drop(&mut self) {
        // SAFETY: `self.fd` is an open descriptor owned by this value.
        unsafe {
            let _ = sys::bsdClose(self.fd);
        }
    }
}

/// An exclusive guard for the global libnx socket driver.
pub struct Socket {
    _private: (),
}

impl Socket {
    /// Initializes the socket driver with the default configuration.
    ///
    /// Returns `None` when another [`Socket`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: libnx's uses the default
        // configuration.
        let res = unsafe { sys::nxrs_inline_socketInitializeDefault() };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Shuts down all open sockets with `how`.
    pub fn shutdown_all(&self, how: i32) -> SocketResult<()> {
        // SAFETY: the guard owns the open socket driver.
        let ret = unsafe { sys::bsdShutdownAllSockets(how) };
        if ret < 0 {
            return Err(last_error());
        }
        Ok(())
    }

    /// Returns the last `bsd:u` or `bsd:s` result code.
    pub fn last_result(&self) -> u32 {
        unsafe { sys::socketGetLastResult() }
    }
}

impl Drop for Socket {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open socket driver.
        unsafe {
            sys::socketExit();
        }
        OPEN.release();
    }
}

/// Returns a copy of the default socket initialization configuration.
///
/// Calls `socketGetDefaultInitConfig`. The returned value is a plain C
/// struct and can be changed before you pass it to a socket initializer.
pub fn default_init_config() -> sys::SocketInitConfig {
    // SAFETY: libnx returns a pointer to a static default config.
    unsafe { *sys::socketGetDefaultInitConfig() }
}
