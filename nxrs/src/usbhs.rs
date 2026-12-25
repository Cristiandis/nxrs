//! USB host service wrappers from `switch/services/usbhs.h`.
//!
//! [`UsbHs`] is an exclusive guard for the global `usb:hs` service.
//! [`ClientIf`] and [`ClientEp`] wrap interface and endpoint sessions and close
//! them in `Drop`.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::usbhs::UsbHs;
//!
//! let usb = UsbHs::open()?.expect("usbhs already open");
//! let filter = unsafe { core::mem::zeroed() };
//! let mut interfaces = [unsafe { core::mem::zeroed() }; 4];
//! let count = usb.query_available_interfaces(&filter, &mut interfaces)?;
//! # let _ = count;
//! # Ok::<(), nxrs::Error>(())
//! ```

use core::mem;
use crate::guard::Guard;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

/// An exclusive guard for the global `usb:hs` service.
pub struct UsbHs {
    _private: (),
}

impl UsbHs {
    /// Initializes the `usb:hs` service.
    ///
    /// Returns `None` when another [`UsbHs`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !OPEN.acquire()
        {
            return Ok(None);
        }
        // SAFETY: this process holds the only `usb:hs` guard.
        let res = unsafe { sys::usbHsInitialize() };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Queries all USB interfaces matching `filter`.
    ///
    /// Returns the total number of output entries.
    pub fn query_all_interfaces(
        &self,
        filter: &sys::UsbHsInterfaceFilter,
        interfaces: &mut [sys::UsbHsInterface],
    ) -> crate::Result<usize> {
        let mut total: sys::s32 = 0;
        // size, and `total` is writable.
        let res = unsafe {
            sys::usbHsQueryAllInterfaces(
                filter,
                interfaces.as_mut_ptr(),
                mem::size_of_val(interfaces),
                &mut total,
            )
        };
        crate::result::check(res)?;
        Ok(total.max(0) as usize)
    }

    /// Queries available USB interfaces matching `filter`.
    ///
    /// Returns the total number of output entries.
    pub fn query_available_interfaces(
        &self,
        filter: &sys::UsbHsInterfaceFilter,
        interfaces: &mut [sys::UsbHsInterface],
    ) -> crate::Result<usize> {
        let mut total: sys::s32 = 0;
        // size, and `total` is writable.
        let res = unsafe {
            sys::usbHsQueryAvailableInterfaces(
                filter,
                interfaces.as_mut_ptr(),
                mem::size_of_val(interfaces),
                &mut total,
            )
        };
        crate::result::check(res)?;
        Ok(total.max(0) as usize)
    }

    /// Queries acquired USB interfaces.
    ///
    /// Returns the total number of output entries.
    pub fn query_acquired_interfaces(
        &self,
        interfaces: &mut [sys::UsbHsInterface],
    ) -> crate::Result<usize> {
        let mut total: sys::s32 = 0;
        // writable.
        let res = unsafe {
            sys::usbHsQueryAcquiredInterfaces(
                interfaces.as_mut_ptr(),
                mem::size_of_val(interfaces),
                &mut total,
            )
        };
        crate::result::check(res)?;
        Ok(total.max(0) as usize)
    }

    /// Acquires the interface described by `interface`.
    pub fn acquire(&self, interface: &mut sys::UsbHsInterface) -> crate::Result<ClientIf<'_>> {
        let mut raw: sys::UsbHsClientIfSession = unsafe { mem::zeroed() };
        // guard is open.
        let res = unsafe { sys::usbHsAcquireUsbIf(&mut raw, interface) };
        crate::result::check(res)?;
        Ok(ClientIf { raw, _guard: core::marker::PhantomData })
    }
}

impl Drop for UsbHs {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `usb:hs` service.
        unsafe {
            sys::usbHsExit();
        }
        OPEN.release();
    }
}

/// An acquired USB interface session.
pub struct ClientIf<'a> {
    raw: sys::UsbHsClientIfSession,
    _guard: core::marker::PhantomData<&'a UsbHs>,
}

