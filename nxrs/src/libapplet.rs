//! Library applet helpers from `switch/applets/libapplet.h`.
//!
//! [`LibAppletArgs`] owns the common arguments, [`AppletHolder`] owns a
//! library applet session and closes it in `Drop`, and [`Storage`] carries
//! data in and out of the applet.

use core::ffi::c_void;
use core::mem;
use nxrs_sys as sys;

pub use crate::applet::Storage;

/// Common arguments for a library applet.
pub struct LibAppletArgs {
    raw: sys::LibAppletArgs,
}

impl LibAppletArgs {
    /// Creates common arguments for a library applet API `version`.
    pub fn new(version: u32) -> Self {
        let mut raw: sys::LibAppletArgs = unsafe { mem::zeroed() };
        unsafe { sys::libappletArgsCreate(&mut raw, version) };
        Self { raw }
    }

    /// Sets whether the applet plays its startup sound.
    pub fn set_play_startup_sound(&mut self, flag: bool) {
        unsafe { sys::libappletArgsSetPlayStartupSound(&mut self.raw, flag) }
    }

    /// Reads and validates the argument struct from the applet input data.
    ///
    /// Calls `libappletArgsPop`. Use it inside a library applet.
    pub fn pop() -> crate::Result<Self> {
        let mut raw: sys::LibAppletArgs = unsafe { mem::zeroed() };
        let res = unsafe { sys::libappletArgsPop(&mut raw) };
        crate::result::check(res)?;
        Ok(Self { raw })
    }

    /// Pushes these arguments to `holder`.
    pub fn push(&mut self, holder: &mut AppletHolder) -> crate::Result<()> {
        // SAFETY: `self.raw` is initialized and `holder.raw` is an open
        // holder.
        let res = unsafe { sys::libappletArgsPush(&mut self.raw, &mut holder.raw) };
        crate::result::check(res)
    }
}

/// A library applet session.
///
/// `Drop` calls `appletHolderClose`.
pub struct AppletHolder {
    raw: sys::AppletHolder,
}

impl AppletHolder {
    /// Creates a library applet holder for `id` with `mode`.
    pub fn create(id: sys::AppletId, mode: sys::LibAppletMode) -> crate::Result<Self> {
        let mut raw: sys::AppletHolder = unsafe { mem::zeroed() };
        let res = unsafe { sys::appletCreateLibraryApplet(&mut raw, id, mode) };
        crate::result::check(res)?;
        Ok(Self { raw })
    }

    /// Creates a library applet holder for a library applet that launches
    /// itself again.
    ///
    /// Calls `appletCreateLibraryAppletSelf`.
    pub fn create_self(id: sys::AppletId, mode: sys::LibAppletMode) -> crate::Result<Self> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut raw: sys::AppletHolder = unsafe { mem::zeroed() };
        // SAFETY: `raw` is writable.
        let res = unsafe { sys::appletCreateLibraryAppletSelf(&mut raw, id, mode) };
        crate::result::check(res)?;
        Ok(Self { raw })
    }

    /// Starts the applet and waits for it to finish.
    pub fn start(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::libappletStart(&mut self.raw) };
        crate::result::check(res)
    }

    /// Creates a storage from `data` and pushes it as input data.
    pub fn push_in_data(&mut self, data: &[u8]) -> crate::Result<()> {
        let ptr = if data.is_empty() {
            core::ptr::null()
        } else {
            data.as_ptr().cast()
        };
        let res = unsafe { sys::libappletPushInData(&mut self.raw, ptr, data.len()) };
        crate::result::check(res)
    }

    /// Pops output data into `buffer` and returns the bytes read.
    pub fn pop_out_data(&mut self, buffer: &mut [u8]) -> crate::Result<usize> {
        let mut size = 0usize;
        let ptr = if buffer.is_empty() {
            core::ptr::null_mut()
        } else {
            buffer.as_mut_ptr().cast()
        };
        let res = unsafe { sys::libappletPopOutData(&mut self.raw, ptr, buffer.len(), &mut size) };
        crate::result::check(res)?;
        Ok(size)
    }
}

