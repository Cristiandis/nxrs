//! GPIO service wrappers from `switch/services/gpio.h`.
//!
//! [`Gpio`] is an exclusive guard for the global `gpio` service.
//! [`PadSession`] wraps a GPIO pin session and closes it in `Drop`.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::gpio::Gpio;
//!
//! let gpio = Gpio::open()?.expect("gpio already open");
//! let mut pad = gpio.open_session(nxrs_sys::GpioPadName_GpioPadName_SdCd)?;
//! let value = pad.value()?;
//! # let _ = value;
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use core::marker::PhantomData;
use core::mem;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

/// An exclusive guard for the global `gpio` service.
pub struct Gpio {
    _private: (),
}

impl Gpio {
    /// Initializes the `gpio` service.
    ///
    /// Returns `None` when another [`Gpio`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only `gpio` guard.
        let res = unsafe { sys::gpioInitialize() };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Opens a pin session for `name`.
    pub fn open_session(&self, name: sys::GpioPadName) -> crate::Result<PadSession<'_>> {
        let mut raw: sys::GpioPadSession = unsafe { mem::zeroed() };
        let res = unsafe { sys::gpioOpenSession(&mut raw, name) };
        crate::result::check(res)?;
        Ok(PadSession {
            raw,
            _guard: PhantomData,
        })
    }

    /// Opens a pin session for a raw `device_code` and `access_mode`.
    pub fn open_session2(
        &self,
        device_code: u32,
        access_mode: u32,
    ) -> crate::Result<PadSession<'_>> {
        let mut raw: sys::GpioPadSession = unsafe { mem::zeroed() };
        let res = unsafe { sys::gpioOpenSession2(&mut raw, device_code, access_mode) };
        crate::result::check(res)?;
        Ok(PadSession {
            raw,
            _guard: PhantomData,
        })
    }

    /// Returns whether the wake event is active for `name`.
    pub fn is_wake_event_active(&self, name: sys::GpioPadName) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::gpioIsWakeEventActive(&mut out, name) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns whether the wake event is active for `device_code`.
    pub fn is_wake_event_active2(&self, device_code: u32) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::gpioIsWakeEventActive2(&mut out, device_code) };
        crate::result::check(res)?;
        Ok(out)
    }
}

impl Drop for Gpio {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `gpio` service.
        unsafe {
            sys::gpioExit();
        }
        OPEN.release();
    }
}

/// A GPIO pin session.
pub struct PadSession<'a> {
    raw: sys::GpioPadSession,
    _guard: PhantomData<&'a Gpio>,
}

impl PadSession<'_> {
    /// Sets the pin direction.
    pub fn set_direction(&mut self, dir: sys::GpioDirection) -> crate::Result<()> {
        let res = unsafe { sys::gpioPadSetDirection(&mut self.raw, dir) };
        crate::result::check(res)
    }

    /// Gets the pin direction.
    pub fn direction(&mut self) -> crate::Result<sys::GpioDirection> {
        let mut out: sys::GpioDirection = 0;
        let res = unsafe { sys::gpioPadGetDirection(&mut self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Sets the interrupt mode.
    pub fn set_interrupt_mode(&mut self, mode: sys::GpioInterruptMode) -> crate::Result<()> {
        let res = unsafe { sys::gpioPadSetInterruptMode(&mut self.raw, mode) };
        crate::result::check(res)
    }

    /// Gets the interrupt mode.
    pub fn interrupt_mode(&mut self) -> crate::Result<sys::GpioInterruptMode> {
        let mut out: sys::GpioInterruptMode = 0;
        let res = unsafe { sys::gpioPadGetInterruptMode(&mut self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Enables or disables the interrupt.
    pub fn set_interrupt_enable(&mut self, en: bool) -> crate::Result<()> {
        let res = unsafe { sys::gpioPadSetInterruptEnable(&mut self.raw, en) };
        crate::result::check(res)
    }

    /// Returns whether the interrupt is enabled.
    pub fn interrupt_enable(&mut self) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::gpioPadGetInterruptEnable(&mut self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the interrupt status.
    pub fn interrupt_status(&mut self) -> crate::Result<sys::GpioInterruptStatus> {
        let mut out: sys::GpioInterruptStatus = 0;
        let res = unsafe { sys::gpioPadGetInterruptStatus(&mut self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Clears the interrupt status.
    pub fn clear_interrupt_status(&mut self) -> crate::Result<()> {
        // SAFETY: the pin session is open.
        let res = unsafe { sys::gpioPadClearInterruptStatus(&mut self.raw) };
        crate::result::check(res)
    }

    /// Sets the pin value.
    pub fn set_value(&mut self, value: sys::GpioValue) -> crate::Result<()> {
        let res = unsafe { sys::gpioPadSetValue(&mut self.raw, value) };
        crate::result::check(res)
    }

    /// Gets the pin value.
    pub fn value(&mut self) -> crate::Result<sys::GpioValue> {
        let mut out: sys::GpioValue = 0;
        let res = unsafe { sys::gpioPadGetValue(&mut self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Enables or disables debounce.
    pub fn set_debounce_enabled(&mut self, en: bool) -> crate::Result<()> {
        let res = unsafe { sys::gpioPadSetDebounceEnabled(&mut self.raw, en) };
        crate::result::check(res)
    }

    /// Returns whether debounce is enabled.
    pub fn debounce_enabled(&mut self) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::gpioPadGetDebounceEnabled(&mut self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Sets the debounce time in milliseconds.
    pub fn set_debounce_time(&mut self, ms: i32) -> crate::Result<()> {
        let res = unsafe { sys::gpioPadSetDebounceTime(&mut self.raw, ms) };
        crate::result::check(res)
    }

    /// Gets the debounce time in milliseconds.
    pub fn debounce_time(&mut self) -> crate::Result<i32> {
        let mut out: sys::s32 = 0;
        let res = unsafe { sys::gpioPadGetDebounceTime(&mut self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }
}

impl Drop for PadSession<'_> {
    fn drop(&mut self) {
        // SAFETY: this pin session was opened by the `gpio` service and is
        // owned here.
        unsafe {
            sys::gpioPadClose(&mut self.raw);
        }
    }
}

impl Gpio {
    /// Gets the Service object for the actual gpio service session.
    ///
    /// Calls `gpioGetServiceSession`.
    pub fn service_session(&self) -> *mut sys::Service {
        unsafe { sys::gpioGetServiceSession() }
    }
}

impl PadSession<'_> {
    /// Returns an event that is signaled by the interrupt of this pad.
    ///
    /// Calls `gpioPadBindInterrupt`.
    pub fn bind_interrupt(&mut self) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::gpioPadBindInterrupt(&mut self.raw, &mut out) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out) })
    }

    /// Stops signaling the event from `bind_interrupt`.
    ///
    /// Calls `gpioPadUnbindInterrupt`.
    pub fn unbind_interrupt(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::gpioPadUnbindInterrupt(&mut self.raw) };
        crate::result::check(res)
    }
}
