//! Audio input service wrappers from `switch/services/audin.h`.
//!
//! [`Audin`] is an exclusive guard for the global `audin` service.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::audin::Audin;
//!
//! let audin = Audin::open()?.expect("audin already open");
//! let rate = audin.sample_rate();
//! # let _ = rate;
//! # Ok::<(), nxrs::Error>(())
//! ```

use core::ffi::CStr;
use core::mem;
use crate::guard::Guard;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

/// A libnx `AudioInBuffer` record together with the sample storage it points
/// to.
///
/// The record cannot outlive its storage, and the pointer inside the record is
/// built from the slice, so callers do not pass raw pointers.
pub struct AudioInBuffer<'a> {
    raw: sys::AudioInBuffer,
    samples: &'a mut [u8],
}

impl<'a> AudioInBuffer<'a> {
    /// Creates a capture buffer from writable sample storage.
    ///
    /// Calls no libnx function. It fills the fields of the libnx
    /// `AudioInBuffer` record.
    ///
    /// # Panics
    ///
    /// Panics if `samples` is empty, if its pointer is not 0x1000-byte
    /// aligned, or if its length is not a multiple of 0x1000 bytes.
    pub fn new(samples: &'a mut [u8]) -> Self {
        assert!(!samples.is_empty(), "audio samples must not be empty");
        assert!(
            samples.as_ptr() as usize % 0x1000 == 0,
            "audio sample buffer must be page-aligned"
        );
        assert!(
            samples.len() % 0x1000 == 0,
            "audio sample buffer length must be page-aligned"
        );
        let mut raw: sys::AudioInBuffer = unsafe { mem::zeroed() };
        raw.buffer = samples.as_mut_ptr().cast();
        raw.buffer_size = samples.len() as u64;
        raw.data_size = samples.len() as u64;
        raw.data_offset = 0;
        Self { raw, samples }
    }
}

/// An exclusive guard for the global `audin` service.
pub struct Audin {
    _private: (),
}

impl Audin {
    /// Initializes the `audin` service.
    ///
    /// Returns `None` when another [`Audin`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !OPEN.acquire()
        {
            return Ok(None);
        }
        // SAFETY: this process holds the only `audin` guard.
        let res = unsafe { sys::audinInitialize() };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Lists audio input device names into `device_names`.
    ///
    /// Returns the device name count reported by libnx.
    /// # Panics
    ///
    /// Panics if `device_names` is empty or its length is not a multiple of
    /// `0x100` bytes.
    pub fn list_audio_ins(&self, device_names: &mut [u8]) -> crate::Result<u32> {
        assert!(
            !device_names.is_empty(),
            "audio device name buffer must not be empty"
        );
        assert!(
            device_names.len() % 0x100 == 0,
            "audio device name buffer length must be a multiple of 0x100 bytes"
        );
        let count = (device_names.len() / 0x100).min(i32::MAX as usize) as sys::s32;
        let mut total: u32 = 0;
        // is writable.
        let res = unsafe {
            sys::audinListAudioIns(device_names.as_mut_ptr().cast(), count, &mut total)
        };
        crate::result::check(res)?;
        Ok(total)
    }

    /// Opens an audio input device.
    ///
    /// Returns the output sample rate, channel count, PCM format, and state.
    pub fn open_audio_in(
        &self,
        device_name_in: &CStr,
        device_name_out: &mut [u8],
        sample_rate_in: u32,
        channel_count_in: u32,
    ) -> crate::Result<(u32, u32, sys::PcmFormat, sys::AudioInState)> {
        assert!(
            device_name_out.len() >= 0x100,
            "audio device name output buffer must be at least 0x100 bytes"
        );
        let mut sample_rate_out: u32 = 0;
        let mut channel_count_out: u32 = 0;
        let mut format: sys::PcmFormat = unsafe { core::mem::zeroed() };
        let mut state: sys::AudioInState = 0;
        // writable, all outputs are writable, and the `audin` guard is open.
        let res = unsafe {
            sys::audinOpenAudioIn(
                device_name_in.as_ptr(),
                device_name_out.as_mut_ptr().cast(),
                sample_rate_in,
                channel_count_in,
                &mut sample_rate_out,
                &mut channel_count_out,
                &mut format,
                &mut state,
            )
        };
        crate::result::check(res)?;
        Ok((sample_rate_out, channel_count_out, format, state))
    }

    /// Gets the audio input state.
    pub fn get_audio_in_state(&self) -> crate::Result<sys::AudioInState> {
        let mut state: sys::AudioInState = 0;
        let res = unsafe { sys::audinGetAudioInState(&mut state) };
        crate::result::check(res)?;
        Ok(state)
    }

