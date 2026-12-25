//! Audio output service wrappers from `switch/services/audout.h`.
//!
//! [`Audout`], [`AudoutA`], and [`AudoutD`] are exclusive guards for the
//! `audout`, `audout:a`, and `audout:d` services.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::audout::Audout;
//!
//! let audout = Audout::open()?.expect("audout already open");
//! audout.start_audio_out()?;
//! # Ok::<(), nxrs::Error>(())
//! ```

use core::ffi::CStr;
use core::mem;
use crate::guard::Guard;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();
static A_OPEN: Guard = Guard::new();
static D_OPEN: Guard = Guard::new();

/// A libnx `AudioOutBuffer` record together with the sample storage it points
/// to.
///
/// The record cannot outlive `samples`, and the pointer inside the record is
/// built from the slice, so callers do not pass raw pointers.
pub struct AudioOutBuffer<'a> {
    raw: sys::AudioOutBuffer,
    samples: &'a [u8],
}

impl<'a> AudioOutBuffer<'a> {
    /// Creates a playback buffer from PCM samples.
    ///
    /// Calls no libnx function. It fills the fields of the libnx
    /// `AudioOutBuffer` record.
    ///
    /// # Panics
    ///
    /// Panics if `samples` is empty, if its pointer is not 0x1000-byte
    /// aligned, or if its length is not a multiple of 0x1000 bytes.
    pub fn new(samples: &'a [u8]) -> Self {
        assert!(!samples.is_empty(), "audio samples must not be empty");
        assert!(
            samples.as_ptr() as usize % 0x1000 == 0,
            "audio sample buffer must be page-aligned"
        );
        assert!(
            samples.len() % 0x1000 == 0,
            "audio sample buffer length must be page-aligned"
        );
        let mut raw: sys::AudioOutBuffer = unsafe { mem::zeroed() };
        raw.buffer = samples.as_ptr() as *mut core::ffi::c_void;
        raw.buffer_size = samples.len() as u64;
        raw.data_size = samples.len() as u64;
        raw.data_offset = 0;
        Self { raw, samples }
    }

    /// Returns the sample slice owned by this buffer.
    pub fn samples(&self) -> &[u8] {
        self.samples
    }
}

/// An exclusive guard for the global `audout` service.
pub struct Audout {
    _private: (),
}