impl Drop for AppletHolder {
    fn drop(&mut self) {
        // SAFETY: this value owns the holder from
        // `appletCreateLibraryApplet`.
        unsafe { sys::appletHolderClose(&mut self.raw) }
    }
}

/// Launches a library applet with input and output buffers.
///
/// Calls `libappletLaunch`. Returns the reply size. `arg` and `reply`
/// may be empty; libnx then receives a null pointer. `reply` is only
/// available when `reply` is non-empty.
pub fn launch(
    id: sys::AppletId,
    args: &mut LibAppletArgs,
    arg: &[u8],
    reply: &mut [u8],
) -> crate::Result<usize> {
    let arg_ptr = if arg.is_empty() {
        core::ptr::null()
    } else {
        arg.as_ptr().cast::<c_void>()
    };
    let reply_ptr = if reply.is_empty() {
        core::ptr::null_mut()
    } else {
        reply.as_mut_ptr().cast::<c_void>()
    };
    let mut reply_size = 0usize;
    let res = unsafe {
        sys::libappletLaunch(
            id,
            &mut args.raw,
            arg_ptr,
            arg.len(),
            reply_ptr,
            reply.len(),
            &mut reply_size,
        )
    };
    crate::result::check(res)?;
    Ok(reply_size)
}

/// Returns to the main Home Menu.
pub fn request_home_menu() -> crate::Result<()> {
    let res = unsafe { sys::libappletRequestHomeMenu() };
    crate::result::check(res)
}

/// Requests the console to jump to the system update screen.
pub fn request_jump_to_system_update() -> crate::Result<()> {
    let res = unsafe { sys::libappletRequestJumpToSystemUpdate() };
    crate::result::check(res)
}

/// Requests the console to jump to a story page.
pub fn request_jump_to_story(uid: sys::AccountUid, application_id: u64) -> crate::Result<()> {
    let res = unsafe { sys::libappletRequestJumpToStory(uid, application_id) };
    crate::result::check(res)
}

/// Requests the console to launch an application.
pub fn request_to_launch_application(
    application_id: u64,
    uid: sys::AccountUid,
    buffer: &[u8],
    sender: u32,
) -> crate::Result<()> {
    let ptr = if buffer.is_empty() {
        core::ptr::null()
    } else {
        buffer.as_ptr().cast()
    };
    let res = unsafe {
        sys::libappletRequestToLaunchApplication(application_id, uid, ptr, buffer.len(), sender)
    };
    crate::result::check(res)
}

impl AppletHolder {
    /// Returns a wait token for the holder exit event.
    ///
    /// Calls libnx's `appletHolderGetExitEvent`
    /// and then `waiterForEvent`. Returns `None` when libnx has no event.
    pub fn exit_wait_token(&mut self) -> Option<crate::sync::WaitToken<'_>> {
        let event = unsafe { sys::nxrs_inline_appletHolderGetExitEvent(&mut self.raw) };
        if event.is_null() {
            return None;
        }
        // SAFETY: `event` is owned by the holder and stays valid while it is
        // open.
        let raw = unsafe { sys::nxrs_inline_waiterForEvent(event) };
        Some(crate::sync::WaitToken::from_waitable(raw))
    }
}

/// Sets whether [`AppletHolder::start`] uses `appletHolderJump`.
///
/// Calls `libappletSetJumpFlag`. Pass `true` only inside a library
/// applet.
pub fn set_jump_flag(flag: bool) {
    unsafe { sys::libappletSetJumpFlag(flag) }
}

impl AppletHolder {
    /// Returns whether the AppletHolder object was initialized.
    ///
    /// Calls `appletHolderActive`.
    pub fn is_active(&mut self) -> bool {
        unsafe { sys::appletHolderActive(&mut self.raw) }
    }

