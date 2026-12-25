//! USB communications wrapper from `switch/runtime/devices/usb_comms.h`.
//!
//! [`UsbComms`] is an exclusive guard for the USB comms driver. It initializes
//! the driver on creation and exits it in `Drop`.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::usb::UsbComms;
//!
//! if let Some(usb) = UsbComms::open()? {
//!     let mut buf = [0u8; 64];
//!     let n = usb.read(&mut buf);
//! #   let _ = n;
//! }
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

/// An exclusive guard for the USB comms driver.
///
/// The guard can also keep one asynchronous read buffer and one asynchronous
/// write buffer alive until their result calls complete.
pub struct UsbComms {
    read_buf: Option<&'static mut [u8]>,
    read_urb: u32,
    read_in_flight: bool,
    write_buf: Option<&'static mut [u8]>,
    write_urb: u32,
    write_in_flight: bool,
}

impl UsbComms {
    /// Initializes USB comms with one interface.
    ///
    /// Returns `None` when another [`UsbComms`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !OPEN.acquire()
        {
            return Ok(None);
        }
        // SAFETY: this process holds the only USB comms guard.
        let res = unsafe { sys::usbCommsInitialize() };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self {
            read_buf: None,
            read_urb: 0,
            read_in_flight: false,
            write_buf: None,
            write_urb: 0,
            write_in_flight: false,
        }))
    }

    /// Starts an asynchronous read on `interface`.
    ///
    /// `buf` must be page-aligned and no larger than one page (4096 bytes).
    /// The guard keeps `buf` alive until [`UsbComms::finish_read`] completes.
    ///
    /// # Panics
    ///
    /// Panics if `buf` is empty, not page-aligned, larger than 4096 bytes, or
    /// an asynchronous read is already in flight.
    pub fn read_async(
        &mut self,
        buf: &'static mut [u8],
        interface: u32,
    ) -> crate::Result<()> {
        assert!(!self.read_in_flight, "an async USB read is in flight");
        assert!(!buf.is_empty(), "USB buffer must not be empty");
        assert!(buf.len() <= 0x1000, "USB buffer must fit in one page");
        assert!(
            buf.as_ptr() as usize % 0x1000 == 0,
            "USB buffer must be page-aligned"
        );
        let mut urb = 0;
        // SAFETY: the buffer is valid for the call, page-aligned, and at most
        // one page. The guard keeps it alive until `finish_read`.
        let res = unsafe {
            sys::usbCommsReadAsync(
                buf.as_mut_ptr().cast(),
                buf.len(),
                &mut urb,
                interface,
            )
        };
        crate::result::check(res)?;
        self.read_buf = Some(buf);
        self.read_urb = urb;
        self.read_in_flight = true;
        Ok(())
    }

    /// Completes an asynchronous read and returns the transferred byte count.
    ///
    ///
    /// # Panics
    ///
    /// Panics if no asynchronous read is in flight.
    pub fn finish_read(&mut self, interface: u32) -> crate::Result<(usize, &'static mut [u8])> {
        assert!(self.read_in_flight, "no async USB read is in flight");
        let mut transferred = 0;
        // SAFETY: the URB id came from `usbCommsReadAsync` and the output
        // pointer is writable.
        let res = unsafe {
            sys::usbCommsGetReadResult(self.read_urb, &mut transferred, interface)
        };
        crate::result::check(res)?;
        let buf = self.read_buf.take().expect("read buffer missing");
        self.read_in_flight = false;
        Ok((transferred as usize, buf))
    }

    /// Starts an asynchronous write on `interface`.
    ///
    /// `buf` must be page-aligned and no larger than one page (4096 bytes).
    /// The guard keeps `buf` alive until [`UsbComms::finish_write`] completes.
    ///
    /// # Panics
    ///
    /// Panics if `buf` is empty, not page-aligned, larger than 4096 bytes, or
    /// an asynchronous write is already in flight.
    pub fn write_async(
        &mut self,
        buf: &'static mut [u8],
        interface: u32,
    ) -> crate::Result<()> {
        assert!(!self.write_in_flight, "an async USB write is in flight");
        assert!(!buf.is_empty(), "USB buffer must not be empty");
        assert!(buf.len() <= 0x1000, "USB buffer must fit in one page");
        assert!(
            buf.as_ptr() as usize % 0x1000 == 0,
            "USB buffer must be page-aligned"
        );
        let mut urb = 0;
        // SAFETY: the buffer is valid for the call, page-aligned, and at most
        // one page. The guard keeps it alive until `finish_write`.
        let res = unsafe {
            sys::usbCommsWriteAsync(
                buf.as_mut_ptr().cast(),
                buf.len(),
                &mut urb,
                interface,
            )
        };
        crate::result::check(res)?;
        self.write_buf = Some(buf);
        self.write_urb = urb;
        self.write_in_flight = true;
        Ok(())
    }

    /// Completes an asynchronous write and returns the transferred byte count.
    ///
    ///
    /// # Panics
    ///
    /// Panics if no asynchronous write is in flight.
    pub fn finish_write(&mut self, interface: u32) -> crate::Result<usize> {
        assert!(self.write_in_flight, "no async USB write is in flight");
        let mut transferred = 0;
        // SAFETY: the URB id came from `usbCommsWriteAsync` and the output
        // pointer is writable.
        let res = unsafe {
            sys::usbCommsGetWriteResult(self.write_urb, &mut transferred, interface)
        };
        crate::result::check(res)?;
        self.write_buf = None;
        self.write_in_flight = false;
        Ok(transferred as usize)
    }

    /// Sets whether read or write failures cause a fatal error.
    pub fn set_error_handling(&self, fatal: bool) {
        unsafe {
            sys::usbCommsSetErrorHandling(fatal);
        }
    }

    /// Reads data on the default interface into `buf` and returns the byte
    /// count.
    pub fn read(&self, buf: &mut [u8]) -> usize {
        unsafe { sys::usbCommsRead(buf.as_mut_ptr().cast(), buf.len()) }
    }

    /// Writes data on the default interface and returns the byte count.
    pub fn write(&self, data: &[u8]) -> usize {
        unsafe { sys::usbCommsWrite(data.as_ptr().cast(), data.len()) }
    }

    /// Reads data on `interface` into `buf` and returns the byte count.
    pub fn read_ex(&self, interface: u32, buf: &mut [u8]) -> usize {
        unsafe { sys::usbCommsReadEx(buf.as_mut_ptr().cast(), buf.len(), interface) }
    }

    /// Writes data on `interface` and returns the byte count.
    pub fn write_ex(&self, interface: u32, data: &[u8]) -> usize {
        unsafe { sys::usbCommsWriteEx(data.as_ptr().cast(), data.len(), interface) }
    }
}

