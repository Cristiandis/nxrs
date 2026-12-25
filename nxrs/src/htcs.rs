//! HTCS socket service wrappers from `switch/services/htcs.h`.
//!
//! [`Htcs`] is an exclusive guard for the global `htcs` service.
//! [`Socket`] wraps an HTCS socket and closes in `Drop`.
//!
//! The asynchronous select, accept, send, and receive task methods are not
//! wrapped because they pair a task id with an event handle and transfer
//! buffers across calls.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::htcs::Htcs;
//!
//! let htcs = Htcs::open(4)?.expect("htcs already open");
//! let name = htcs.default_host_name()?;
//! # let _ = name;
//! # Ok::<(), nxrs::Error>(())
//! ```

use core::marker::PhantomData;
use core::mem;
use crate::guard::Guard;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

/// An exclusive guard for the global `htcs` service.
pub struct Htcs {
    _private: (),
}

impl Htcs {
    /// Initializes the `htcs` service with `num_sessions`.
    ///
    /// Returns `None` when another [`Htcs`] guard is already alive.
    pub fn open(num_sessions: u32) -> crate::Result<Option<Self>> {
        if !OPEN.acquire()
        {
            return Ok(None);
        }
        // SAFETY: this process holds the only `htcs` guard.
        let res = unsafe { sys::htcsInitialize(num_sessions) };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Gets the peer name any value.
    pub fn peer_name_any(&self) -> crate::Result<sys::HtcsPeerName> {
        let mut out: sys::HtcsPeerName = unsafe { mem::zeroed() };
        let res = unsafe { sys::htcsGetPeerNameAny(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the default host name.
    pub fn default_host_name(&self) -> crate::Result<sys::HtcsPeerName> {
        let mut out: sys::HtcsPeerName = unsafe { mem::zeroed() };
        let res = unsafe { sys::htcsGetDefaultHostName(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Creates an HTCS socket.
    ///
    /// Returns the socket and the error output from libnx.
    pub fn create_socket(
        &self,
        enable_disconnection_emulation: bool,
    ) -> crate::Result<(Socket<'_>, i32)> {
        let mut err: i32 = 0;
        let mut raw: sys::HtcsSocket = unsafe { mem::zeroed() };
        let res = unsafe {
            sys::htcsCreateSocket(
                &mut err,
                &mut raw,
                enable_disconnection_emulation,
            )
        };
        crate::result::check(res)?;
        Ok((
            Socket {
                raw,
                _guard: PhantomData,
            },
            err,
        ))
    }
}

impl Drop for Htcs {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `htcs` service.
        unsafe {
            sys::htcsExit();
        }
        OPEN.release();
    }
}

/// An owned HTCS socket.
pub struct Socket<'a> {
    raw: sys::HtcsSocket,
    _guard: PhantomData<&'a Htcs>,
}

impl Socket<'_> {
    /// Connects the socket to `address`.
    ///
    /// Returns the error and result outputs.
    pub fn connect(&mut self, address: &sys::HtcsSockAddr) -> crate::Result<(i32, i32)> {
        let mut err: i32 = 0;
        let mut res_out: i32 = 0;
        // socket is open.
        let res = unsafe {
            sys::htcsSocketConnect(&mut self.raw, &mut err, &mut res_out, address)
        };
        crate::result::check(res)?;
        Ok((err, res_out))
    }

    /// Binds the socket to `address`.
    ///
    /// Returns the error and result outputs.
    pub fn bind(&mut self, address: &sys::HtcsSockAddr) -> crate::Result<(i32, i32)> {
        let mut err: i32 = 0;
        let mut res_out: i32 = 0;
        // socket is open.
        let res = unsafe {
            sys::htcsSocketBind(&mut self.raw, &mut err, &mut res_out, address)
        };
        crate::result::check(res)?;
        Ok((err, res_out))
    }

    /// Listens on the socket.
    ///
    /// Returns the error and result outputs.
    pub fn listen(&mut self, backlog_count: i32) -> crate::Result<(i32, i32)> {
        let mut err: i32 = 0;
        let mut res_out: i32 = 0;
        let res = unsafe {
            sys::htcsSocketListen(&mut self.raw, &mut err, &mut res_out, backlog_count)
        };
        crate::result::check(res)?;
        Ok((err, res_out))
    }

    /// Shuts down the socket.
    ///
    /// Returns the error and result outputs.
    pub fn shutdown(&mut self, how: i32) -> crate::Result<(i32, i32)> {
        let mut err: i32 = 0;
        let mut res_out: i32 = 0;
        let res = unsafe {
            sys::htcsSocketShutdown(&mut self.raw, &mut err, &mut res_out, how)
        };
        crate::result::check(res)?;
        Ok((err, res_out))
    }

    /// Runs an fcntl command.
    ///
    /// Returns the error and result outputs.
    pub fn fcntl(&mut self, command: i32, value: i32) -> crate::Result<(i32, i32)> {
        let mut err: i32 = 0;
        let mut res_out: i32 = 0;
        let res = unsafe {
            sys::htcsSocketFcntl(&mut self.raw, &mut err, &mut res_out, command, value)
        };
        crate::result::check(res)?;
        Ok((err, res_out))
    }

    /// Gets the socket primitive.
    pub fn get_primitive(&mut self) -> crate::Result<i32> {
        let mut out: i32 = 0;
        let res = unsafe { sys::htcsSocketGetPrimitive(&mut self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }
}

impl Drop for Socket<'_> {
    fn drop(&mut self) {
        let mut err: i32 = 0;
        let mut res_out: i32 = 0;
        // SAFETY: this value owns the socket.
        unsafe {
            sys::htcsSocketClose(&mut self.raw, &mut err, &mut res_out);
        }
    }
}

impl Htcs {
    /// Returns the raw HTCS manager service session.
    pub fn manager_service_session() -> *mut sys::Service {
        unsafe { sys::htcsGetManagerServiceSession() }
    }

    /// Returns the raw HTCS monitor service session.
    pub fn monitor_service_session() -> *mut sys::Service {
        unsafe { sys::htcsGetMonitorServiceSession() }
    }

    /// Ends a select operation.
    pub fn end_select(
        out_err: &mut i32,
        out_count: &mut i32,
        read: &mut [i32],
        write: &mut [i32],
        except: &mut [i32],
        task_id: u32,
    ) -> crate::Result<()> {
        // SAFETY: all slices and outputs are writable.
        let res = unsafe {
            sys::htcsEndSelect(
                out_err,
                out_count,
                read.as_mut_ptr(),
                read.len(),
                write.as_mut_ptr(),
                write.len(),
                except.as_mut_ptr(),
                except.len(),
                task_id,
            )
        };
        crate::result::check(res)
    }

    /// Starts a select operation.
    pub fn start_select(
        read: &[i32],
        write: &[i32],
        except: &[i32],
        tv_sec: i64,
        tv_usec: i64,
    ) -> crate::Result<(u32, sys::Handle)> {
        let mut task_id: u32 = 0;
        let mut event: sys::Handle = 0;
        let res = unsafe {
            sys::htcsStartSelect(
                &mut task_id,
                &mut event,
                read.as_ptr(),
                read.len(),
                write.as_ptr(),
                write.len(),
                except.as_ptr(),
                except.len(),
                tv_sec,
                tv_usec,
            )
        };
        crate::result::check(res)?;
        Ok((task_id, event))
    }
}

impl Socket<'_> {
    /// Accepts a connection after `accept_start`.
    pub fn accept_results(
        &mut self,
        task_id: u32,
    ) -> crate::Result<(i32, Socket<'_>, sys::HtcsSockAddr)> {
        let mut err: i32 = 0;
        let mut raw: sys::HtcsSocket = unsafe { core::mem::zeroed() };
        let mut address: sys::HtcsSockAddr = unsafe { core::mem::zeroed() };
        // SAFETY: all outputs are writable and the socket is open.
        let res = unsafe {
            sys::htcsSocketAcceptResults(&mut self.raw, &mut err, &mut raw, &mut address, task_id)
        };
        crate::result::check(res)?;
        Ok((
            err,
            Socket {
                raw,
                _guard: core::marker::PhantomData,
            },
            address,
        ))
    }

    /// Starts accepting a connection.
    pub fn accept_start(&mut self) -> crate::Result<(u32, sys::Handle)> {
        let mut task_id: u32 = 0;
        let mut event: sys::Handle = 0;
        let res = unsafe {
            sys::htcsSocketAcceptStart(&mut self.raw, &mut task_id, &mut event)
        };
        crate::result::check(res)?;
        Ok((task_id, event))
    }

    /// Continues a send operation.
    pub fn continue_send(
        &mut self,
        buffer: &[u8],
        task_id: u32,
    ) -> crate::Result<(i64, bool)> {
        let mut size: i64 = 0;
        let mut wait = false;
        let res = unsafe {
            sys::htcsSocketContinueSend(
                &mut self.raw,
                &mut size,
                &mut wait,
                buffer.as_ptr().cast(),
                buffer.len(),
                task_id,
            )
        };
        crate::result::check(res)?;
        Ok((size, wait))
    }

    /// Ends a receive operation.
    pub fn end_recv(
        &mut self,
        buffer: &mut [u8],
        task_id: u32,
    ) -> crate::Result<(i32, i64)> {
        let mut err: i32 = 0;
        let mut size: i64 = 0;
        let res = unsafe {
            sys::htcsSocketEndRecv(
                &mut self.raw,
                &mut err,
                &mut size,
                buffer.as_mut_ptr().cast(),
                buffer.len(),
                task_id,
            )
        };
        crate::result::check(res)?;
        Ok((err, size))
    }

    /// Ends a send operation.
    pub fn end_send(&mut self, task_id: u32) -> crate::Result<(i32, i64)> {
        let mut err: i32 = 0;
        let mut size: i64 = 0;
        let res = unsafe {
            sys::htcsSocketEndSend(&mut self.raw, &mut err, &mut size, task_id)
        };
        crate::result::check(res)?;
        Ok((err, size))
    }

    /// Gets receive results.
    pub fn recv_results(
        &mut self,
        buffer: &mut [u8],
        task_id: u32,
    ) -> crate::Result<(i32, i64)> {
        let mut err: i32 = 0;
        let mut size: i64 = 0;
        let res = unsafe {
            sys::htcsSocketRecvResults(
                &mut self.raw,
                &mut err,
                &mut size,
                buffer.as_mut_ptr().cast(),
                buffer.len(),
                task_id,
            )
        };
        crate::result::check(res)?;
        Ok((err, size))
    }

    /// Starts receiving into a buffer of `mem_size` bytes.
    pub fn recv_start(&mut self, mem_size: i32, flags: i32) -> crate::Result<(u32, sys::Handle)> {
        let mut task_id: u32 = 0;
        let mut event: sys::Handle = 0;
        let res = unsafe {
            sys::htcsSocketRecvStart(&mut self.raw, &mut task_id, &mut event, mem_size, flags)
        };
        crate::result::check(res)?;
        Ok((task_id, event))
    }

    /// Gets send results.
    pub fn send_results(&mut self, task_id: u32) -> crate::Result<(i32, i64)> {
        let mut err: i32 = 0;
        let mut size: i64 = 0;
        let res = unsafe {
            sys::htcsSocketSendResults(&mut self.raw, &mut err, &mut size, task_id)
        };
        crate::result::check(res)?;
        Ok((err, size))
    }

    /// Starts sending `buffer`.
    pub fn send_start(
        &mut self,
        buffer: &[u8],
        flags: i32,
    ) -> crate::Result<(u32, sys::Handle)> {
        let mut task_id: u32 = 0;
        let mut event: sys::Handle = 0;
        let res = unsafe {
            sys::htcsSocketSendStart(
                &mut self.raw,
                &mut task_id,
                &mut event,
                buffer.as_ptr().cast(),
                buffer.len(),
                flags,
            )
        };
        crate::result::check(res)?;
        Ok((task_id, event))
    }

    /// Starts receiving into a caller buffer of `size` bytes.
    pub fn start_recv(&mut self, size: i64, flags: i32) -> crate::Result<(u32, sys::Handle)> {
        let mut task_id: u32 = 0;
        let mut event: sys::Handle = 0;
        let res = unsafe {
            sys::htcsSocketStartRecv(&mut self.raw, &mut task_id, &mut event, size, flags)
        };
        crate::result::check(res)?;
        Ok((task_id, event))
    }

    /// Starts sending with a size limit.
    pub fn start_send(
        &mut self,
        size: i64,
        flags: i32,
    ) -> crate::Result<(u32, sys::Handle, i64)> {
        let mut task_id: u32 = 0;
        let mut event: sys::Handle = 0;
        let mut max_size: i64 = 0;
        // SAFETY: all outputs are writable and the socket is open.
        let res = unsafe {
            sys::htcsSocketStartSend(&mut self.raw, &mut task_id, &mut event, &mut max_size, size, flags)
        };
        crate::result::check(res)?;
        Ok((task_id, event, max_size))
    }
}

/// Closes an HTCS socket without a task result.
pub fn close_socket(socket: &mut sys::HtcsSocket) {
    unsafe {
        sys::htcsCloseSocket(socket);
    }
}
