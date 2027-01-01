//! NFC and amiibo wrapper from `switch/services/nfc.h`.
//!
//! [`Nfc`] is an exclusive guard for the global `nfc` service. It initializes
//! the service on creation and exits it in `Drop`.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::nfc::{Nfc, ServiceType};
//!
//! if let Some(nfc) = Nfc::open(ServiceType::User)? {
//!     let state = nfc.state()?;
//! #   let _ = state;
//! }
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use core::mem;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

/// The NFC service type.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ServiceType {
    /// Initializes `nfc:user`.
    User,
    /// Initializes `nfc:sys`.
    System,
}

/// The NFC service state.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum NfcState {
    /// Service is not initialized.
    NonInitialized,
    /// Service is initialized.
    Initialized,
    /// A value not known to this wrapper.
    Other(u32),
}

/// An NFC device handle.
///
/// Create one with [`DeviceHandle::default`] and fill it with
/// [`Nfc::list_devices`]. The raw handle is owned by the service, not by this
/// value.
#[repr(transparent)]
#[derive(Copy, Clone)]
pub struct DeviceHandle {
    raw: sys::NfcDeviceHandle,
}

impl DeviceHandle {
    pub(crate) fn raw_handle(&self) -> &sys::NfcDeviceHandle {
        &self.raw
    }
}

impl Default for DeviceHandle {
    fn default() -> Self {
        Self {
            raw: unsafe { mem::zeroed() },
        }
    }
}

/// Information about an NFC tag read from a device.
#[derive(Copy, Clone, Debug)]
pub struct TagInfo {
    /// Tag UID bytes, valid up to [`TagInfo::uid_length`] bytes.
    pub uid: [u8; 10],
    /// Number of valid UID bytes, at most 10.
    pub uid_length: u8,
    /// Raw `NfcProtocol` value.
    pub protocol: u32,
    /// Raw `NfcTagType` value.
    pub tag_type: u32,
}

/// An exclusive guard for the global NFC service.
pub struct Nfc {
    _private: (),
}

impl Nfc {
    /// Initializes NFC and returns a guard.
    ///
    /// Returns `None` when another [`Nfc`] guard is already alive.
    pub fn open(service_type: ServiceType) -> crate::Result<Option<Self>> {
        if !OPEN.acquire() {
            return Ok(None);
        }
        let raw_type = match service_type {
            ServiceType::User => sys::NfcServiceType_NfcServiceType_User,
            ServiceType::System => sys::NfcServiceType_NfcServiceType_System,
        };
        // SAFETY: this process holds the only NFC guard.
        let res = unsafe { sys::nfcInitialize(raw_type) };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Returns the NFC service state.
    pub fn state(&self) -> crate::Result<NfcState> {
        let mut raw: sys::NfcState = 0;
        let res = unsafe { sys::nfcGetState(&mut raw) };
        crate::result::check(res)?;
        Ok(match raw {
            sys::NfcState_NfcState_NonInitialized => NfcState::NonInitialized,
            sys::NfcState_NfcState_Initialized => NfcState::Initialized,
            other => NfcState::Other(other),
        })
    }

    /// Lists NFC devices into `out` and returns the number written.
    pub fn list_devices(&self, out: &mut [DeviceHandle]) -> crate::Result<usize> {
        let count = out.len().min(i32::MAX as usize) as i32;
        let mut total: sys::s32 = 0;
        let res =
            unsafe { sys::nfcListDevices(&mut total, out.as_mut_ptr().cast(), count as sys::s32) };
        crate::result::check(res)?;
        Ok(total.max(0) as usize)
    }

    /// Returns information about the tag on `handle`.
    pub fn tag_info(&self, handle: &DeviceHandle) -> crate::Result<TagInfo> {
        let mut raw: sys::NfcTagInfo = unsafe { mem::zeroed() };
        let res = unsafe { sys::nfcGetTagInfo(&handle.raw, &mut raw) };
        crate::result::check(res)?;
        Ok(TagInfo {
            uid: raw.uid.uid,
            uid_length: raw.uid.uid_length.min(10),
            protocol: raw.protocol,
            tag_type: raw.tag_type,
        })
    }

    /// Starts NFC tag detection on `handle` with `protocol` bits.
    pub fn start_detection(&self, handle: &DeviceHandle, protocol: u32) -> crate::Result<()> {
        let res = unsafe { sys::nfcStartDetection(&handle.raw, protocol) };
        crate::result::check(res)
    }

    /// Stops NFC tag detection on `handle`.
    pub fn stop_detection(&self, handle: &DeviceHandle) -> crate::Result<()> {
        let res = unsafe { sys::nfcStopDetection(&handle.raw) };
        crate::result::check(res)
    }
}

impl Drop for Nfc {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open NFC service.
        unsafe {
            sys::nfcExit();
        }
        OPEN.release();
    }
}