    /// Waits on the `LibraryApplet` StateChangedEvent with timeout=0, and returns whether it was
    /// successful.
    ///
    /// Calls `appletHolderCheckFinished`.
    pub fn check_finished(&mut self) -> bool {
        unsafe { sys::appletHolderCheckFinished(&mut self.raw) }
    }

    /// Gets the `LibAppletExitReason` set by `appletHolderJoin`.
    ///
    /// Calls `appletHolderGetExitReason`.
    pub fn exit_reason(&mut self) -> sys::LibAppletExitReason {
        unsafe { sys::appletHolderGetExitReason(&mut self.raw) }
    }

    /// Gets the IndirectLayerConsumerHandle loaded during `appletCreateLibraryApplet`, on 2.0.0+.
    ///
    /// Only available when `LibAppletMode` is ::`LibAppletMode_BackgroundIndirect`.
    ///
    /// Calls `appletHolderGetIndirectLayerConsumerHandle`.
    pub fn indirect_layer_consumer_handle(&mut self) -> crate::Result<u64> {
        let mut out: sys::u64_ = 0;
        let res =
            unsafe { sys::appletHolderGetIndirectLayerConsumerHandle(&mut self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the `LibAppletInfo` for the specified `LibraryApplet`.
    ///
    /// Calls `appletHolderGetLibraryAppletInfo`.
    pub fn library_applet_info(&mut self) -> crate::Result<sys::LibAppletInfo> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut info: sys::LibAppletInfo = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::appletHolderGetLibraryAppletInfo(&mut self.raw, &mut info) };
        crate::result::check(res)?;
        Ok(info)
    }

    /// Returns a wait token for the holder pop interactive out data event.
    ///
    /// Calls `appletHolderGetPopInteractiveOutDataEvent` and then libnx's
    /// `waiterForEvent`. The token borrows the holder and returns `None` when
    /// libnx has no event.
    pub fn interactive_out_wait_token(
        &mut self,
    ) -> crate::Result<Option<crate::sync::WaitToken<'_>>> {
        let mut event: *mut sys::Event = core::ptr::null_mut();
        let res =
            unsafe { sys::appletHolderGetPopInteractiveOutDataEvent(&mut self.raw, &mut event) };
        crate::result::check(res)?;
        if event.is_null() {
            return Ok(None);
        }
        // SAFETY: the event belongs to the holder and lives while `h` is
        // borrowed.
        let raw = unsafe { sys::nxrs_inline_waiterForEvent(event) };
        Ok(Some(crate::sync::WaitToken::from_waitable(raw)))
    }

    /// Waits for the `LibraryApplet` to exit.
    ///
    /// Calls `appletHolderJoin`.
    pub fn join(&mut self) {
        unsafe { sys::appletHolderJoin(&mut self.raw) };
    }

