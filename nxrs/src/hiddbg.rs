//! Debug HID service wrappers from `switch/services/hiddbg.h`.
//!
//! [`Hiddbg`] is an exclusive guard for the global `hiddbg` service. The
//! HDLS work buffer is borrowed by [`HdlsWorkBuffer`] until it is released or
//! dropped.
//!
//! Events that the service hands out are returned as owned
//! [`Event`](crate::sync::Event) values.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::hiddbg::Hiddbg;
//!
//! let hid = Hiddbg::open()?.expect("hiddbg already open");
//! hid.deactivate_home_button()?;
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use core::marker::PhantomData;
use core::mem;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

/// An exclusive guard for the global `hiddbg` service.
pub struct Hiddbg {
    _private: (),
}

impl Hiddbg {
    /// Initializes the `hiddbg` service.
    ///
    /// Returns `None` when another [`Hiddbg`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only `hiddbg` guard.
        let res = unsafe { sys::hiddbgInitialize() };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Sets the debug pad auto pilot state.
    pub fn set_debug_pad_autopilot(
        &self,
        state: &sys::HiddbgDebugPadAutoPilotState,
    ) -> crate::Result<()> {
        let res = unsafe { sys::hiddbgSetDebugPadAutoPilotState(state) };
        crate::result::check(res)
    }

    /// Unsets the debug pad auto pilot state.
    pub fn unset_debug_pad_autopilot(&self) -> crate::Result<()> {
        let res = unsafe { sys::hiddbgUnsetDebugPadAutoPilotState() };
        crate::result::check(res)
    }

    /// Sets the touch screen auto pilot states.
    pub fn set_touch_screen_autopilot(&self, states: &[sys::HidTouchState]) -> crate::Result<()> {
        let count = states.len().min(i32::MAX as usize) as sys::s32;
        let res = unsafe { sys::hiddbgSetTouchScreenAutoPilotState(states.as_ptr(), count) };
        crate::result::check(res)
    }

    /// Unsets the touch screen auto pilot state.
    pub fn unset_touch_screen_autopilot(&self) -> crate::Result<()> {
        let res = unsafe { sys::hiddbgUnsetTouchScreenAutoPilotState() };
        crate::result::check(res)
    }

    /// Sets the mouse auto pilot state.
    pub fn set_mouse_autopilot(&self, state: &sys::HiddbgMouseAutoPilotState) -> crate::Result<()> {
        let res = unsafe { sys::hiddbgSetMouseAutoPilotState(state) };
        crate::result::check(res)
    }

    /// Unsets the mouse auto pilot state.
    pub fn unset_mouse_autopilot(&self) -> crate::Result<()> {
        let res = unsafe { sys::hiddbgUnsetMouseAutoPilotState() };
        crate::result::check(res)
    }

    /// Sets the keyboard auto pilot state.
    pub fn set_keyboard_autopilot(
        &self,
        state: &sys::HiddbgKeyboardAutoPilotState,
    ) -> crate::Result<()> {
        let res = unsafe { sys::hiddbgSetKeyboardAutoPilotState(state) };
        crate::result::check(res)
    }

    /// Unsets the keyboard auto pilot state.
    pub fn unset_keyboard_autopilot(&self) -> crate::Result<()> {
        let res = unsafe { sys::hiddbgUnsetKeyboardAutoPilotState() };
        crate::result::check(res)
    }

    /// Deactivates the Home button.
    pub fn deactivate_home_button(&self) -> crate::Result<()> {
        let res = unsafe { sys::hiddbgDeactivateHomeButton() };
        crate::result::check(res)
    }

    /// Sets the sleep button auto pilot state.
    pub fn set_sleep_button_autopilot(
        &self,
        state: &sys::HiddbgSleepButtonAutoPilotState,
    ) -> crate::Result<()> {
        let res = unsafe { sys::hiddbgSetSleepButtonAutoPilotState(state) };
        crate::result::check(res)
    }