impl Nfc {
    /// Returns `true` when NFC is enabled.
    pub fn is_enabled(&self) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::nfcIsNfcEnabled(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns the device state for `handle`.
    pub fn device_state(&self, handle: &DeviceHandle) -> crate::Result<sys::NfcDeviceState> {
        let mut out: sys::NfcDeviceState = 0;
        let res = unsafe { sys::nfcGetDeviceState(&handle.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns the Npad id associated with `handle`.
    pub fn npad_id(&self, handle: &DeviceHandle) -> crate::Result<u32> {
        let mut out: u32 = 0;
        let res = unsafe { sys::nfcGetNpadId(&handle.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Reads Mifare blocks from `handle`.
    ///
    /// Calls `nfcReadMifare`. `out` must have at least as many entries as
    /// `params`.
    ///
    /// # Panics
    ///
    /// Panics if `out` is shorter than `params`.
    pub fn read_mifare(
        &self,
        handle: &DeviceHandle,
        params: &[sys::NfcMifareReadBlockParameter],
        out: &mut [sys::NfcMifareReadBlockData],
    ) -> crate::Result<()> {
        assert!(out.len() >= params.len(), "output slice is too small");
        assert!(
            params.len() <= i32::MAX as usize,
            "parameter count is too large"
        );
        let res = unsafe {
            sys::nfcReadMifare(
                &handle.raw,
                out.as_mut_ptr(),
                params.as_ptr(),
                params.len() as sys::s32,
            )
        };
        crate::result::check(res)
    }

    /// Writes Mifare blocks to `handle`.
    ///
    /// # Panics
    ///
    /// Panics if `params` has more than `i32::MAX` entries.
    pub fn write_mifare(
        &self,
        handle: &DeviceHandle,
        params: &[sys::NfcMifareWriteBlockParameter],
    ) -> crate::Result<()> {
        assert!(
            params.len() <= i32::MAX as usize,
            "parameter count is too large"
        );
        let res =
            unsafe { sys::nfcWriteMifare(&handle.raw, params.as_ptr(), params.len() as sys::s32) };
        crate::result::check(res)
    }

    /// Sends a pass-through command and returns the reply length.
    ///
    /// Calls `nfcSendCommandByPassThrough`. The reply is written into
    /// `reply` and the returned length is at most `reply.len()`.
    pub fn send_command_by_pass_through(
        &self,
        handle: &DeviceHandle,
        timeout: u64,
        cmd: &[u8],
        reply: &mut [u8],
    ) -> crate::Result<usize> {
        let mut out_size: u64 = 0;
        let res = unsafe {
            sys::nfcSendCommandByPassThrough(
                &handle.raw,
                timeout,
                cmd.as_ptr().cast(),
                cmd.len(),
                reply.as_mut_ptr().cast(),
                reply.len(),
                &mut out_size,
            )
        };
        crate::result::check(res)?;
        Ok(out_size.min(reply.len() as u64) as usize)
    }

    /// Keeps the pass-through session open for `handle`.
    pub fn keep_pass_through_session(&self, handle: &DeviceHandle) -> crate::Result<()> {
        let res = unsafe { sys::nfcKeepPassThroughSession(&handle.raw) };
        crate::result::check(res)
    }

    /// Releases the pass-through session for `handle`.
    pub fn release_pass_through_session(&self, handle: &DeviceHandle) -> crate::Result<()> {
        let res = unsafe { sys::nfcReleasePassThroughSession(&handle.raw) };
        crate::result::check(res)
    }
}

impl Nfc {
    /// Returns the raw `nfc` service session.
    pub fn service_session() -> *mut sys::Service {
        unsafe { sys::nfcGetServiceSession() }
    }

    /// Returns the raw `nfc` interface service session.
    pub fn interface_service_session() -> *mut sys::Service {
        unsafe { sys::nfcGetServiceSession_Interface() }
    }
}

static NFC_MF_OPEN: Guard = Guard::new();

/// An exclusive guard for the Mifare NFC service.
pub struct NfcMf {
    _private: (),
}

impl NfcMf {
    /// Initializes the Mifare NFC service and returns a guard.
    pub fn open() -> crate::Result<Option<Self>> {
        if !NFC_MF_OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only Mifare NFC guard.
        let res = unsafe { sys::nfcMfInitialize() };
        if let Err(err) = crate::result::check(res) {
            NFC_MF_OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Returns the Mifare NFC service state.
    pub fn state(&self) -> crate::Result<sys::NfcState> {
        let mut out: sys::NfcState = 0;
        let res = unsafe { sys::nfcMfGetState(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns the raw Mifare NFC service session.
    pub fn service_session() -> *mut sys::Service {
        unsafe { sys::nfcMfGetServiceSession() }
    }

    /// Returns the raw Mifare NFC interface service session.
    pub fn interface_service_session() -> *mut sys::Service {
        unsafe { sys::nfcMfGetServiceSession_Interface() }
    }

    /// Returns the device state for `handle`.
    pub fn device_state(&self, handle: &DeviceHandle) -> crate::Result<sys::NfcMifareDeviceState> {
        let mut out: sys::NfcMifareDeviceState = 0;
        let res = unsafe { sys::nfcMfGetDeviceState(&handle.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns the Npad id for `handle`.
    pub fn npad_id(&self, handle: &DeviceHandle) -> crate::Result<u32> {
        let mut out: u32 = 0;
        let res = unsafe { sys::nfcMfGetNpadId(&handle.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns tag info for `handle`.
    pub fn tag_info(&self, handle: &DeviceHandle) -> crate::Result<sys::NfcTagInfo> {
        let mut out: sys::NfcTagInfo = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::nfcMfGetTagInfo(&handle.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Lists Mifare devices into `out`.
    pub fn list_devices(&self, out: &mut [DeviceHandle]) -> crate::Result<usize> {
        let count = out.len().min(i32::MAX as usize) as sys::s32;
        let mut total: sys::s32 = 0;
        let res = unsafe { sys::nfcMfListDevices(&mut total, out.as_mut_ptr().cast(), count) };
        crate::result::check(res)?;
        Ok(total.max(0) as usize)
    }

    /// Reads Mifare blocks.
    pub fn read_mifare(
        &self,
        handle: &DeviceHandle,
        params: &[sys::NfcMifareReadBlockParameter],
        out: &mut [sys::NfcMifareReadBlockData],
    ) -> crate::Result<()> {
        assert!(out.len() >= params.len(), "output slice is too small");
        assert!(
            params.len() <= i32::MAX as usize,
            "parameter count is too large"
        );
        // SAFETY: both slices are valid for their lengths.
        let res = unsafe {
            sys::nfcMfReadMifare(
                &handle.raw,
                out.as_mut_ptr(),
                params.as_ptr(),
                params.len() as sys::s32,
            )
        };
        crate::result::check(res)
    }

    /// Writes Mifare blocks.
    pub fn write_mifare(
        &self,
        handle: &DeviceHandle,
        params: &[sys::NfcMifareWriteBlockParameter],
    ) -> crate::Result<()> {
        assert!(
            params.len() <= i32::MAX as usize,
            "parameter count is too large"
        );
        // SAFETY: `params` is valid for its length.
        let res = unsafe {
            sys::nfcMfWriteMifare(&handle.raw, params.as_ptr(), params.len() as sys::s32)
        };
        crate::result::check(res)
    }

    /// Starts detection on `handle`.
    pub fn start_detection(&self, handle: &DeviceHandle) -> crate::Result<()> {
        let res = unsafe { sys::nfcMfStartDetection(&handle.raw) };
        crate::result::check(res)
    }

    /// Stops detection on `handle`.
    pub fn stop_detection(&self, handle: &DeviceHandle) -> crate::Result<()> {
        let res = unsafe { sys::nfcMfStopDetection(&handle.raw) };
        crate::result::check(res)
    }
}

impl Drop for NfcMf {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open Mifare NFC service.
        unsafe {
            sys::nfcMfExit();
        }
        NFC_MF_OPEN.release();
    }
}

/// Returned event will have autoclear off.
///
/// Calls `nfpAttachActivateEvent`.
pub fn nfp_attach_activate_event(
    handle: &sys::NfcDeviceHandle,
) -> crate::Result<crate::sync::Event> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::nfpAttachActivateEvent(handle, &mut out_event) };
    crate::result::check(res)?;
    // SAFETY: libnx filled in the event and this is its only owner.
    Ok(unsafe { crate::sync::Event::from_raw(out_event) })
}

/// Returned event will have autoclear on. Only available with 3.0.0+.
///
/// Calls `nfpAttachAvailabilityChangeEvent`.
pub fn nfp_attach_availability_change_event() -> crate::Result<crate::sync::Event> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::nfpAttachAvailabilityChangeEvent(&mut out_event) };
    crate::result::check(res)?;
    // SAFETY: libnx filled in the event and this is its only owner.
    Ok(unsafe { crate::sync::Event::from_raw(out_event) })
}

/// Returned event will have autoclear off.
///
/// Calls `nfpAttachDeactivateEvent`.
pub fn nfp_attach_deactivate_event(
    handle: &sys::NfcDeviceHandle,
) -> crate::Result<crate::sync::Event> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::nfpAttachDeactivateEvent(handle, &mut out_event) };
    crate::result::check(res)?;
    // SAFETY: libnx filled in the event and this is its only owner.
    Ok(unsafe { crate::sync::Event::from_raw(out_event) })
}

/// Gets the Service object for the actual nfp:* service session.
///
/// Calls `nfpGetServiceSession`.
pub fn nfp_get_service_session() -> *mut sys::Service {
    unsafe { sys::nfpGetServiceSession() }
}

/// Gets the Service object for the interface from nfp:*.
///
/// Calls `nfpGetServiceSession_Interface`.
pub fn nfp_get_service_session_interface() -> *mut sys::Service {
    unsafe { sys::nfpGetServiceSession_Interface() }
}

impl Nfc {
    /// Returned event will have autoclear off. Only available with 4.0.0+.
    ///
    /// Calls `nfcAttachActivateEvent`.
    pub fn attach_activate_event(
        &self,
        handle: &sys::NfcDeviceHandle,
    ) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::nfcAttachActivateEvent(handle, &mut out_event) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out_event) })
    }

    /// Returned event will have autoclear on. Only available with 4.0.0+.
    ///
    /// Calls `nfcAttachAvailabilityChangeEvent`.
    pub fn attach_availability_change_event(&self) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::nfcAttachAvailabilityChangeEvent(&mut out_event) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out_event) })
    }

    /// Returned event will have autoclear off. Only available with 4.0.0+.
    ///
    /// Calls `nfcAttachDeactivateEvent`.
    pub fn attach_deactivate_event(
        &self,
        handle: &sys::NfcDeviceHandle,
    ) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::nfcAttachDeactivateEvent(handle, &mut out_event) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out_event) })
    }

    /// Returned event will have autoclear off.
    ///
    /// Calls `nfcMfAttachActivateEvent`.
    pub fn mf_attach_activate_event(
        &self,
        handle: &sys::NfcDeviceHandle,
    ) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::nfcMfAttachActivateEvent(handle, &mut out_event) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out_event) })
    }

    /// Returned event will have autoclear on.
    ///
    /// Calls `nfcMfAttachAvailabilityChangeEvent`.
    pub fn mf_attach_availability_change_event(&self) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::nfcMfAttachAvailabilityChangeEvent(&mut out_event) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out_event) })
    }

    /// Returned event will have autoclear off.
    ///
    /// Calls `nfcMfAttachDeactivateEvent`.
    pub fn mf_attach_deactivate_event(
        &self,
        handle: &sys::NfcDeviceHandle,
    ) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::nfcMfAttachDeactivateEvent(handle, &mut out_event) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out_event) })
    }
}
