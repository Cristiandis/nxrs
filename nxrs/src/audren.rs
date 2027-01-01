//! Audio renderer service wrappers from `switch/services/audren.h`.
//!
//! [`Audren`] is an exclusive guard for the global `audren` service.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::audren::Audren;
//!
//! let config = unsafe { core::mem::zeroed() };
//! let audren = Audren::open(&config)?.expect("audren already open");
//! audren.start_audio_renderer()?;
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

/// An exclusive guard for the global `audren` service.
pub struct Audren {
    _private: (),
}

impl Audren {
    /// Initializes the `audren` service with `config`.
    ///
    /// Returns `None` when another [`Audren`] guard is already alive.
    pub fn open(config: &sys::AudioRendererConfig) -> crate::Result<Option<Self>> {
        if !OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only `audren` guard and `config` is
        // readable.
        let res = unsafe { sys::audrenInitialize(config) };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Waits for the next audio frame.
    pub fn wait_frame(&self) {
        unsafe { sys::audrenWaitFrame() }
    }

    /// Gets the audio renderer state.
    pub fn get_state(&self) -> crate::Result<u32> {
        let mut out: u32 = 0;
        let res = unsafe { sys::audrenGetState(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Requests an audio renderer update.
    pub fn request_update_audio_renderer(
        &self,
        in_param: &[u8],
        out_param: &mut [u8],
        perf: &mut [u8],
    ) -> crate::Result<()> {
        // SAFETY: all slices are valid for their lengths and the `audren`
        // guard is open.
        let res = unsafe {
            sys::audrenRequestUpdateAudioRenderer(
                in_param.as_ptr().cast(),
                in_param.len(),
                out_param.as_mut_ptr().cast(),
                out_param.len(),
                perf.as_mut_ptr().cast(),
                perf.len(),
            )
        };
        crate::result::check(res)
    }

    /// Starts the audio renderer.
    pub fn start_audio_renderer(&self) -> crate::Result<()> {
        let res = unsafe { sys::audrenStartAudioRenderer() };
        crate::result::check(res)
    }

    /// Stops the audio renderer.
    pub fn stop_audio_renderer(&self) -> crate::Result<()> {
        let res = unsafe { sys::audrenStopAudioRenderer() };
        crate::result::check(res)
    }

    /// Sets the rendering time limit in percent.
    pub fn set_rendering_time_limit(&self, percent: i32) -> crate::Result<()> {
        let res =
            unsafe { sys::audrenSetAudioRendererRenderingTimeLimit(percent as core::ffi::c_int) };
        crate::result::check(res)
    }
}

impl Drop for Audren {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `audren` service.
        unsafe {
            sys::audrenExit();
        }
        OPEN.release();
    }
}

/// Returns the audio renderer revision that libnx was built for.
///
/// Calls libnx's `audrenGetRevision`.
pub fn revision() -> u32 {
    unsafe { sys::nxrs_inline_audrenGetRevision() }
}

/// Returns the number of memory pools in `config`.
///
/// Calls libnx's `audrenGetMemPoolCount`.
pub fn mem_pool_count(config: &sys::AudioRendererConfig) -> i32 {
    unsafe { sys::nxrs_inline_audrenGetMemPoolCount(config) }
}

/// Returns the input parameter size in bytes for `config`.
///
/// Calls libnx's `audrenGetInputParamSize`.
pub fn input_param_size(config: &sys::AudioRendererConfig) -> usize {
    unsafe { sys::nxrs_inline_audrenGetInputParamSize(config) }
}

/// Returns the output parameter size in bytes for `config`.
///
/// Calls libnx's `audrenGetOutputParamSize`.
pub fn output_param_size(config: &sys::AudioRendererConfig) -> usize {
    unsafe { sys::nxrs_inline_audrenGetOutputParamSize(config) }
}

impl Audren {
    /// Returns event that is signalled on new frame (autoclear=true).
    ///
    /// Calls `audrenGetFrameEvent`.
    pub fn frame_event(&self) -> *mut sys::Event {
        unsafe { sys::audrenGetFrameEvent() }
    }

    /// Gets the Service object for IAudioRenderer.
    ///
    /// Calls `audrenGetServiceSession_AudioRenderer`.
    pub fn service_session_audio_renderer(&self) -> *mut sys::Service {
        unsafe { sys::audrenGetServiceSession_AudioRenderer() }
    }
}