impl Drop for UsbComms {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open USB comms driver.
        unsafe {
            sys::usbCommsExit();
        }
        OPEN.release();
    }
}

impl UsbComms {
    /// Initializes USB comms with custom interface info and IDs.
    ///
    /// Calls `usbCommsInitializeEx`. Returns `None` when another
    /// [`UsbComms`] guard is already alive. `infos` must not be empty.
    pub fn open_with(
        infos: &[sys::UsbCommsInterfaceInfo],
        id_vendor: u16,
        id_product: u16,
    ) -> crate::Result<Option<Self>> {
        if infos.is_empty() {
            return Err(crate::Error::from_raw(1).unwrap());
        }
        if !OPEN.acquire()
        {
            return Ok(None);
        }
        // SAFETY: this process holds the only USB comms guard, `infos` is
        // readable for its length, and the IDs are plain values.
        let res = unsafe {
            sys::usbCommsInitializeEx(
                infos.len().min(u32::MAX as usize) as u32,
                infos.as_ptr(),
                id_vendor,
                id_product,
            )
        };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self {
            read_buf: None,
            read_urb: 0,
            read_in_flight: false,
            write_buf: None,
            write_urb: 0,
            write_in_flight: false,
        }))
    }

    /// Returns a wait token for the read completion event of `interface`.
    ///
    /// Calls `usbCommsGetReadCompletionEvent` and then libnx's
    /// `waiterForEvent`. Returns `None` when libnx has no event for the
    /// interface.
    pub fn read_completion_wait_token(
        &self,
        interface: u32,
    ) -> Option<crate::sync::WaitToken<'_>> {
        // SAFETY: the guard owns the USB comms driver and the interface is a
        // plain value.
        let event = unsafe { sys::usbCommsGetReadCompletionEvent(interface) };
        if event.is_null() {
            return None;
        }
        // SAFETY: `event` is owned by libnx and stays valid while the driver
        // is open.
        let raw = unsafe { sys::nxrs_inline_waiterForEvent(event) };
        Some(crate::sync::WaitToken::from_waitable(raw))
    }

    /// Returns a wait token for the write completion event of `interface`.
    ///
    /// Calls `usbCommsGetWriteCompletionEvent` and then libnx's
    /// `waiterForEvent`. Returns `None` when libnx has no event for the
    /// interface.
    pub fn write_completion_wait_token(
        &self,
        interface: u32,
    ) -> Option<crate::sync::WaitToken<'_>> {
        // SAFETY: the guard owns the USB comms driver and the interface is a
        // plain value.
        let event = unsafe { sys::usbCommsGetWriteCompletionEvent(interface) };
        if event.is_null() {
            return None;
        }
        // SAFETY: `event` is owned by libnx and stays valid while the driver
        // is open.
        let raw = unsafe { sys::nxrs_inline_waiterForEvent(event) };
        Some(crate::sync::WaitToken::from_waitable(raw))
    }
}
