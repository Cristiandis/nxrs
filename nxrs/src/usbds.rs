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

use core::ffi::CStr;
use core::marker::PhantomData;
use core::mem;
use crate::guard::Guard;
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
        if !OPEN.acquire()
        {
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
        // the `usb:ds` guard is open.
        let res = unsafe {
            sys::usbDsParseReportData(
                reportdata,
                urb_id,
                &mut requested,
                &mut transferred,
            )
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
        // is a valid C string, and the `usb:ds` guard is open.
        let res = unsafe {
            sys::usbDsGetDsInterface(&mut raw, descriptor, interface_name.as_ptr())
        };
        crate::result::check(res)?;
        // SAFETY: libnx sets `raw` to an allocated interface on success.
        Ok(Interface {
            raw,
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
        // `usb:ds` guard is open.
        let res = unsafe { sys::usbDsAddUsbStringDescriptor(&mut index, string.as_ptr()) };
        crate::result::check(res)?;
        Ok(index)
    }

    /// Adds a USB language string descriptor and returns its index.
    pub fn add_usb_language_string_descriptor(
        &self,
        lang_ids: &[u16],
    ) -> crate::Result<u8> {
        let mut index: u8 = 0;
        let count = lang_ids.len().min(u16::MAX as usize) as u16;
        // entries, and the `usb:ds` guard is open.
        let res = unsafe {
            sys::usbDsAddUsbLanguageStringDescriptor(
                &mut index,
                lang_ids.as_ptr(),
                count,
            )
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
        // open.
        let res = unsafe {
            sys::usbDsSetBinaryObjectStore(bos.as_ptr().cast(), bos.len())
        };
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

/// A USB device interface child session.
pub struct Interface<'a> {
    raw: *mut sys::UsbDsInterface,
    _guard: PhantomData<&'a UsbDs>,
}

impl Interface<'_> {
    /// Reads the setup packet into `buffer`.
    pub fn get_setup_packet(&mut self, buffer: &mut [u8]) -> crate::Result<()> {
        // open.
        let res = unsafe {
            sys::usbDsInterface_GetSetupPacket(
                self.raw,
                buffer.as_mut_ptr().cast(),
                buffer.len(),
            )
        };
        crate::result::check(res)
    }

    /// Enables the interface.
    pub fn enable_interface(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::usbDsInterface_EnableInterface(self.raw) };
        crate::result::check(res)
    }

    /// Disables the interface.
    pub fn disable_interface(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::usbDsInterface_DisableInterface(self.raw) };
        crate::result::check(res)
    }

    /// Gets the control IN report data.
    pub fn get_ctrl_in_report_data(&mut self) -> crate::Result<sys::UsbDsReportData> {
        let mut out: sys::UsbDsReportData = unsafe { mem::zeroed() };
        let res = unsafe { sys::usbDsInterface_GetCtrlInReportData(self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the control OUT report data.
    pub fn get_ctrl_out_report_data(&mut self) -> crate::Result<sys::UsbDsReportData> {
        let mut out: sys::UsbDsReportData = unsafe { mem::zeroed() };
        let res = unsafe { sys::usbDsInterface_GetCtrlOutReportData(self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Stalls the control endpoint.
    pub fn stall_ctrl(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::usbDsInterface_StallCtrl(self.raw) };
        crate::result::check(res)
    }

    /// Gets an endpoint session on systems before 5.0.0.
    pub fn get_ds_endpoint(
        &mut self,
        descriptor: &mut sys::usb_endpoint_descriptor,
    ) -> crate::Result<Endpoint> {
        let mut raw: *mut sys::UsbDsEndpoint = core::ptr::null_mut();
        // is open.
        let res = unsafe {
            sys::usbDsInterface_GetDsEndpoint(self.raw, &mut raw, descriptor)
        };
        crate::result::check(res)?;
        // SAFETY: libnx sets `raw` to an allocated endpoint on success.
        Ok(Endpoint { raw })
    }

    /// Registers an endpoint session for `endpoint_address`.
    pub fn register_endpoint(&mut self, endpoint_address: u8) -> crate::Result<Endpoint> {
        let mut raw: *mut sys::UsbDsEndpoint = core::ptr::null_mut();
        let res = unsafe {
            sys::usbDsInterface_RegisterEndpoint(self.raw, &mut raw, endpoint_address)
        };
        crate::result::check(res)?;
        // SAFETY: libnx sets `raw` to an allocated endpoint on success.
        Ok(Endpoint { raw })
    }

    /// Appends configuration data for `speed`.
    pub fn append_configuration_data(
        &mut self,
        speed: sys::UsbDeviceSpeed,
        buffer: &[u8],
    ) -> crate::Result<()> {
        // open.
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
pub struct Endpoint {
    raw: *mut sys::UsbDsEndpoint,
}

impl Endpoint {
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

impl Drop for Endpoint {
    fn drop(&mut self) {
        unsafe {
            sys::usbDsEndpoint_Close(self.raw);
        }
    }
}
/// Posts a buffer to an endpoint asynchronously.
///
///
/// # Safety
///
/// `buffer` must be valid for `size` bytes and stay alive until the transfer
/// completes. The buffer must also satisfy the alignment and device-memory
/// requirements of libnx for this endpoint.
pub unsafe fn usb_ds_endpoint_post_buffer_async(
    endpoint: &mut sys::UsbDsEndpoint,
    buffer: *mut core::ffi::c_void,
    size: usize,
    urb_id: &mut sys::u32_,
) -> crate::Result<()> {
    let res = unsafe { sys::usbDsEndpoint_PostBufferAsync(endpoint, buffer, size, urb_id) };
    crate::result::check(res)
}
pub fn usb_ds_get_service_session() -> *mut sys::Service {
    unsafe { sys::usbDsGetServiceSession() }
}
pub fn usb_ds_get_state_change_event() -> *mut sys::Event {
    unsafe { sys::usbDsGetStateChangeEvent() }
}
/// Posts a control IN buffer to an interface asynchronously.
///
///
/// # Safety
///
/// `buffer` must be valid for `size` bytes and stay alive until the transfer
/// completes. The buffer must also satisfy the alignment and device-memory
/// requirements of libnx for this interface.
pub unsafe fn usb_ds_interface_ctrl_in_post_buffer_async(
    interface: &mut sys::UsbDsInterface,
    buffer: *mut core::ffi::c_void,
    size: usize,
    urb_id: &mut sys::u32_,
) -> crate::Result<()> {
    let res = unsafe {
        sys::usbDsInterface_CtrlInPostBufferAsync(interface, buffer, size, urb_id)
    };
    crate::result::check(res)
}
/// Posts a control OUT buffer to an interface asynchronously.
///
///
/// # Safety
///
/// `buffer` must be valid for `size` bytes and stay alive until the transfer
/// completes. The buffer must also satisfy the alignment and device-memory
/// requirements of libnx for this interface.
pub unsafe fn usb_ds_interface_ctrl_out_post_buffer_async(
    interface: &mut sys::UsbDsInterface,
    buffer: *mut core::ffi::c_void,
    size: usize,
    urb_id: &mut sys::u32_,
) -> crate::Result<()> {
    let res = unsafe {
        sys::usbDsInterface_CtrlOutPostBufferAsync(interface, buffer, size, urb_id)
    };
    crate::result::check(res)
}
