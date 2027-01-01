//! USB device service wrappers from `switch/services/usbds.h`.
//!
//! [`UsbDs`] is an exclusive guard for the global `usb:ds` service.
//! [`Interface`] and [`Endpoint`] wrap child sessions and close them in `Drop`.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::usbds::UsbDs;
//!
//! let usb = UsbDs::open()?.expect("usbds already open");
//! let state = usb.get_state()?;
//! # let _ = state;
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use crate::sync::WaitToken;
use core::cell::Cell;
use core::ffi::CStr;
use core::marker::PhantomData;
use core::mem;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

/// An exclusive guard for the global `usb:ds` service.
pub struct UsbDs {
    _private: (),
}

impl UsbDs {
    /// Initializes the `usb:ds` service.
    ///
    /// Returns `None` when another [`UsbDs`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only `usb:ds` guard.
        let res = unsafe { sys::usbDsInitialize() };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Waits until the USB device service is ready.
    pub fn wait_ready(&self, timeout_ns: u64) -> crate::Result<()> {
        let res = unsafe { sys::usbDsWaitReady(timeout_ns) };
        crate::result::check(res)
    }

    /// Parses a report entry with `urb_id`.
    ///
    /// Returns the requested and transferred sizes.
    pub fn parse_report_data(
        &self,
        reportdata: &mut sys::UsbDsReportData,
        urb_id: u32,
    ) -> crate::Result<(u32, u32)> {
        let mut requested: u32 = 0;
        let mut transferred: u32 = 0;
        let res = unsafe {
            sys::usbDsParseReportData(reportdata, urb_id, &mut requested, &mut transferred)
        };
        crate::result::check(res)?;
        Ok((requested, transferred))
    }

    /// Gets the USB device state.
    pub fn get_state(&self) -> crate::Result<sys::UsbState> {
        let mut out: sys::UsbState = unsafe { mem::zeroed() };
        let res = unsafe { sys::usbDsGetState(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets a device interface session on systems before 5.0.0.
    pub fn get_ds_interface(
        &self,
        descriptor: &mut sys::usb_interface_descriptor,
        interface_name: &CStr,
    ) -> crate::Result<Interface<'_>> {
        let mut raw: *mut sys::UsbDsInterface = core::ptr::null_mut();
        let res =
            unsafe { sys::usbDsGetDsInterface(&mut raw, descriptor, interface_name.as_ptr()) };
        crate::result::check(res)?;
        // SAFETY: libnx sets `raw` to an allocated interface on success.
        Ok(Interface {
            raw,
            ctrl_in: Transfer::new(),
            ctrl_out: Transfer::new(),
            _guard: PhantomData,
        })
    }

    /// Sets the vendor id, product id, and device version.
    pub fn set_vid_pid_bcd(&self, deviceinfo: &sys::UsbDsDeviceInfo) -> crate::Result<()> {
        let res = unsafe { sys::usbDsSetVidPidBcd(deviceinfo) };
        crate::result::check(res)
    }

    /// Registers a device interface.
    pub fn register_interface(&self) -> crate::Result<Interface<'_>> {
        let mut raw: *mut sys::UsbDsInterface = core::ptr::null_mut();
        let res = unsafe { sys::usbDsRegisterInterface(&mut raw) };
        crate::result::check(res)?;
        // SAFETY: libnx sets `raw` to an allocated interface on success.
        Ok(Interface {
            raw,
            ctrl_in: Transfer::new(),
            ctrl_out: Transfer::new(),
            _guard: PhantomData,
        })
    }

    /// Registers a device interface with interface number `intf_num`.
    pub fn register_interface_ex(&self, intf_num: u8) -> crate::Result<Interface<'_>> {
        let mut raw: *mut sys::UsbDsInterface = core::ptr::null_mut();
        let res = unsafe { sys::usbDsRegisterInterfaceEx(&mut raw, intf_num) };
        crate::result::check(res)?;
        // SAFETY: libnx sets `raw` to an allocated interface on success.
        Ok(Interface {
            raw,
            ctrl_in: Transfer::new(),
            ctrl_out: Transfer::new(),
            _guard: PhantomData,
        })
    }