impl Audout {
    /// Initializes the `audout` service.
    ///
    /// Returns `None` when another [`Audout`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !OPEN.acquire()
        {
            return Ok(None);
        }
        // SAFETY: this process holds the only `audout` guard.
        let res = unsafe { sys::audoutInitialize() };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Lists audio output device names into `device_names`.
    ///
    /// Returns the device name count reported by libnx.
    /// # Panics
    ///
    /// Panics if `device_names` is empty or its length is not a multiple of
    /// `0x100` bytes, because libnx stores one 0x100-byte name per slot.
    pub fn list_audio_outs(&self, device_names: &mut [u8]) -> crate::Result<u32> {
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
            sys::audoutListAudioOuts(device_names.as_mut_ptr().cast(), count, &mut total)
        };
        crate::result::check(res)?;
        Ok(total)
    }

    /// Opens an audio output device.
    ///
    /// Returns the output sample rate, channel count, PCM format, and state.
    pub fn open_audio_out(
        &self,
        device_name_in: &CStr,
        device_name_out: &mut [u8],
        sample_rate_in: u32,
        channel_count_in: u32,
    ) -> crate::Result<(u32, u32, sys::PcmFormat, sys::AudioOutState)> {
        // # Panics
        //
        // Panics if `device_name_out` is shorter than 0x100 bytes.
        assert!(
            device_name_out.len() >= 0x100,
            "audio device name output buffer must be at least 0x100 bytes"
        );
        let mut sample_rate_out: u32 = 0;
        let mut channel_count_out: u32 = 0;
        let mut format: sys::PcmFormat = unsafe { mem::zeroed() };
        let mut state: sys::AudioOutState = 0;
        // writable, all outputs are writable, and the `audout` guard is open.
        let res = unsafe {
            sys::audoutOpenAudioOut(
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

    /// Gets the audio output state.
    pub fn get_audio_out_state(&self) -> crate::Result<sys::AudioOutState> {
        let mut state: sys::AudioOutState = 0;
        let res = unsafe { sys::audoutGetAudioOutState(&mut state) };
        crate::result::check(res)?;
        Ok(state)
    }

    /// Starts audio output.
    pub fn start_audio_out(&self) -> crate::Result<()> {
        let res = unsafe { sys::audoutStartAudioOut() };
        crate::result::check(res)
    }

    /// Stops audio output.
    pub fn stop_audio_out(&self) -> crate::Result<()> {
        let res = unsafe { sys::audoutStopAudioOut() };
        crate::result::check(res)
    }

    /// Gets the audio output buffer count.
    pub fn audio_out_buffer_count(&self) -> crate::Result<u32> {
        let mut count: u32 = 0;
        let res = unsafe { sys::audoutGetAudioOutBufferCount(&mut count) };
        crate::result::check(res)?;
        Ok(count)
    }

    /// Gets the played sample count.
    pub fn audio_out_played_sample_count(&self) -> crate::Result<u64> {
        let mut count: u64 = 0;
        let res = unsafe { sys::audoutGetAudioOutPlayedSampleCount(&mut count) };
        crate::result::check(res)?;
        Ok(count)
    }

    /// Flushes the audio output buffers.
    ///
    /// Returns whether any buffer was flushed.
    pub fn flush_audio_out_buffers(&self) -> crate::Result<bool> {
        let mut flushed = false;
        let res = unsafe { sys::audoutFlushAudioOutBuffers(&mut flushed) };
        crate::result::check(res)?;
        Ok(flushed)
    }

    /// Sets the audio output volume.
    pub fn set_audio_out_volume(&self, volume: f32) -> crate::Result<()> {
        let res = unsafe { sys::audoutSetAudioOutVolume(volume) };
        crate::result::check(res)
    }

    /// Gets the audio output volume.
    pub fn audio_out_volume(&self) -> crate::Result<f32> {
        let mut volume: f32 = 0.0;
        let res = unsafe { sys::audoutGetAudioOutVolume(&mut volume) };
        crate::result::check(res)?;
        Ok(volume)
    }

    /// Returns the active device sample rate.
    pub fn sample_rate(&self) -> u32 {
        unsafe { sys::audoutGetSampleRate() }
    }

    /// Returns the active device channel count.
    pub fn channel_count(&self) -> u32 {
        unsafe { sys::audoutGetChannelCount() }
    }

    /// Returns the active device PCM format.
    pub fn pcm_format(&self) -> sys::PcmFormat {
        unsafe { sys::audoutGetPcmFormat() }
    }

    /// Returns the active device state.
    pub fn device_state(&self) -> sys::AudioOutState {
        unsafe { sys::audoutGetDeviceState() }
    }
}

impl Audout {
    /// Returns whether `buffer` is still queued for playback.
    pub fn contains_audio_out_buffer(
        &self,
        buffer: &mut AudioOutBuffer<'_>,
    ) -> crate::Result<bool> {
        let mut contains = false;
        // SAFETY: `buffer.raw` points to its owned samples and `contains` is
        // writable.
        let res = unsafe { sys::audoutContainsAudioOutBuffer(&mut buffer.raw, &mut contains) };
        crate::result::check(res)?;
        Ok(contains)
    }

    /// Returns the next released audio output buffer and its count.
    pub fn released_audio_out_buffers(
        &self,
    ) -> crate::Result<(*mut sys::AudioOutBuffer, u32)> {
        let mut buffer: *mut sys::AudioOutBuffer = core::ptr::null_mut();
        let mut count: u32 = 0;
        let res = unsafe { sys::audoutGetReleasedAudioOutBuffer(&mut buffer, &mut count) };
        crate::result::check(res)?;
        Ok((buffer, count))
    }

    /// Plays `source` and waits for playback to finish.
    ///
    /// Calls `audoutPlayBuffer`, which blocks until the buffer is
    /// released.
    pub fn play_buffer(&self, source: &mut AudioOutBuffer<'_>) -> crate::Result<()> {
        let mut released: *mut sys::AudioOutBuffer = core::ptr::null_mut();
        // SAFETY: `source.raw` points to samples that stay alive for the
        // blocking call, and `released` is writable.
        let res = unsafe { sys::audoutPlayBuffer(&mut source.raw, &mut released) };
        crate::result::check(res)
    }

    /// Returns the raw `audout` service session.
    pub fn service_session() -> *mut sys::Service {
        unsafe { sys::audoutGetServiceSession() }
    }

    /// Returns the raw `audout` audio output service session.
    pub fn audio_out_service_session() -> *mut sys::Service {
        unsafe { sys::audoutGetServiceSession_AudioOut() }
    }

    /// Returns the raw `audout:a` service session.
    pub fn audouta_service_session() -> *mut sys::Service {
        unsafe { sys::audoutaGetServiceSession() }
    }

    /// Returns the raw `audout:d` service session.
    pub fn audoutd_service_session() -> *mut sys::Service {
        unsafe { sys::audoutdGetServiceSession() }
    }

}

impl Drop for Audout {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `audout` service.
        unsafe {
            sys::audoutExit();
        }
        OPEN.release();
    }
}

/// An exclusive guard for the global `audout:a` service.
pub struct AudoutA {
    _private: (),
}

impl AudoutA {
    /// Initializes the `audout:a` service.
    ///
    /// Returns `None` when another [`AudoutA`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !A_OPEN.acquire()
        {
            return Ok(None);
        }
        // SAFETY: this process holds the only `audout:a` guard.
        let res = unsafe { sys::audoutaInitialize() };
        if let Err(err) = crate::result::check(res) {
            A_OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Requests suspend for `pid`.
    pub fn request_suspend(&self, pid: u64, delay: u64) -> crate::Result<()> {
        // data.
        let res = unsafe { sys::audoutaRequestSuspend(pid, delay) };
        crate::result::check(res)
    }

    /// Requests resume for `pid`.
    pub fn request_resume(&self, pid: u64, delay: u64) -> crate::Result<()> {
        // data.
        let res = unsafe { sys::audoutaRequestResume(pid, delay) };
        crate::result::check(res)
    }

    /// Gets the process master volume.
    pub fn process_master_volume(&self, pid: u64) -> crate::Result<f32> {
        let mut volume: f32 = 0.0;
        let res = unsafe { sys::audoutaGetProcessMasterVolume(pid, &mut volume) };
        crate::result::check(res)?;
        Ok(volume)
    }

    /// Sets the process master volume.
    pub fn set_process_master_volume(
        &self,
        pid: u64,
        delay: u64,
        volume: f32,
    ) -> crate::Result<()> {
        // data.
        let res = unsafe { sys::audoutaSetProcessMasterVolume(pid, delay, volume) };
        crate::result::check(res)
    }

    /// Gets the process record volume.
    pub fn process_record_volume(&self, pid: u64) -> crate::Result<f32> {
        let mut volume: f32 = 0.0;
        let res = unsafe { sys::audoutaGetProcessRecordVolume(pid, &mut volume) };
        crate::result::check(res)?;
        Ok(volume)
    }

    /// Sets the process record volume.
    pub fn set_process_record_volume(
        &self,
        pid: u64,
        delay: u64,
        volume: f32,
    ) -> crate::Result<()> {
        // data.
        let res = unsafe { sys::audoutaSetProcessRecordVolume(pid, delay, volume) };
        crate::result::check(res)
    }
}

impl Drop for AudoutA {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `audout:a` service.
        unsafe {
            sys::audoutaExit();
        }
        A_OPEN.release();
    }
}

/// An exclusive guard for the global `audout:d` service.
pub struct AudoutD {
    _private: (),
}

impl AudoutD {
    /// Initializes the `audout:d` service.
    ///
    /// Returns `None` when another [`AudoutD`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !D_OPEN.acquire()
        {
            return Ok(None);
        }
        // SAFETY: this process holds the only `audout:d` guard.
        let res = unsafe { sys::audoutdInitialize() };
        if let Err(err) = crate::result::check(res) {
            D_OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Requests suspend for debug for `pid`.
    pub fn request_suspend_for_debug(&self, pid: u64, delay: u64) -> crate::Result<()> {
        // data.
        let res = unsafe { sys::audoutdRequestSuspendForDebug(pid, delay) };
        crate::result::check(res)
    }

    /// Requests resume for debug for `pid`.
    pub fn request_resume_for_debug(&self, pid: u64, delay: u64) -> crate::Result<()> {
        // data.
        let res = unsafe { sys::audoutdRequestResumeForDebug(pid, delay) };
        crate::result::check(res)
    }
}

impl Drop for AudoutD {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `audout:d` service.
        unsafe {
            sys::audoutdExit();
        }
        D_OPEN.release();
    }
}