impl ClientIf<'_> {
    /// Selects interface `id` and returns the interface info.
    pub fn set_interface(&mut self, id: u8) -> crate::Result<sys::UsbHsInterfaceInfo> {
        let mut inf: sys::UsbHsInterfaceInfo = unsafe { mem::zeroed() };
        let res = unsafe { sys::usbHsIfSetInterface(&mut self.raw, &mut inf, id) };
        crate::result::check(res)?;
        Ok(inf)
    }

    /// Gets the current interface info.
    pub fn get_interface(&mut self) -> crate::Result<sys::UsbHsInterfaceInfo> {
        let mut inf: sys::UsbHsInterfaceInfo = unsafe { mem::zeroed() };
        let res = unsafe { sys::usbHsIfGetInterface(&mut self.raw, &mut inf) };
        crate::result::check(res)?;
        Ok(inf)
    }

    /// Gets alternate interface `id` info.
    pub fn get_alternate_interface(
        &mut self,
        id: u8,
    ) -> crate::Result<sys::UsbHsInterfaceInfo> {
        let mut inf: sys::UsbHsInterfaceInfo = unsafe { mem::zeroed() };
        let res = unsafe {
            sys::usbHsIfGetAlternateInterface(&mut self.raw, &mut inf, id)
        };
        crate::result::check(res)?;
        Ok(inf)
    }

    /// Gets the current USB frame number.
    pub fn current_frame(&mut self) -> crate::Result<u32> {
        let mut out: u32 = 0;
        let res = unsafe { sys::usbHsIfGetCurrentFrame(&mut self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Runs a control transfer.
    ///
    /// `w_length` is clamped to the length of `buffer`. Returns the
    /// transferred size.
    pub fn ctrl_xfer(
        &mut self,
        bm_request_type: u8,
        b_request: u8,
        w_value: u16,
        w_index: u16,
        w_length: u16,
        buffer: &mut [u8],
    ) -> crate::Result<u32> {
        let length = w_length.min(buffer.len() as u16);
        let mut transferred: u32 = 0;
        // writable, and the interface session is open.
        let res = unsafe {
            sys::usbHsIfCtrlXfer(
                &mut self.raw,
                bm_request_type,
                b_request,
                w_value,
                w_index,
                length,
                buffer.as_mut_ptr().cast(),
                &mut transferred,
            )
        };
        crate::result::check(res)?;
        Ok(transferred)
    }

    /// Opens an endpoint session.
    pub fn open_endpoint(
        &mut self,
        max_urb_count: u16,
        max_xfer_size: u32,
        descriptor: &mut sys::usb_endpoint_descriptor,
    ) -> crate::Result<ClientEp> {
        let mut raw: sys::UsbHsClientEpSession = unsafe { mem::zeroed() };
        // session is open.
        let res = unsafe {
            sys::usbHsIfOpenUsbEp(
                &mut self.raw,
                &mut raw,
                max_urb_count,
                max_xfer_size,
                descriptor,
            )
        };
        crate::result::check(res)?;
        Ok(ClientEp {
            raw,
            post_buf: None,
            batch_buf: None,
            smmu_buf: None,
            report_ring_buf: None,
        })
    }

    /// Resets the USB device.
    pub fn reset_device(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::usbHsIfResetDevice(&mut self.raw) };
        crate::result::check(res)
    }
}

impl ClientIf<'_> {
    /// Returns the interface ID.
    ///
    /// Calls libnx's `usbHsIfGetID`.
    pub fn id(&mut self) -> i32 {
        unsafe { sys::nxrs_inline_usbHsIfGetID(&mut self.raw) }
    }

    /// Returns `true` when the interface session is active.
    ///
    /// Calls libnx's `usbHsIfIsActive`.
    pub fn is_active(&mut self) -> bool {
        unsafe { sys::nxrs_inline_usbHsIfIsActive(&mut self.raw) }
    }
}

impl Drop for ClientIf<'_> {
    fn drop(&mut self) {
        // SAFETY: this interface session was opened by `usb:hs` and is owned
        // here.
        unsafe {
            sys::usbHsIfClose(&mut self.raw);
        }
    }
}