    /// Jumps to the `LibraryApplet`, with the current-`LibraryApplet` being terminated. This will
    /// enter an infinite-sleep-loop on success.
    ///
    /// Only available with `AppletType_LibraryApplet`.
    ///
    /// Calls `appletHolderJump`.
    pub fn jump(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::appletHolderJump(&mut self.raw) };
        crate::result::check(res)
    }

    /// Pops a storage from `LibraryApplet` Interactive output.
    ///
    /// Calls `appletHolderPopInteractiveOutData`.
    pub fn pop_interactive_out_storage(&mut self) -> crate::Result<Storage> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut raw: sys::AppletStorage = unsafe { mem::zeroed() };
        let res = unsafe { sys::appletHolderPopInteractiveOutData(&mut self.raw, &mut raw) };
        crate::result::check(res)?;
        Ok(Storage::from_raw(raw))
    }

    /// Pops a storage from `LibraryApplet` output.
    ///
    /// Calls `appletHolderPopOutData`.
    pub fn pop_out_storage(&mut self) -> crate::Result<Storage> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut raw: sys::AppletStorage = unsafe { mem::zeroed() };
        let res = unsafe { sys::appletHolderPopOutData(&mut self.raw, &mut raw) };
        crate::result::check(res)?;
        Ok(Storage::from_raw(raw))
    }

    /// PresetLibraryAppletGpuTimeSliceZero.
    ///
    /// Only available with 10.0.0+.
    ///
    /// Calls `appletHolderPresetLibraryAppletGpuTimeSliceZero`.
    pub fn preset_library_applet_gpu_time_slice_zero(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::appletHolderPresetLibraryAppletGpuTimeSliceZero(&mut self.raw) };
        crate::result::check(res)
    }

    /// Pushes a storage for `LibraryApplet` Extra storage input.
    ///
    /// Calls `appletHolderPushExtraStorage`.
    pub fn push_extra_storage(&mut self, mut s: Storage) -> crate::Result<()> {
        let res = unsafe { sys::appletHolderPushExtraStorage(&mut self.raw, s.raw_mut()) };
        crate::result::check(res)
    }

    /// Pushes a storage for `LibraryApplet` input.
    ///
    /// Calls `appletHolderPushInData`.
    pub fn push_in_storage(&mut self, mut s: Storage) -> crate::Result<()> {
        let res = unsafe { sys::appletHolderPushInData(&mut self.raw, s.raw_mut()) };
        crate::result::check(res)
    }

    /// Pushes a storage for `LibraryApplet` Interactive input.
    ///
    /// Calls `appletHolderPushInteractiveInData`.
    pub fn push_interactive_in_storage(&mut self, mut s: Storage) -> crate::Result<()> {
        let res = unsafe { sys::appletHolderPushInteractiveInData(&mut self.raw, s.raw_mut()) };
        crate::result::check(res)
    }

    /// Requests the `LibraryApplet` to exit. The command is only used if
    /// `appletHolderCheckFinished` returns false.
    ///
    /// Calls `appletHolderRequestExit`.
    pub fn request_exit(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::appletHolderRequestExit(&mut self.raw) };
        crate::result::check(res)
    }

    /// Uses cmds GetAppletStateChangedEvent and RequestExit, then waits for the `LibraryApplet`
    /// to exit with the specified timeout. If a timeout occurs, the Terminate cmd is used.
    ///
    /// Calls `appletHolderRequestExitOrTerminate`.
    pub fn request_exit_or_terminate(&mut self, timeout: sys::u64_) -> crate::Result<()> {
        let res = unsafe { sys::appletHolderRequestExitOrTerminate(&mut self.raw, timeout) };
        crate::result::check(res)
    }

    /// Sets OutOfFocusApplicationSuspendingEnabled.
    ///
    /// Only available with `AppletType_*Application`.
    ///
    /// Calls `appletHolderSetOutOfFocusApplicationSuspendingEnabled`.
    pub fn set_out_of_focus_application_suspending_enabled(
        &mut self,
        flag: bool,
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::appletHolderSetOutOfFocusApplicationSuspendingEnabled(&mut self.raw, flag)
        };
        crate::result::check(res)
    }

    /// Starts the `LibraryApplet`.
    ///
    /// Calls `appletHolderStart`.
    pub fn start_without_waiting(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::appletHolderStart(&mut self.raw) };
        crate::result::check(res)
    }

    /// Terminate the `LibraryApplet`.
    ///
    /// Calls `appletHolderTerminate`.
    pub fn terminate(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::appletHolderTerminate(&mut self.raw) };
        crate::result::check(res)
    }

    /// Waits for the PopInteractiveOutDataEvent and StateChangedEvent.
    ///
    /// Calls `appletHolderWaitInteractiveOut`.
    pub fn wait_interactive_out(&mut self) -> bool {
        unsafe { sys::appletHolderWaitInteractiveOut(&mut self.raw) }
    }
}
