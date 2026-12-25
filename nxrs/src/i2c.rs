//! I2C service wrappers from `switch/services/i2c.h`.
//!
//! [`I2c`] is an exclusive guard for the global `i2c` service.
//! [`Session`] wraps an I2C device session and closes it in `Drop`.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::i2c::I2c;
//!
//! let i2c = I2c::open()?.expect("i2c already open");
//! let mut session = i2c.open_session(nxrs_sys::I2cDevice_I2cDevice_DebugPad)?;
//! let mut data = [0u8; 4];
//! session.receive_auto(&mut data, nxrs_sys::I2cTransactionOption_I2cTransactionOption_All)?;
//! # Ok::<(), nxrs::Error>(())
//! ```

use core::marker::PhantomData;
use core::mem;
use crate::guard::Guard;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

/// An exclusive guard for the global `i2c` service.
pub struct I2c {
    _private: (),
}

impl I2c {
    /// Initializes the `i2c` service.
    ///
    /// Returns `None` when another [`I2c`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !OPEN.acquire()
        {
            return Ok(None);
        }
        // SAFETY: this process holds the only `i2c` guard.
        let res = unsafe { sys::i2cInitialize() };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Opens a session for `dev`.
    pub fn open_session(&self, dev: sys::I2cDevice) -> crate::Result<Session<'_>> {
        let mut raw: sys::I2cSession = unsafe { mem::zeroed() };
        let res = unsafe { sys::i2cOpenSession(&mut raw, dev) };
        crate::result::check(res)?;
        Ok(Session {
            raw,
            _guard: PhantomData,
        })
    }
}

impl Drop for I2c {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `i2c` service.
        unsafe {
            sys::i2cExit();
        }
        OPEN.release();
    }
}

/// An I2C device session.
pub struct Session<'a> {
    raw: sys::I2cSession,
    _guard: PhantomData<&'a I2c>,
}

impl Session<'_> {
    /// Sends `data` with the automatic transaction.
    pub fn send_auto(
        &mut self,
        data: &[u8],
        option: sys::I2cTransactionOption,
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::i2csessionSendAuto(
                &mut self.raw,
                data.as_ptr().cast(),
                data.len(),
                option,
            )
        };
        crate::result::check(res)
    }

    /// Receives data into `data` with the automatic transaction.
    pub fn receive_auto(
        &mut self,
        data: &mut [u8],
        option: sys::I2cTransactionOption,
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::i2csessionReceiveAuto(
                &mut self.raw,
                data.as_mut_ptr().cast(),
                data.len(),
                option,
            )
        };
        crate::result::check(res)
    }

    /// Executes the raw `cmd_list` and writes the output into `dst`.
    pub fn execute_command_list(
        &mut self,
        dst: &mut [u8],
        cmd_list: &[u8],
    ) -> crate::Result<()> {
        // for its length, and the session is open.
        let res = unsafe {
            sys::i2csessionExecuteCommandList(
                &mut self.raw,
                dst.as_mut_ptr().cast(),
                dst.len(),
                cmd_list.as_ptr().cast(),
                cmd_list.len(),
            )
        };
        crate::result::check(res)
    }
}

impl Drop for Session<'_> {
    fn drop(&mut self) {
        // SAFETY: this session was opened by the `i2c` service and is owned
        // here.
        unsafe {
            sys::i2csessionClose(&mut self.raw);
        }
    }
}
pub fn i2c_get_service_session() -> *mut sys::Service {
    unsafe { sys::i2cGetServiceSession() }
}