/// An open USB endpoint session.
pub struct ClientEp {
    raw: sys::UsbHsClientEpSession,
    post_buf: Option<&'static mut [u8]>,
    batch_buf: Option<&'static mut [u8]>,
    smmu_buf: Option<&'static mut [u8]>,
    report_ring_buf: Option<&'static mut [u8]>,
}

impl ClientEp {
    /// Runs a synchronous data transfer on the endpoint.
    ///
    /// Returns the transferred size.
    pub fn post_buffer(&mut self, buffer: &mut [u8]) -> crate::Result<u32> {
        let mut transferred: u32 = 0;
        // writable, and the endpoint session is open.
        let res = unsafe {
            sys::usbHsEpPostBuffer(
                &mut self.raw,
                buffer.as_mut_ptr().cast(),
                buffer.len() as u32,
                &mut transferred,
            )
        };
        crate::result::check(res)?;
        Ok(transferred)
    }

    /// Gets pending transfer reports.
    ///
    /// Returns the number of entries written.
    pub fn get_xfer_report(
        &mut self,
        reports: &mut [sys::UsbHsXferReport],
    ) -> crate::Result<usize> {
        let max = reports.len().min(u32::MAX as usize) as u32;
        let mut count: u32 = 0;
        // writable, and the endpoint session is open.
        let res = unsafe {
            sys::usbHsEpGetXferReport(&mut self.raw, reports.as_mut_ptr(), max, &mut count)
        };
        crate::result::check(res)?;
        Ok(count as usize)
    }
}

impl Drop for ClientEp {
    fn drop(&mut self) {
        // SAFETY: this endpoint session was opened by `usb:hs` and is owned
        // here.
        unsafe {
            sys::usbHsEpClose(&mut self.raw);
        }
    }
}

impl ClientEp {
    /// Returns the size of the report ring buffer.
    ///
    /// Calls libnx's `usbHsEpGetReportRingSize`.
    pub fn report_ring_size(&mut self) -> u32 {
        // SAFETY: the endpoint session is open.
        unsafe { sys::nxrs_inline_usbHsEpGetReportRingSize(&mut self.raw) }
    }

    /// Returns a wait token for the transfer event.
    ///
    /// Calls libnx's `usbHsEpGetXferEvent` and
    /// `waiterForEvent`. Returns `None` when libnx has no event.
    pub fn xfer_wait_token(&mut self) -> Option<crate::sync::WaitToken<'_>> {
        // SAFETY: the endpoint session is open.
        let event = unsafe { sys::nxrs_inline_usbHsEpGetXferEvent(&mut self.raw) };
        if event.is_null() {
            return None;
        }
        // SAFETY: `event` points into the open endpoint session and the token
        // borrows `self`.
        let raw = unsafe { sys::nxrs_inline_waiterForEvent(event) };
        Some(crate::sync::WaitToken::from_waitable(raw))
    }
}

impl UsbHs {
    /// Returns the raw `usb:hs` service session.
    pub fn service_session() -> *mut sys::Service {
        unsafe { sys::usbHsGetServiceSession() }
    }
}

impl ClientEp {
    /// Runs an asynchronous batched transfer.
    /// Runs an asynchronous batched transfer.
    ///
    /// # Panics
    ///
    /// Panics if `urb_count` exceeds `urbs.len()` or a batch buffer is
    /// already in flight.
    pub fn batch_buffer_async(
        &mut self,
        buffer: &'static mut [u8],
        urbs: &mut [u32],
        urb_count: u32,
        id: u64,
        unk1: u32,
        unk2: u32,
    ) -> crate::Result<u32> {
        assert!(
            urb_count as usize <= urbs.len(),
            "urb_count must not exceed urbs length"
        );
        assert!(self.batch_buf.is_none(), "a batch buffer is already in flight");
        let mut xfer_id: u32 = 0;
        // SAFETY: `buffer` and `urbs` are writable and the endpoint is open.
        let res = unsafe {
            sys::usbHsEpBatchBufferAsync(
                &mut self.raw,
                buffer.as_mut_ptr().cast(),
                urbs.as_mut_ptr(),
                urb_count,
                id,
                unk1,
                unk2,
                &mut xfer_id,
            )
        };
        crate::result::check(res)?;
        self.batch_buf = Some(buffer);
        Ok(xfer_id)
    }