    /// Starts audio input.
    pub fn start_audio_in(&self) -> crate::Result<()> {
        let res = unsafe { sys::audinStartAudioIn() };
        crate::result::check(res)
    }

    /// Stops audio input.
    pub fn stop_audio_in(&self) -> crate::Result<()> {
        let res = unsafe { sys::audinStopAudioIn() };
        crate::result::check(res)
    }

    /// Returns the active device sample rate.
    pub fn sample_rate(&self) -> u32 {
        unsafe { sys::audinGetSampleRate() }
    }

    /// Returns the active device channel count.
    pub fn channel_count(&self) -> u32 {
        unsafe { sys::audinGetChannelCount() }
    }

    /// Returns the active device PCM format.
    pub fn pcm_format(&self) -> sys::PcmFormat {
        unsafe { sys::audinGetPcmFormat() }
    }

    /// Returns the active device state.
    pub fn device_state(&self) -> sys::AudioInState {
        unsafe { sys::audinGetDeviceState() }
    }
}

impl Audin {
    /// Appends `buffer` to the audio input queue without waiting.
    ///
    ///
    /// # Safety
    ///
    /// The caller must keep `buffer` and its sample storage alive and must not
    /// access or modify them until the buffer is released with
    /// [`Audin::released_audio_in_buffers`] or [`Audin::wait_capture_finish`].
    pub unsafe fn append_audio_in_buffer(
        &self,
        buffer: &mut AudioInBuffer<'_>,
    ) -> crate::Result<()> {
        let res = unsafe { sys::audinAppendAudioInBuffer(&mut buffer.raw) };
        crate::result::check(res)
    }

    /// Captures audio into `source`, waits for completion, and returns the
    /// captured bytes.
    ///
    /// Calls `audinCaptureBuffer`, which blocks until the buffer is
    /// released.
    pub fn capture_buffer<'b>(
        &self,
        source: &'b mut AudioInBuffer<'_>,
    ) -> crate::Result<&'b [u8]> {
        let mut released: *mut sys::AudioInBuffer = core::ptr::null_mut();
        // SAFETY: `source.raw` points to its owned samples and the call blocks
        // until the service finishes writing them.
        let res = unsafe { sys::audinCaptureBuffer(&mut source.raw, &mut released) };
        crate::result::check(res)?;
        let len = (source.raw.data_size as usize).min(source.samples.len());
        Ok(&source.samples[..len])
    }

    /// Returns whether `buffer` is still queued for capture.
    pub fn contains_audio_in_buffer(
        &self,
        buffer: &mut AudioInBuffer<'_>,
    ) -> crate::Result<bool> {
        let mut contains = false;
        // SAFETY: `buffer.raw` is valid while borrowed and `contains` is
        // writable.
        let res = unsafe { sys::audinContainsAudioInBuffer(&mut buffer.raw, &mut contains) };
        crate::result::check(res)?;
        Ok(contains)
    }

    /// Returns the next released audio input buffer and its count.
    pub fn released_audio_in_buffers(
        &self,
    ) -> crate::Result<(*mut sys::AudioInBuffer, u32)> {
        let mut buffer: *mut sys::AudioInBuffer = core::ptr::null_mut();
        let mut count: u32 = 0;
        let res = unsafe { sys::audinGetReleasedAudioInBuffer(&mut buffer, &mut count) };
        crate::result::check(res)?;
        Ok((buffer, count))
    }

    /// Waits for capture to finish.
    ///
    /// Returns the released buffer pointer and count.
    pub fn wait_capture_finish(
        &self,
        timeout: u64,
    ) -> crate::Result<(*mut sys::AudioInBuffer, u32)> {
        let mut released: *mut sys::AudioInBuffer = core::ptr::null_mut();
        let mut count: u32 = 0;
        let res = unsafe {
            sys::audinWaitCaptureFinish(&mut released, &mut count, timeout)
        };
        crate::result::check(res)?;
        Ok((released, count))
    }

    /// Returns the raw `audin` service session.
    pub fn service_session() -> *mut sys::Service {
        unsafe { sys::audinGetServiceSession() }
    }

    /// Returns the raw `audin` audio input service session.
    pub fn audio_in_service_session() -> *mut sys::Service {
        unsafe { sys::audinGetServiceSession_AudioIn() }
    }

}

impl Drop for Audin {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `audin` service.
        unsafe {
            sys::audinExit();
        }
        OPEN.release();
    }
}
