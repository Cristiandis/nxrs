//! NFC tag and amiibo wrappers from `switch/services/nfp.h`.
//!
//! [`Nfp`] is an exclusive guard for the `nfp` service. It initializes the
//! service on creation and exits it in `Drop`. Device handles come from
//! [`Nfp::list_devices`] or [`crate::nfc::Nfc::list_devices`].
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::nfp::{Nfp, ServiceType};
//!
//! if let Some(nfp) = Nfp::open(ServiceType::User)? {
//!     let state = nfp.device_state(&handle)?;
//! #   let _ = state;
//! }
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use core::mem;
use nxrs_sys as sys;

use crate::nfc::DeviceHandle;

unsafe extern "C" {
    fn nfcFormat(handle: *const sys::NfcDeviceHandle) -> sys::Result;
}

static OPEN: Guard = Guard::new();

/// The NFP service type.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ServiceType {
    /// Initializes `nfp:user`.
    User,
    /// Initializes `nfp:debug`.
    Debug,
    /// Initializes `nfp:sys`.
    System,
}

/// The NFP device type.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum DeviceType {
    /// Amiibo.
    Amiibo,
}

impl DeviceType {
    fn raw(self) -> sys::NfpDeviceType {
        match self {
            DeviceType::Amiibo => sys::NfpDeviceType_NfpDeviceType_Amiibo,
        }
    }
}

fn get_struct<T: Copy>(
    f: unsafe extern "C" fn(*const sys::NfcDeviceHandle, *mut T) -> sys::Result,
    handle: &DeviceHandle,
) -> crate::Result<T> {
    // SAFETY: zero bytes form the initial value of the libnx plain C struct.
    let mut out: T = unsafe { mem::zeroed() };
    let res = unsafe { f(handle.raw_handle(), &mut out) };
    crate::result::check(res)?;
    Ok(out)
}