    /// Clears the USB device data.
    pub fn clear_device_data(&self) -> crate::Result<()> {
        let res = unsafe { sys::usbDsClearDeviceData() };
        crate::result::check(res)
    }

    /// Adds a USB string descriptor and returns its index.
    pub fn add_usb_string_descriptor(&self, string: &CStr) -> crate::Result<u8> {
        let mut index: u8 = 0;
        let res = unsafe { sys::usbDsAddUsbStringDescriptor(&mut index, string.as_ptr()) };
        crate::result::check(res)?;
        Ok(index)
    }

    /// Adds a USB language string descriptor and returns its index.
    pub fn add_usb_language_string_descriptor(&self, lang_ids: &[u16]) -> crate::Result<u8> {
        let mut index: u8 = 0;
        let count = lang_ids.len().min(u16::MAX as usize) as u16;
        let res = unsafe {
            sys::usbDsAddUsbLanguageStringDescriptor(&mut index, lang_ids.as_ptr(), count)
        };
        crate::result::check(res)?;
        Ok(index)
    }

    /// Deletes the USB string descriptor with `index`.
    pub fn delete_usb_string_descriptor(&self, index: u8) -> crate::Result<()> {
        let res = unsafe { sys::usbDsDeleteUsbStringDescriptor(index) };
        crate::result::check(res)
    }

    /// Sets the USB device descriptor for `speed`.
    pub fn set_usb_device_descriptor(
        &self,
        speed: sys::UsbDeviceSpeed,
        descriptor: &mut sys::usb_device_descriptor,
    ) -> crate::Result<()> {
        let res = unsafe { sys::usbDsSetUsbDeviceDescriptor(speed, descriptor) };
        crate::result::check(res)
    }

    /// Sets the binary object store data.
    pub fn set_binary_object_store(&self, bos: &[u8]) -> crate::Result<()> {
        let res = unsafe { sys::usbDsSetBinaryObjectStore(bos.as_ptr().cast(), bos.len()) };
        crate::result::check(res)
    }

    /// Enables the USB device.
    pub fn enable(&self) -> crate::Result<()> {
        let res = unsafe { sys::usbDsEnable() };
        crate::result::check(res)
    }

    /// Disables the USB device.
    pub fn disable(&self) -> crate::Result<()> {
        let res = unsafe { sys::usbDsDisable() };
        crate::result::check(res)
    }