    /// Unsets the sleep button auto pilot state.
    pub fn unset_sleep_button_autopilot(&self) -> crate::Result<()> {
        let res = unsafe { sys::hiddbgUnsetSleepButtonAutoPilotState() };
        crate::result::check(res)
    }

    /// Updates the controller color.
    pub fn update_controller_color(
        &self,
        color_body: u32,
        color_buttons: u32,
        unique_pad_id: sys::HidsysUniquePadId,
    ) -> crate::Result<()> {
        let res =
            unsafe { sys::hiddbgUpdateControllerColor(color_body, color_buttons, unique_pad_id) };
        crate::result::check(res)
    }

    /// Updates the controller design info.
    #[allow(clippy::too_many_arguments)]
    ///
    /// libnx does not know what `unknown` means.
    pub fn update_design_info(
        &self,
        color_body: u32,
        color_buttons: u32,
        color_left_grip: u32,
        color_right_grip: u32,
        unknown: u8,
        unique_pad_id: sys::HidsysUniquePadId,
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::hiddbgUpdateDesignInfo(
                color_body,
                color_buttons,
                color_left_grip,
                color_right_grip,
                unknown,
                unique_pad_id,
            )
        };
        crate::result::check(res)
    }

    /// Reads the serial flash into `buffer`.
    pub fn read_serial_flash(
        &self,
        offset: u32,
        buffer: &mut [u8],
        unique_pad_id: sys::HidsysUniquePadId,
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::hiddbgReadSerialFlash(
                offset,
                buffer.as_mut_ptr().cast(),
                buffer.len(),
                unique_pad_id,
            )
        };
        crate::result::check(res)
    }

    /// Gets the operation result for `unique_pad_id`.
    pub fn operation_result(&self, unique_pad_id: sys::HidsysUniquePadId) -> crate::Result<()> {
        let res = unsafe { sys::hiddbgGetOperationResult(unique_pad_id) };
        crate::result::check(res)
    }

    /// Gets the unique pad device type set internal value.
    pub fn unique_pad_device_type_set_internal(
        &self,
        unique_pad_id: sys::HidsysUniquePadId,
    ) -> crate::Result<u32> {
        let mut out: u32 = 0;
        let res = unsafe { sys::hiddbgGetUniquePadDeviceTypeSetInternal(unique_pad_id, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets abstracted pad handles into `handles`.
    ///
    /// Returns the total number of output handles.
    pub fn abstracted_pad_handles(
        &self,
        handles: &mut [sys::HiddbgAbstractedPadHandle],
    ) -> crate::Result<usize> {
        let count = handles.len().min(i32::MAX as usize) as sys::s32;
        let mut total: sys::s32 = 0;
        let res =
            unsafe { sys::hiddbgGetAbstractedPadHandles(handles.as_mut_ptr(), count, &mut total) };
        crate::result::check(res)?;
        Ok(total.max(0) as usize)
    }

    /// Gets the state of an abstracted pad.
    pub fn abstracted_pad_state(
        &self,
        handle: sys::HiddbgAbstractedPadHandle,
    ) -> crate::Result<sys::HiddbgAbstractedPadState> {
        let mut state: sys::HiddbgAbstractedPadState = unsafe { mem::zeroed() };
        let res = unsafe { sys::hiddbgGetAbstractedPadState(handle, &mut state) };
        crate::result::check(res)?;
        Ok(state)
    }

    /// Gets the states of several abstracted pads.
    ///
    /// Returns the total number of output states.
    pub fn abstracted_pads_state(
        &self,
        handles: &[sys::HiddbgAbstractedPadHandle],
        states: &mut [sys::HiddbgAbstractedPadState],
    ) -> crate::Result<usize> {
        let count = handles.len().min(states.len()).min(i32::MAX as usize) as sys::s32;
        let mut total: sys::s32 = 0;
        let res = unsafe {
            sys::hiddbgGetAbstractedPadsState(
                handles.as_ptr() as *mut sys::HiddbgAbstractedPadHandle,
                states.as_mut_ptr(),
                count,
                &mut total,
            )
        };
        crate::result::check(res)?;
        Ok(total.max(0) as usize)
    }

    /// Sets an auto pilot virtual pad state.
    pub fn set_autopilot_virtual_pad_state(
        &self,
        id: i8,
        state: &sys::HiddbgAbstractedPadState,
    ) -> crate::Result<()> {
        let res = unsafe { sys::hiddbgSetAutoPilotVirtualPadState(id, state) };
        crate::result::check(res)
    }

    /// Unsets an auto pilot virtual pad state.
    pub fn unset_autopilot_virtual_pad_state(&self, id: i8) -> crate::Result<()> {
        let res = unsafe { sys::hiddbgUnsetAutoPilotVirtualPadState(id) };
        crate::result::check(res)
    }

    /// Unsets all auto pilot virtual pad states.
    pub fn unset_all_autopilot_virtual_pad_state(&self) -> crate::Result<()> {
        let res = unsafe { sys::hiddbgUnsetAllAutoPilotVirtualPadState() };
        crate::result::check(res)
    }

    /// Attaches an HDLS work buffer.
    ///
    /// The returned guard borrows `buffer` until it is dropped.
    pub fn attach_hdls_work_buffer<'a>(
        &self,
        buffer: &'a mut [u8],
    ) -> crate::Result<HdlsWorkBuffer<'a>> {
        let mut session_id: sys::HiddbgHdlsSessionId = unsafe { mem::zeroed() };
        let res = unsafe {
            sys::hiddbgAttachHdlsWorkBuffer(
                &mut session_id,
                buffer.as_mut_ptr().cast(),
                buffer.len(),
            )
        };
        crate::result::check(res)?;
        Ok(HdlsWorkBuffer {
            session_id,
            _buffer: PhantomData,
        })
    }

    /// Attaches an HDLS virtual device.
    pub fn attach_hdls_virtual_device(
        &self,
        info: &sys::HiddbgHdlsDeviceInfo,
    ) -> crate::Result<sys::HiddbgHdlsHandle> {
        let mut handle: sys::HiddbgHdlsHandle = unsafe { mem::zeroed() };
        let res = unsafe { sys::hiddbgAttachHdlsVirtualDevice(&mut handle, info) };
        crate::result::check(res)?;
        Ok(handle)
    }

    /// Detaches an HDLS virtual device.
    pub fn detach_hdls_virtual_device(&self, handle: sys::HiddbgHdlsHandle) -> crate::Result<()> {
        let res = unsafe { sys::hiddbgDetachHdlsVirtualDevice(handle) };
        crate::result::check(res)
    }

    /// Sets the state of an HDLS virtual device.
    pub fn set_hdls_state(
        &self,
        handle: sys::HiddbgHdlsHandle,
        state: &sys::HiddbgHdlsState,
    ) -> crate::Result<()> {
        let res = unsafe { sys::hiddbgSetHdlsState(handle, state) };
        crate::result::check(res)
    }
}

