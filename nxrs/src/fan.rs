//! Fan service wrappers from `switch/services/fan.h`.
//!
//! [`Fan`] is an exclusive guard for the global `fan` service.
//! [`Controller`] wraps a fan controller session and closes it in `Drop`.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::fan::Fan;
//!
//! let fan = Fan::open()?.expect("fan already open");
//! let mut controller = fan.open_controller(0)?;
//! let level = controller.rotation_speed_level()?;
//! # let _ = level;
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use core::marker::PhantomData;
use core::mem;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

/// An exclusive guard for the global `fan` service.
pub struct Fan {
    _private: (),
}

impl Fan {
    /// Initializes the `fan` service.
    ///
    /// Returns `None` when another [`Fan`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only `fan` guard.
        let res = unsafe { sys::fanInitialize() };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Opens a fan controller for `device_code`.
    pub fn open_controller(&self, device_code: u32) -> crate::Result<Controller<'_>> {
        let mut raw: sys::FanController = unsafe { mem::zeroed() };
        let res = unsafe { sys::fanOpenController(&mut raw, device_code) };
        crate::result::check(res)?;
        Ok(Controller {
            raw,
            _guard: PhantomData,
        })
    }
}

impl Drop for Fan {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `fan` service.
        unsafe {
            sys::fanExit();
        }
        OPEN.release();
    }
}

/// A fan controller child session.
pub struct Controller<'a> {
    raw: sys::FanController,
    _guard: PhantomData<&'a Fan>,
}

impl Controller<'_> {
    /// Sets the rotation speed level.
    ///
    /// Disabling the fan can damage the system.
    pub fn set_rotation_speed_level(&mut self, level: f32) -> crate::Result<()> {
        // SAFETY: the controller session is open and the argument is plain
        // data.
        let res = unsafe { sys::fanControllerSetRotationSpeedLevel(&mut self.raw, level) };
        crate::result::check(res)
    }

    /// Gets the rotation speed level.
    pub fn rotation_speed_level(&mut self) -> crate::Result<f32> {
        let mut level: f32 = 0.0;
        let res = unsafe { sys::fanControllerGetRotationSpeedLevel(&mut self.raw, &mut level) };
        crate::result::check(res)?;
        Ok(level)
    }
}

impl Drop for Controller<'_> {
    fn drop(&mut self) {
        // SAFETY: this controller session was opened by `fan` and is owned
        // here.
        unsafe {
            sys::fanControllerClose(&mut self.raw);
        }
    }
}

impl Fan {
    /// Gets the Service object for the actual fan service session.
    ///
    /// Calls `fanGetServiceSession`.
    pub fn service_session(&self) -> *mut sys::Service {
        unsafe { sys::fanGetServiceSession() }
    }
}
