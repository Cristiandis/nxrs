//! UART service wrappers from `switch/services/uart.h`.
//!
//! [`Uart`] is an exclusive guard for the global `uart` service.
//! [`PortSession`] wraps a port session and closes in `Drop`.
//!
//! A port session borrows its send and receive buffers until it is dropped.
//! [`PortSession::bind_port_event`] returns an owned event.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::uart::Uart;
//!
//! let uart = Uart::open()?.expect("uart already open");
//! let has_port = uart.has_port(nxrs_sys::UartPort_UartPort_MCU)?;
//! # let _ = has_port;
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use core::marker::PhantomData;
use core::mem;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

/// An exclusive guard for the global `uart` service.
pub struct Uart {
    _private: (),
}

impl Uart {
    /// Initializes the `uart` service.
    ///
    /// Returns `None` when another [`Uart`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only `uart` guard.
        let res = unsafe { sys::uartInitialize() };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Returns whether `port` exists.
    pub fn has_port(&self, port: sys::UartPort) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::uartHasPort(port, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns whether `port` exists for the debug service.
    pub fn has_port_for_dev(&self, port: sys::UartPortForDev) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::uartHasPortForDev(port, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns whether `baud_rate` is supported by `port`.
    pub fn is_supported_baud_rate(
        &self,
        port: sys::UartPort,
        baud_rate: u32,
    ) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::uartIsSupportedBaudRate(port, baud_rate, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns whether `baud_rate` is supported by `port` for the debug
    /// service.
    pub fn is_supported_baud_rate_for_dev(
        &self,
        port: sys::UartPortForDev,
        baud_rate: u32,
    ) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::uartIsSupportedBaudRateForDev(port, baud_rate, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns whether `flow_control_mode` is supported by `port`.
    pub fn is_supported_flow_control_mode(
        &self,
        port: sys::UartPort,
        flow_control_mode: sys::UartFlowControlMode,
    ) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::uartIsSupportedFlowControlMode(port, flow_control_mode, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns whether `flow_control_mode` is supported by `port` for the
    /// debug service.
    pub fn is_supported_flow_control_mode_for_dev(
        &self,
        port: sys::UartPortForDev,
        flow_control_mode: sys::UartFlowControlMode,
    ) -> crate::Result<bool> {
        let mut out = false;
        let res =
            unsafe { sys::uartIsSupportedFlowControlModeForDev(port, flow_control_mode, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns whether `port_event_type` is supported by `port`.
    pub fn is_supported_port_event(
        &self,
        port: sys::UartPort,
        port_event_type: sys::UartPortEventType,
    ) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::uartIsSupportedPortEvent(port, port_event_type, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns whether `port_event_type` is supported by `port` for the
    /// debug service.
    pub fn is_supported_port_event_for_dev(
        &self,
        port: sys::UartPortForDev,
        port_event_type: sys::UartPortEventType,
    ) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::uartIsSupportedPortEventForDev(port, port_event_type, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns whether `device_variation` is supported by `port`.
    pub fn is_supported_device_variation(
        &self,
        port: sys::UartPort,
        device_variation: u32,
    ) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::uartIsSupportedDeviceVariation(port, device_variation, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns whether `device_variation` is supported by `port` for the
    /// debug service.
    pub fn is_supported_device_variation_for_dev(
        &self,
        port: sys::UartPortForDev,
        device_variation: u32,
    ) -> crate::Result<bool> {
        let mut out = false;
        let res =
            unsafe { sys::uartIsSupportedDeviceVariationForDev(port, device_variation, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Creates a port session.
    pub fn create_port_session(&self) -> crate::Result<PortSession<'_>> {
        let mut raw: sys::UartPortSession = unsafe { mem::zeroed() };
        let res = unsafe { sys::uartCreatePortSession(&mut raw) };
        crate::result::check(res)?;
        Ok(PortSession {
            raw,
            _guard: PhantomData,
        })
    }
}

impl Drop for Uart {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `uart` service.
        unsafe {
            sys::uartExit();
        }
        OPEN.release();
    }
}

/// A UART port session.
///
/// The session borrows its send and receive buffers until it is dropped.
pub struct PortSession<'a> {
    raw: sys::UartPortSession,
    _guard: PhantomData<(&'a Uart, &'a mut [u8])>,
}

impl<'a> PortSession<'a> {
    /// Opens a port with the given buffers.
    ///
    /// Returns the output flag from libnx.
    #[allow(clippy::too_many_arguments)]
    pub fn open_port(
        &mut self,
        port: sys::UartPort,
        baud_rate: u32,
        flow_control_mode: sys::UartFlowControlMode,
        device_variation: u32,
        is_invert_tx: bool,
        is_invert_rx: bool,
        is_invert_rts: bool,
        is_invert_cts: bool,
        send_buffer: &'a mut [u8],
        receive_buffer: &'a mut [u8],
    ) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe {
            sys::uartPortSessionOpenPort(
                &mut self.raw,
                &mut out,
                port,
                baud_rate,
                flow_control_mode,
                device_variation,
                is_invert_tx,
                is_invert_rx,
                is_invert_rts,
                is_invert_cts,
                send_buffer.as_mut_ptr().cast(),
                send_buffer.len() as u64,
                receive_buffer.as_mut_ptr().cast(),
                receive_buffer.len() as u64,
            )
        };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Opens a port for the debug service with the given buffers.
    ///
    /// Returns the output flag from libnx.
    #[allow(clippy::too_many_arguments)]
    pub fn open_port_for_dev(
        &mut self,
        port: sys::UartPortForDev,
        baud_rate: u32,
        flow_control_mode: sys::UartFlowControlMode,
        device_variation: u32,
        is_invert_tx: bool,
        is_invert_rx: bool,
        is_invert_rts: bool,
        is_invert_cts: bool,
        send_buffer: &'a mut [u8],
        receive_buffer: &'a mut [u8],
    ) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe {
            sys::uartPortSessionOpenPortForDev(
                &mut self.raw,
                &mut out,
                port,
                baud_rate,
                flow_control_mode,
                device_variation,
                is_invert_tx,
                is_invert_rx,
                is_invert_rts,
                is_invert_cts,
                send_buffer.as_mut_ptr().cast(),
                send_buffer.len() as u64,
                receive_buffer.as_mut_ptr().cast(),
                receive_buffer.len() as u64,
            )
        };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the writable length.
    pub fn writable_length(&mut self) -> crate::Result<u64> {
        let mut out: u64 = 0;
        let res = unsafe { sys::uartPortSessionGetWritableLength(&mut self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Sends data.
    ///
    /// Returns the output size.
    pub fn send(&mut self, data: &[u8]) -> crate::Result<u64> {
        let mut out: u64 = 0;
        let res = unsafe {
            sys::uartPortSessionSend(&mut self.raw, data.as_ptr().cast(), data.len(), &mut out)
        };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the readable length.
    pub fn readable_length(&mut self) -> crate::Result<u64> {
        let mut out: u64 = 0;
        let res = unsafe { sys::uartPortSessionGetReadableLength(&mut self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Receives data into `data`.
    ///
    /// Returns the output size.
    pub fn receive(&mut self, data: &mut [u8]) -> crate::Result<u64> {
        let mut out: u64 = 0;
        let res = unsafe {
            sys::uartPortSessionReceive(
                &mut self.raw,
                data.as_mut_ptr().cast(),
                data.len(),
                &mut out,
            )
        };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Unbinds a port event.
    ///
    /// Returns the output flag from libnx.
    pub fn unbind_port_event(
        &mut self,
        port_event_type: sys::UartPortEventType,
    ) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe {
            sys::uartPortSessionUnbindPortEvent(&mut self.raw, port_event_type, &mut out)
        };
        crate::result::check(res)?;
        Ok(out)
    }
}

impl Drop for PortSession<'_> {
    fn drop(&mut self) {
        // SAFETY: this value owns the port session.
        unsafe {
            sys::uartPortSessionClose(&mut self.raw);
        }
    }
}

impl Uart {
    /// Gets the Service object for the actual uart service session.
    ///
    /// Calls `uartGetServiceSession`.
    pub fn service_session(&self) -> *mut sys::Service {
        unsafe { sys::uartGetServiceSession() }
    }
}

impl PortSession<'_> {
    /// Binds the port event.
    ///
    /// Calls `uartPortSessionBindPortEvent`.
    pub fn bind_port_event(
        &mut self,
        port_event_type: sys::UartPortEventType,
        threshold: sys::s64,
    ) -> crate::Result<(bool, crate::sync::Event)> {
        let mut out: bool = false;
        // SAFETY: zero is a valid value for this plain struct.
        let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe {
            sys::uartPortSessionBindPortEvent(
                &mut self.raw,
                port_event_type,
                threshold,
                &mut out,
                &mut out_event,
            )
        };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok((out, unsafe { crate::sync::Event::from_raw(out_event) }))
    }
}
