//! Library applet helpers from `switch/applets/libapplet.h`.
//!
//! [`LibAppletArgs`] owns the common arguments, [`AppletHolder`] owns a
//! library applet session and closes it in `Drop`, and [`AppletStorage`]
//! owns an input or output storage.

use core::ffi::c_void;
use core::mem;
use nxrs_sys as sys;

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
        // `data.len()` bytes.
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
        // `buffer.len()` bytes, and `size` is writable.
        let res = unsafe {
            sys::libappletPopOutData(&mut self.raw, ptr, buffer.len(), &mut size)
        };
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

/// An applet storage that owns its handles.
///
/// `Drop` calls `appletStorageClose`.
pub struct AppletStorage {
    raw: sys::AppletStorage,
}

impl AppletStorage {
    /// Creates a storage and writes `data` at offset 0.
    pub fn from_buffer(data: &[u8]) -> crate::Result<Self> {
        let mut raw: sys::AppletStorage = unsafe { mem::zeroed() };
        let ptr = if data.is_empty() {
            core::ptr::null()
        } else {
            data.as_ptr().cast::<c_void>()
        };
        // bytes.
        let res = unsafe { sys::libappletCreateWriteStorage(&mut raw, ptr, data.len()) };
        crate::result::check(res)?;
        Ok(Self { raw })
    }

    /// Reads storage data at offset 0 into `buffer` and returns the bytes
    /// read.
    pub fn read(&mut self, buffer: &mut [u8]) -> crate::Result<usize> {
        let mut size = 0usize;
        let ptr = if buffer.is_empty() {
            core::ptr::null_mut()
        } else {
            buffer.as_mut_ptr().cast::<c_void>()
        };
        // `buffer.len()` bytes, and `size` is writable.
        let res = unsafe {
            sys::libappletReadStorage(&mut self.raw, ptr, buffer.len(), &mut size)
        };
        crate::result::check(res)?;
        Ok(size)
    }
}

impl Drop for AppletStorage {
    fn drop(&mut self) {
        // SAFETY: this value owns the storage from
        // `libappletCreateWriteStorage` or an applet pop call.
        unsafe { sys::appletStorageClose(&mut self.raw) }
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
    // `reply` is writable for its length, and `reply_size` is writable.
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
    // arguments are plain values.
    let res = unsafe {
        sys::libappletRequestToLaunchApplication(
            application_id,
            uid,
            ptr,
            buffer.len(),
            sender,
        )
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
