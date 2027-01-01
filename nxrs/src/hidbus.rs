//! HID bus helpers from `switch/services/hidbus.h`.
//!
//! The module exposes the HID bus service setup as free functions. Call
//! `initialize` with a bus handle before bus transfers and `finalize` when
//! done.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::hidbus::{get_bus_handle, initialize};
//!
//! let (handle, flag) = get_bus_handle(
//!     nxrs_sys::HidNpadIdType_HidNpadIdType_No1,
//!     nxrs_sys::HidbusBusType_HidbusBusType_LeftJoyRail,
//! )?;
//! if flag {
//!     initialize(handle)?;
//! }
//! # Ok::<(), nxrs::Error>(())
//! ```

use core::mem;
use nxrs_sys as sys;

/// Gets a bus handle for an Npad id and bus type.
///
/// Returns the bus handle and the output flag.
pub fn get_bus_handle(
    id: sys::HidNpadIdType,
    bus_type: sys::HidbusBusType,
) -> crate::Result<(sys::HidbusBusHandle, bool)> {
    let mut handle: sys::HidbusBusHandle = unsafe { mem::zeroed() };
    let mut flag = false;
    let res = unsafe { sys::hidbusGetBusHandle(&mut handle, &mut flag, id, bus_type) };
    crate::result::check(res)?;
    Ok((handle, flag))
}

/// Initializes a bus handle.
pub fn initialize(handle: sys::HidbusBusHandle) -> crate::Result<()> {
    let res = unsafe { sys::hidbusInitialize(handle) };
    crate::result::check(res)
}

/// Finalizes a bus handle.
pub fn finalize(handle: sys::HidbusBusHandle) -> crate::Result<()> {
    let res = unsafe { sys::hidbusFinalize(handle) };
    crate::result::check(res)
}

/// Enables or disables an external device.
pub fn enable_external_device(
    handle: sys::HidbusBusHandle,
    flag: bool,
    device_id: u32,
) -> crate::Result<()> {
    let res = unsafe { sys::hidbusEnableExternalDevice(handle, flag, device_id) };
    crate::result::check(res)
}

/// Sends data and receives the reply into `outbuf`.
///
/// Returns the output size.
pub fn send_and_receive(
    handle: sys::HidbusBusHandle,
    inbuf: &[u8],
    outbuf: &mut [u8],
) -> crate::Result<u64> {
    let mut out_size: u64 = 0;
    let res = unsafe {
        sys::hidbusSendAndReceive(
            handle,
            inbuf.as_ptr().cast(),
            inbuf.len(),
            outbuf.as_mut_ptr().cast(),
            outbuf.len(),
            &mut out_size,
        )
    };
    crate::result::check(res)?;
    Ok(out_size)
}

/// Enables joy polling receive mode.
///
/// The work buffer must stay valid until the mode is disabled.
pub fn enable_joy_polling_receive_mode(
    handle: sys::HidbusBusHandle,
    inbuf: &[u8],
    workbuf: &mut [u8],
    polling_mode: sys::HidbusJoyPollingMode,
) -> crate::Result<()> {
    let res = unsafe {
        sys::hidbusEnableJoyPollingReceiveMode(
            handle,
            inbuf.as_ptr().cast(),
            inbuf.len(),
            workbuf.as_mut_ptr().cast(),
            workbuf.len(),
            polling_mode,
        )
    };
    crate::result::check(res)
}

/// Disables joy polling receive mode.
pub fn disable_joy_polling_receive_mode(handle: sys::HidbusBusHandle) -> crate::Result<()> {
    let res = unsafe { sys::hidbusDisableJoyPollingReceiveMode(handle) };
    crate::result::check(res)
}

/// Gets joy polling received data into `data`.
pub fn get_joy_polling_received_data(
    handle: sys::HidbusBusHandle,
    data: &mut [sys::HidbusJoyPollingReceivedData],
) -> crate::Result<()> {
    let count = data.len().min(i32::MAX as usize) as i32;
    let res = unsafe { sys::hidbusGetJoyPollingReceivedData(handle, data.as_mut_ptr(), count) };
    crate::result::check(res)
}

/// Gets the Service object for the actual hidbus service session. This object must be closed
/// by the user once finished using cmds with this.
///
/// Calls `hidbusGetServiceSession`.
pub fn open_service_session() -> crate::Result<sys::Service> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut raw: sys::Service = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::hidbusGetServiceSession(&mut raw) };
    crate::result::check(res)?;
    Ok(raw)
}

/// Gets the SharedMemory addr (`HidbusStatusManagerV5` on 5.x, otherwise
/// `HidbusStatusManager`). Only valid when at least one BusHandle is currently initialized
/// (`hidbusInitialize`).
///
/// Calls `hidbusGetSharedmemAddr`.
pub fn sharedmem_addr() -> *mut core::ffi::c_void {
    unsafe { sys::hidbusGetSharedmemAddr() }
}