    /// Releases the buffer held by a completed batch transfer.
    pub fn release_batch_buffer(&mut self) -> Option<&'static mut [u8]> {
        self.batch_buf.take()
    }

    /// Creates an SMMU space for `buffer`.
    /// Creates an SMMU space for `buffer`.
    ///
    /// # Panics
    ///
    /// Panics if an SMMU buffer is already in use.
    pub fn create_smmu_space(&mut self, buffer: &'static mut [u8]) -> crate::Result<()> {
        assert!(self.smmu_buf.is_none(), "an SMMU buffer is already in use");
        let res = unsafe {
            sys::usbHsEpCreateSmmuSpace(&mut self.raw, buffer.as_mut_ptr().cast(), buffer.len() as u32)
        };
        crate::result::check(res)?;
        self.smmu_buf = Some(buffer);
        Ok(())
    }

    /// Releases the SMMU buffer.
    pub fn release_smmu_buffer(&mut self) -> Option<&'static mut [u8]> {
        self.smmu_buf.take()
    }

    /// Posts a buffer asynchronously.
    /// Posts a buffer asynchronously.
    ///
    /// `buffer` must live until the transfer completes. The endpoint keeps
    /// it alive; call [`ClientEp::release_post_buffer`] after completion.
    ///
    /// # Panics
    ///
    /// Panics if a post buffer is already in flight.
    pub fn post_buffer_async(
        &mut self,
        buffer: &'static mut [u8],
        id: u64,
    ) -> crate::Result<u32> {
        assert!(self.post_buf.is_none(), "a post buffer is already in flight");
        let mut xfer_id: u32 = 0;
        let res = unsafe {
            sys::usbHsEpPostBufferAsync(
                &mut self.raw,
                buffer.as_mut_ptr().cast(),
                buffer.len() as u32,
                id,
                &mut xfer_id,
            )
        };
        crate::result::check(res)?;
        self.post_buf = Some(buffer);
        Ok(xfer_id)
    }

    /// Releases the buffer held by a completed post transfer.
    pub fn release_post_buffer(&mut self) -> Option<&'static mut [u8]> {
        self.post_buf.take()
    }

    /// Shares a report ring buffer.
    /// Shares a report ring buffer.
    ///
    /// # Panics
    ///
    /// Panics if a report ring buffer is already in use.
    pub fn share_report_ring(&mut self, buffer: &'static mut [u8]) -> crate::Result<()> {
        assert!(self.report_ring_buf.is_none(), "a report ring buffer is already in use");
        let res = unsafe {
            sys::usbHsEpShareReportRing(&mut self.raw, buffer.as_mut_ptr().cast(), buffer.len())
        };
        crate::result::check(res)?;
        self.report_ring_buf = Some(buffer);
        Ok(())
    }

    /// Releases the report ring buffer.
    pub fn release_report_ring(&mut self) -> Option<&'static mut [u8]> {
        self.report_ring_buf.take()
    }
}
pub fn usb_hs_create_interface_available_event(out_event: &mut sys::Event, autoclear: bool, index: sys::u8_, filter: &sys::UsbHsInterfaceFilter) -> crate::Result<()> {
    let res = unsafe { sys::usbHsCreateInterfaceAvailableEvent(out_event, autoclear, index, filter) };
    crate::result::check(res)
}
pub fn usb_hs_destroy_interface_available_event(event: &mut sys::Event, index: sys::u8_) -> crate::Result<()> {
    let res = unsafe { sys::usbHsDestroyInterfaceAvailableEvent(event, index) };
    crate::result::check(res)
}
pub fn usb_hs_get_interface_state_change_event() -> *mut sys::Event {
    unsafe { sys::usbHsGetInterfaceStateChangeEvent() }
}