    /// Gets the USB device speed.
    pub fn get_speed(&self) -> crate::Result<sys::UsbDeviceSpeed> {
        let mut out: sys::UsbDeviceSpeed = unsafe { mem::zeroed() };
        let res = unsafe { sys::usbDsGetSpeed(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }
}

impl Drop for UsbDs {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `usb:ds` service.
        unsafe {
            sys::usbDsExit();
        }
        OPEN.release();
    }
}

/// A `'static` buffer that the USB controller may still be using.
struct Transfer(Cell<Option<(u32, &'static mut [u8])>>);

impl Transfer {
    const fn new() -> Self {
        Self(Cell::new(None))
    }

    /// Runs `post` with the buffer and keeps the buffer until it is reported.
    fn start(
        &self,
        buffer: &'static mut [u8],
        post: impl FnOnce(*mut core::ffi::c_void, usize, &mut u32) -> u32,
    ) -> crate::Result<u32> {
        let old = self.0.take();
        let busy = old.is_some();
        self.0.set(old);
        assert!(!busy, "a transfer is already in flight");
        assert!(
            buffer.as_ptr() as usize % crate::pages::PAGE_SIZE == 0,
            "the buffer must be page-aligned; see nxrs::pages"
        );
        let mut id = 0;
        crate::result::check(post(buffer.as_mut_ptr().cast(), buffer.len(), &mut id))?;
        self.0.set(Some((id, buffer)));
        Ok(id)
    }

    /// Returns the buffer if `report` says that its transfer is over.
    fn finish(&self, report: &sys::UsbDsReportData) -> Option<FinishedTransfer> {
        /// Status 3 is finished, 4 is cancelled and 5 is failed. Lower values
        /// mean the controller may still use the buffer.
        const FIRST_FINAL_STATUS: u32 = 3;
        let (id, buffer) = self.0.take()?;
        let count = (report.report_count as usize).min(report.report.len());
        let entry = report.report[..count]
            .iter()
            .find(|entry| entry.id == id && entry.urb_status >= FIRST_FINAL_STATUS);
        match entry {
            Some(entry) => Some(FinishedTransfer {
                urb_id: id,
                transferred: entry.transferredSize as usize,
                completed: entry.urb_status == FIRST_FINAL_STATUS,
                buffer,
            }),
            None => {
                self.0.set(Some((id, buffer)));
                None
            }
        }
    }
}

/// The result of an asynchronous transfer, with its buffer.
pub struct FinishedTransfer {
    /// The id that the post call returned.
    pub urb_id: u32,
    /// How many bytes were transferred.
    pub transferred: usize,
    /// `false` when the transfer failed or was cancelled.
    pub completed: bool,
    /// The buffer that was posted.
    pub buffer: &'static mut [u8],
}

/// A USB device interface child session.
pub struct Interface<'a> {
    raw: *mut sys::UsbDsInterface,
    ctrl_in: Transfer,
    ctrl_out: Transfer,
    _guard: PhantomData<&'a UsbDs>,
}

impl Interface<'_> {
    /// Returns a wait token that fires when a setup packet arrives.
    pub fn setup_wait_token(&self) -> WaitToken<'_> {
        // SAFETY: the interface and its events stay open while borrowed.
        WaitToken::from_waitable(unsafe {
            sys::nxrs_inline_waiterForEvent(&raw mut (*self.raw).SetupEvent)
        })
    }

    /// Reads the setup packet into `buffer`.
    pub fn get_setup_packet(&self, buffer: &mut [u8]) -> crate::Result<()> {
        let res = unsafe {
            sys::usbDsInterface_GetSetupPacket(self.raw, buffer.as_mut_ptr().cast(), buffer.len())
        };
        crate::result::check(res)
    }

    /// Enables the interface.
    pub fn enable_interface(&self) -> crate::Result<()> {
        let res = unsafe { sys::usbDsInterface_EnableInterface(self.raw) };
        crate::result::check(res)
    }

    /// Disables the interface.
    pub fn disable_interface(&self) -> crate::Result<()> {
        let res = unsafe { sys::usbDsInterface_DisableInterface(self.raw) };
        crate::result::check(res)
    }

    /// Posts a page-aligned control IN buffer and returns its transfer id.
    ///
    /// The interface keeps the buffer until
    /// [`finish_ctrl_in`](Self::finish_ctrl_in) returns it.
    ///
    /// # Panics
    ///
    /// Panics if `buffer` is not page-aligned or a control IN transfer is
    /// already in flight.
    pub fn post_ctrl_in(&self, buffer: &'static mut [u8]) -> crate::Result<u32> {
        self.ctrl_in.start(buffer, |ptr, len, id| {
            // SAFETY: the interface is open and `Transfer` keeps the
            // `'static` buffer until the transfer is over.
            unsafe { sys::usbDsInterface_CtrlInPostBufferAsync(self.raw, ptr, len, id) }
        })
    }

    /// Returns the control IN transfer if it is over, or `None` while it runs.
    ///
    /// Wait on [`ctrl_in_wait_token`](Self::ctrl_in_wait_token) first.
    pub fn finish_ctrl_in(&self) -> crate::Result<Option<FinishedTransfer>> {
        Ok(self.ctrl_in.finish(&self.get_ctrl_in_report_data()?))
    }