fn get_bool(
    f: unsafe extern "C" fn(*const sys::NfcDeviceHandle, *mut bool) -> sys::Result,
    handle: &DeviceHandle,
) -> crate::Result<bool> {
    let mut out = false;
    let res = unsafe { f(handle.raw_handle(), &mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// An exclusive guard for the global NFP service.
pub struct Nfp {
    _private: (),
}

impl Nfp {
    /// Initializes the NFP service with `service_type`.
    ///
    /// Returns `None` when another [`Nfp`] guard is already alive.
    pub fn open(service_type: ServiceType) -> crate::Result<Option<Self>> {
        if !OPEN.acquire() {
            return Ok(None);
        }
        let raw_type = match service_type {
            ServiceType::User => sys::NfpServiceType_NfpServiceType_User,
            ServiceType::Debug => sys::NfpServiceType_NfpServiceType_Debug,
            ServiceType::System => sys::NfpServiceType_NfpServiceType_System,
        };
        // SAFETY: this process holds the only NFP guard.
        let res = unsafe { sys::nfpInitialize(raw_type) };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Lists NFP devices into `out` and returns the number written.
    pub fn list_devices(&self, out: &mut [DeviceHandle]) -> crate::Result<usize> {
        let count = out.len().min(i32::MAX as usize) as sys::s32;
        let mut total: sys::s32 = 0;
        let res = unsafe { sys::nfpListDevices(&mut total, out.as_mut_ptr().cast(), count) };
        crate::result::check(res)?;
        Ok(total.max(0) as usize)
    }

    /// Starts detection on `handle`.
    pub fn start_detection(&self, handle: &DeviceHandle) -> crate::Result<()> {
        let res = unsafe { sys::nfpStartDetection(handle.raw_handle()) };
        crate::result::check(res)
    }

    /// Stops detection on `handle`.
    pub fn stop_detection(&self, handle: &DeviceHandle) -> crate::Result<()> {
        let res = unsafe { sys::nfpStopDetection(handle.raw_handle()) };
        crate::result::check(res)
    }

    /// Mounts the device with `device_type` and `mount_target` bits.
    pub fn mount(
        &self,
        handle: &DeviceHandle,
        device_type: DeviceType,
        mount_target: sys::NfpMountTarget,
    ) -> crate::Result<()> {
        // SAFETY: `handle` is valid and both type values are plain integers.
        let res = unsafe { sys::nfpMount(handle.raw_handle(), device_type.raw(), mount_target) };
        crate::result::check(res)
    }

    /// Unmounts the device.
    pub fn unmount(&self, handle: &DeviceHandle) -> crate::Result<()> {
        let res = unsafe { sys::nfpUnmount(handle.raw_handle()) };
        crate::result::check(res)
    }

    /// Opens the application area for `app_id`.
    pub fn open_application_area(&self, handle: &DeviceHandle, app_id: u32) -> crate::Result<()> {
        let res = unsafe { sys::nfpOpenApplicationArea(handle.raw_handle(), app_id) };
        crate::result::check(res)
    }

    /// Reads the application area into `buf` and returns the written size.
    pub fn get_application_area(
        &self,
        handle: &DeviceHandle,
        buf: &mut [u8],
    ) -> crate::Result<u32> {
        let mut size = 0u32;
        let res = unsafe {
            sys::nfpGetApplicationArea(
                handle.raw_handle(),
                buf.as_mut_ptr().cast(),
                buf.len(),
                &mut size,
            )
        };
        crate::result::check(res)?;
        Ok(size)
    }

    /// Writes `data` to the application area.
    pub fn set_application_area(&self, handle: &DeviceHandle, data: &[u8]) -> crate::Result<()> {
        let res = unsafe {
            sys::nfpSetApplicationArea(handle.raw_handle(), data.as_ptr().cast(), data.len())
        };
        crate::result::check(res)
    }

    /// Flushes changes to the device.
    pub fn flush(&self, handle: &DeviceHandle) -> crate::Result<()> {
        let res = unsafe { sys::nfpFlush(handle.raw_handle()) };
        crate::result::check(res)
    }

    /// Restores the mounted data.
    pub fn restore(&self, handle: &DeviceHandle) -> crate::Result<()> {
        let res = unsafe { sys::nfpRestore(handle.raw_handle()) };
        crate::result::check(res)
    }

    /// Creates the application area for `app_id` with `data`.
    pub fn create_application_area(
        &self,
        handle: &DeviceHandle,
        app_id: u32,
        data: &[u8],
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::nfpCreateApplicationArea(
                handle.raw_handle(),
                app_id,
                data.as_ptr().cast(),
                data.len(),
            )
        };
        crate::result::check(res)
    }

    /// Recreates the application area for `app_id` with `data`.
    pub fn recreate_application_area(
        &self,
        handle: &DeviceHandle,
        app_id: u32,
        data: &[u8],
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::nfpRecreateApplicationArea(
                handle.raw_handle(),
                app_id,
                data.as_ptr().cast(),
                data.len(),
            )
        };
        crate::result::check(res)
    }

    /// Returns the application area size.
    pub fn application_area_size(&self, handle: &DeviceHandle) -> crate::Result<u32> {
        let mut size = 0u32;
        let res = unsafe { sys::nfpGetApplicationAreaSize(handle.raw_handle(), &mut size) };
        crate::result::check(res)?;
        Ok(size)
    }

    /// Deletes the application area.
    pub fn delete_application_area(&self, handle: &DeviceHandle) -> crate::Result<()> {
        let res = unsafe { sys::nfpDeleteApplicationArea(handle.raw_handle()) };
        crate::result::check(res)
    }

    /// Returns whether the application area exists.
    pub fn exists_application_area(&self, handle: &DeviceHandle) -> crate::Result<bool> {
        get_bool(sys::nfpExistsApplicationArea, handle)
    }

    /// Returns the tag information.
    pub fn tag_info(&self, handle: &DeviceHandle) -> crate::Result<sys::NfpTagInfo> {
        get_struct(sys::nfpGetTagInfo, handle)
    }

    /// Returns the register information.
    pub fn register_info(&self, handle: &DeviceHandle) -> crate::Result<sys::NfpRegisterInfo> {
        get_struct(sys::nfpGetRegisterInfo, handle)
    }

    /// Returns the common information.
    pub fn common_info(&self, handle: &DeviceHandle) -> crate::Result<sys::NfpCommonInfo> {
        get_struct(sys::nfpGetCommonInfo, handle)
    }

    /// Returns the model information.
    pub fn model_info(&self, handle: &DeviceHandle) -> crate::Result<sys::NfpModelInfo> {
        get_struct(sys::nfpGetModelInfo, handle)
    }

    /// Returns the admin information.
    pub fn admin_info(&self, handle: &DeviceHandle) -> crate::Result<sys::NfpAdminInfo> {
        get_struct(sys::nfpGetAdminInfo, handle)
    }

    /// Returns the NFP service state.
    pub fn state(&self) -> crate::Result<sys::NfcState> {
        let mut out: sys::NfcState = 0;
        let res = unsafe { sys::nfpGetState(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns the device state.
    pub fn device_state(&self, handle: &DeviceHandle) -> crate::Result<sys::NfpDeviceState> {
        let mut out: sys::NfpDeviceState = 0;
        let res = unsafe { sys::nfpGetDeviceState(handle.raw_handle(), &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns the Npad id assigned to the device.
    pub fn npad_id(&self, handle: &DeviceHandle) -> crate::Result<u32> {
        let mut out = 0u32;
        let res = unsafe { sys::nfpGetNpadId(handle.raw_handle(), &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Formats the device.
    pub fn format(&self, handle: &DeviceHandle) -> crate::Result<()> {
        let res = unsafe { nfcFormat(handle.raw_handle()) };
        crate::result::check(res)
    }

    /// Returns the private register information.
    pub fn register_info_private(
        &self,
        handle: &DeviceHandle,
    ) -> crate::Result<sys::NfpRegisterInfoPrivate> {
        get_struct(sys::nfpGetRegisterInfoPrivate, handle)
    }

    /// Sets the private register information.
    pub fn set_register_info_private(
        &self,
        handle: &DeviceHandle,
        info: &sys::NfpRegisterInfoPrivate,
    ) -> crate::Result<()> {
        let res = unsafe { sys::nfpSetRegisterInfoPrivate(handle.raw_handle(), info) };
        crate::result::check(res)
    }

    /// Deletes the register information.
    pub fn delete_register_info(&self, handle: &DeviceHandle) -> crate::Result<()> {
        let res = unsafe { sys::nfpDeleteRegisterInfo(handle.raw_handle()) };
        crate::result::check(res)
    }

    /// Returns all NFP data.
    pub fn get_all(&self, handle: &DeviceHandle) -> crate::Result<sys::NfpData> {
        get_struct(sys::nfpGetAll, handle)
    }

    /// Sets all NFP data.
    pub fn set_all(&self, handle: &DeviceHandle, data: &sys::NfpData) -> crate::Result<()> {
        let res = unsafe { sys::nfpSetAll(handle.raw_handle(), data) };
        crate::result::check(res)
    }

    /// Flushes debug changes to the device.
    pub fn flush_debug(&self, handle: &DeviceHandle) -> crate::Result<()> {
        let res = unsafe { sys::nfpFlushDebug(handle.raw_handle()) };
        crate::result::check(res)
    }

    /// Breaks the tag with `break_type`.
    pub fn break_tag(
        &self,
        handle: &DeviceHandle,
        break_type: sys::NfpBreakType,
    ) -> crate::Result<()> {
        let res = unsafe { sys::nfpBreakTag(handle.raw_handle(), break_type) };
        crate::result::check(res)
    }

    /// Reads backup data into `buf` and returns the written size.
    pub fn read_backup_data(&self, handle: &DeviceHandle, buf: &mut [u8]) -> crate::Result<u32> {
        let mut size = 0u32;
        let res = unsafe {
            sys::nfpReadBackupData(
                handle.raw_handle(),
                buf.as_mut_ptr().cast(),
                buf.len(),
                &mut size,
            )
        };
        crate::result::check(res)?;
        Ok(size)
    }

    /// Writes backup data from `data`.
    pub fn write_backup_data(&self, handle: &DeviceHandle, data: &[u8]) -> crate::Result<()> {
        let res = unsafe {
            sys::nfpWriteBackupData(handle.raw_handle(), data.as_ptr().cast(), data.len())
        };
        crate::result::check(res)
    }

    /// Writes an NTF buffer with `write_type`.
    pub fn write_ntf(
        &self,
        handle: &DeviceHandle,
        write_type: u32,
        data: &[u8],
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::nfpWriteNtf(
                handle.raw_handle(),
                write_type,
                data.as_ptr().cast(),
                data.len(),
            )
        };
        crate::result::check(res)
    }
}

impl Drop for Nfp {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open NFP service.
        unsafe {
            sys::nfpExit();
        }
        OPEN.release();
    }
}