impl Drop for Hiddbg {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `hiddbg` service.
        unsafe {
            sys::hiddbgExit();
        }
        OPEN.release();
    }
}

/// An attached HDLS work buffer.
///
/// The buffer is released in `Drop`.
pub struct HdlsWorkBuffer<'a> {
    session_id: sys::HiddbgHdlsSessionId,
    _buffer: PhantomData<&'a mut [u8]>,
}

impl HdlsWorkBuffer<'_> {
    /// Gets the session id.
    pub fn session_id(&self) -> sys::HiddbgHdlsSessionId {
        self.session_id
    }

    /// Returns whether an HDLS virtual device is attached.
    pub fn is_virtual_device_attached(&self, handle: sys::HiddbgHdlsHandle) -> crate::Result<bool> {
        let mut out = false;
        let res =
            unsafe { sys::hiddbgIsHdlsVirtualDeviceAttached(self.session_id, handle, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Dumps the HDLS Npad assignment state.
    pub fn dump_npad_assignment_state(&self) -> crate::Result<sys::HiddbgHdlsNpadAssignment> {
        let mut state: sys::HiddbgHdlsNpadAssignment = unsafe { mem::zeroed() };
        let res = unsafe { sys::hiddbgDumpHdlsNpadAssignmentState(self.session_id, &mut state) };
        crate::result::check(res)?;
        Ok(state)
    }

    /// Dumps the HDLS state list.
    pub fn dump_states(&self) -> crate::Result<sys::HiddbgHdlsStateList> {
        let mut state: sys::HiddbgHdlsStateList = unsafe { mem::zeroed() };
        let res = unsafe { sys::hiddbgDumpHdlsStates(self.session_id, &mut state) };
        crate::result::check(res)?;
        Ok(state)
    }

    /// Applies an HDLS Npad assignment state.
    pub fn apply_npad_assignment_state(
        &self,
        state: &sys::HiddbgHdlsNpadAssignment,
        flag: bool,
    ) -> crate::Result<()> {
        let res = unsafe { sys::hiddbgApplyHdlsNpadAssignmentState(self.session_id, state, flag) };
        crate::result::check(res)
    }

    /// Applies an HDLS state list.
    pub fn apply_state_list(&self, state: &sys::HiddbgHdlsStateList) -> crate::Result<()> {
        let res = unsafe { sys::hiddbgApplyHdlsStateList(self.session_id, state) };
        crate::result::check(res)
    }
}

impl Drop for HdlsWorkBuffer<'_> {
    fn drop(&mut self) {
        // SAFETY: this value attached the work buffer and owns its session.
        unsafe {
            sys::hiddbgReleaseHdlsWorkBuffer(self.session_id);
        }
    }
}

impl Hiddbg {
    /// Get the OperationEvent for the specified UniquePad.
    ///
    /// Only available with 6.0.0+.
    ///
    /// Calls `hiddbgAcquireOperationEventHandle`.
    pub fn acquire_operation_event_handle(
        &self,
        autoclear: bool,
        unique_pad_id: sys::HidsysUniquePadId,
    ) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe {
            sys::hiddbgAcquireOperationEventHandle(&mut out_event, autoclear, unique_pad_id)
        };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out_event) })
    }

    /// Gets the Service object for the actual hiddbg service session.
    ///
    /// Calls `hiddbgGetServiceSession`.
    pub fn service_session(&self) -> *mut sys::Service {
        unsafe { sys::hiddbgGetServiceSession() }
    }

    /// Writes SPI flash for the specified UniquePad.
    ///
    /// Calls `hiddbgWriteSerialFlash`. libnx waits for the operation to
    /// finish inside the call.
    ///
    /// # Panics
    ///
    /// Panics if `buffer` is not 0x1000-byte aligned, if its length is not a
    /// multiple of 0x1000, or if `size` is larger than `buffer.len()`.
    pub fn write_serial_flash(
        &self,
        offset: sys::u32_,
        buffer: &mut [u8],
        size: usize,
        unique_pad_id: sys::HidsysUniquePadId,
    ) -> crate::Result<()> {
        assert!(
            buffer.as_ptr() as usize % 0x1000 == 0,
            "serial flash buffer must be 0x1000-byte aligned"
        );
        assert!(
            buffer.len() % 0x1000 == 0,
            "serial flash buffer length must be a multiple of 0x1000"
        );
        assert!(
            size <= buffer.len(),
            "transfer size is larger than the buffer"
        );
        let res = unsafe {
            sys::hiddbgWriteSerialFlash(
                offset,
                buffer.as_mut_ptr().cast(),
                buffer.len(),
                size,
                unique_pad_id,
            )
        };
        crate::result::check(res)
    }
}