    /// Returns a wait token that fires when a control IN transfer is over.
    pub fn ctrl_in_wait_token(&self) -> WaitToken<'_> {
        // SAFETY: the interface and its events stay open while borrowed.
        WaitToken::from_waitable(unsafe {
            sys::nxrs_inline_waiterForEvent(&raw mut (*self.raw).CtrlInCompletionEvent)
        })
    }

    /// Gets the control IN report data.
    pub fn get_ctrl_in_report_data(&self) -> crate::Result<sys::UsbDsReportData> {
        let mut out: sys::UsbDsReportData = unsafe { mem::zeroed() };
        let res = unsafe { sys::usbDsInterface_GetCtrlInReportData(self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Posts a page-aligned control OUT buffer and returns its transfer id.
    ///
    /// The interface keeps the buffer until
    /// [`finish_ctrl_out`](Self::finish_ctrl_out) returns it.
    ///
    /// # Panics
    ///
    /// Panics if `buffer` is not page-aligned or a control OUT transfer is
    /// already in flight.
    pub fn post_ctrl_out(&self, buffer: &'static mut [u8]) -> crate::Result<u32> {
        self.ctrl_out.start(buffer, |ptr, len, id| {
            // SAFETY: the interface is open and `Transfer` keeps the
            // `'static` buffer until the transfer is over.
            unsafe { sys::usbDsInterface_CtrlOutPostBufferAsync(self.raw, ptr, len, id) }
        })
    }

    /// Returns the control OUT transfer if it is over, or `None` while it runs.
    ///
    /// Wait on [`ctrl_out_wait_token`](Self::ctrl_out_wait_token) first.
    pub fn finish_ctrl_out(&self) -> crate::Result<Option<FinishedTransfer>> {
        Ok(self.ctrl_out.finish(&self.get_ctrl_out_report_data()?))
    }

    /// Returns a wait token that fires when a control OUT transfer is over.
    pub fn ctrl_out_wait_token(&self) -> WaitToken<'_> {
        // SAFETY: the interface and its events stay open while borrowed.
        WaitToken::from_waitable(unsafe {
            sys::nxrs_inline_waiterForEvent(&raw mut (*self.raw).CtrlOutCompletionEvent)
        })
    }

    /// Gets the control OUT report data.
    pub fn get_ctrl_out_report_data(&self) -> crate::Result<sys::UsbDsReportData> {
        let mut out: sys::UsbDsReportData = unsafe { mem::zeroed() };
        let res = unsafe { sys::usbDsInterface_GetCtrlOutReportData(self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Stalls the control endpoint.
    pub fn stall_ctrl(&self) -> crate::Result<()> {
        let res = unsafe { sys::usbDsInterface_StallCtrl(self.raw) };
        crate::result::check(res)
    }

    /// Gets an endpoint session on systems before 5.0.0.
    pub fn get_ds_endpoint(
        &self,
        descriptor: &mut sys::usb_endpoint_descriptor,
    ) -> crate::Result<Endpoint<'_>> {
        let mut raw: *mut sys::UsbDsEndpoint = core::ptr::null_mut();
        let res = unsafe { sys::usbDsInterface_GetDsEndpoint(self.raw, &mut raw, descriptor) };
        crate::result::check(res)?;
        // SAFETY: libnx sets `raw` to an allocated endpoint on success.
        Ok(Endpoint {
            raw,
            transfer: Transfer::new(),
            _interface: PhantomData,
        })
    }

    /// Registers an endpoint session for `endpoint_address`.
    pub fn register_endpoint(&self, endpoint_address: u8) -> crate::Result<Endpoint<'_>> {
        let mut raw: *mut sys::UsbDsEndpoint = core::ptr::null_mut();
        let res =
            unsafe { sys::usbDsInterface_RegisterEndpoint(self.raw, &mut raw, endpoint_address) };
        crate::result::check(res)?;
        // SAFETY: libnx sets `raw` to an allocated endpoint on success.
        Ok(Endpoint {
            raw,
            transfer: Transfer::new(),
            _interface: PhantomData,
        })
    }

    /// Appends configuration data for `speed`.
    pub fn append_configuration_data(
        &self,
        speed: sys::UsbDeviceSpeed,
        buffer: &[u8],
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::usbDsInterface_AppendConfigurationData(
                self.raw,
                speed,
                buffer.as_ptr().cast(),
                buffer.len(),
            )
        };
        crate::result::check(res)
    }
}

impl Drop for Interface<'_> {
    fn drop(&mut self) {
        unsafe {
            sys::usbDsInterface_Close(self.raw);
        }
    }
}

/// A USB device endpoint child session.
///
/// Post a buffer with [`post_buffer_async`](Self::post_buffer_async), wait on
/// [`wait_token`](Self::wait_token), then call
/// [`finish_transfer`](Self::finish_transfer) to get the buffer back. Dropping
/// the endpoint during a transfer gives the buffer up for the rest of the
/// program.
pub struct Endpoint<'a> {
    raw: *mut sys::UsbDsEndpoint,
    transfer: Transfer,
    _interface: PhantomData<&'a Interface<'a>>,
}

impl Endpoint<'_> {
    /// Posts a page-aligned buffer and returns its transfer id.
    ///
    /// # Panics
    ///
    /// Panics if `buffer` is not page-aligned or a transfer is already in
    /// flight on this endpoint.
    pub fn post_buffer_async(&mut self, buffer: &'static mut [u8]) -> crate::Result<u32> {
        self.transfer.start(buffer, |ptr, len, id| {
            // SAFETY: the endpoint is open and `Transfer` keeps the
            // `'static` buffer until the transfer is over.
            unsafe { sys::usbDsEndpoint_PostBufferAsync(self.raw, ptr, len, id) }
        })
    }

    /// Returns the transfer if it is over, or `None` while it is running.
    pub fn finish_transfer(&mut self) -> crate::Result<Option<FinishedTransfer>> {
        let report = self.get_report_data()?;
        Ok(self.transfer.finish(&report))
    }

    /// Returns a wait token that fires when a transfer is over.
    pub fn wait_token(&self) -> WaitToken<'_> {
        // SAFETY: the endpoint and its event stay open while borrowed.
        WaitToken::from_waitable(unsafe {
            sys::nxrs_inline_waiterForEvent(&raw mut (*self.raw).CompletionEvent)
        })
    }

    /// Cancels pending transfers on the endpoint.
    pub fn cancel(&mut self) -> crate::Result<()> {
        // SAFETY: the endpoint is open.
        let res = unsafe { sys::usbDsEndpoint_Cancel(self.raw) };
        crate::result::check(res)
    }

    /// Gets the endpoint report data.
    pub fn get_report_data(&mut self) -> crate::Result<sys::UsbDsReportData> {
        let mut out: sys::UsbDsReportData = unsafe { mem::zeroed() };
        let res = unsafe { sys::usbDsEndpoint_GetReportData(self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Stalls the endpoint.
    pub fn stall(&mut self) -> crate::Result<()> {
        // SAFETY: the endpoint is open.
        let res = unsafe { sys::usbDsEndpoint_Stall(self.raw) };
        crate::result::check(res)
    }

    /// Enables or disables zero length termination.
    pub fn set_zlt(&mut self, zlt: bool) -> crate::Result<()> {
        let res = unsafe { sys::usbDsEndpoint_SetZlt(self.raw, zlt) };
        crate::result::check(res)
    }
}

impl Drop for Endpoint<'_> {
    fn drop(&mut self) {
        unsafe {
            sys::usbDsEndpoint_Close(self.raw);
        }
    }
}

/// Gets the Service object for the actual usb:ds service session.
///
/// Calls `usbDsGetServiceSession`.
pub fn usb_ds_get_service_session() -> *mut sys::Service {
    unsafe { sys::usbDsGetServiceSession() }
}

/// @name IDsService @{.
///
/// Calls `usbDsGetStateChangeEvent`.
pub fn usb_ds_get_state_change_event() -> *mut sys::Event {
    unsafe { sys::usbDsGetStateChangeEvent() }
}
