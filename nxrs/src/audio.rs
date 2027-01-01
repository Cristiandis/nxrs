//! Audio output wrapper from `switch/services/audout.h`.
//!
//! [`AudioOut`] is an exclusive guard for the global libnx audio output
//! session. It initializes `audout` on creation and exits it in `Drop`.
//!
//! This is the simple way to play sound: one buffer at a time. To play sound
//! without gaps, use `nxrs::audio_queue`. Both use the same session, so only
//! one of them can be open.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::audio::AudioOut;
//!
//! if let Some(audio) = AudioOut::open()? {
//!     audio.start()?;
//!     audio.set_volume(0.5)?;
//!     audio.stop()?;
//! }
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::audout::OPEN;
use core::mem;
use nxrs_sys as sys;

/// PCM sample format.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum PcmFormat {
    /// Invalid or unknown format.
    Invalid,
    /// 8-bit integers.
    Int8,
    /// 16-bit integers.
    Int16,
    /// 24-bit integers.
    Int24,
    /// 32-bit integers.
    Int32,
    /// 32-bit floats.
    Float,
    /// ADPCM.
    Adpcm,
    /// A value not known to this wrapper.
    Other(u32),
}

impl PcmFormat {
    fn from_raw(raw: sys::PcmFormat) -> Self {
        match raw {
            sys::PcmFormat_PcmFormat_Invalid => PcmFormat::Invalid,
            sys::PcmFormat_PcmFormat_Int8 => PcmFormat::Int8,
            sys::PcmFormat_PcmFormat_Int16 => PcmFormat::Int16,
            sys::PcmFormat_PcmFormat_Int24 => PcmFormat::Int24,
            sys::PcmFormat_PcmFormat_Int32 => PcmFormat::Int32,
            sys::PcmFormat_PcmFormat_Float => PcmFormat::Float,
            sys::PcmFormat_PcmFormat_Adpcm => PcmFormat::Adpcm,
            other => PcmFormat::Other(other),
        }
    }
}

/// Audio output device state.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum AudioOutState {
    /// Playback is started.
    Started,
    /// Playback is stopped.
    Stopped,
    /// A value not known to this wrapper.
    Other(u32),
}

impl AudioOutState {
    fn from_raw(raw: sys::AudioOutState) -> Self {
        match raw {
            sys::AudioOutState_AudioOutState_Started => AudioOutState::Started,
            sys::AudioOutState_AudioOutState_Stopped => AudioOutState::Stopped,
            other => AudioOutState::Other(other),
        }
    }
}

/// An exclusive guard for the global `audout` session.
///
/// The guard also owns one libnx audio output buffer record. Use
/// [`AudioOut::submit`] with a `'static` sample buffer and then wait with
/// [`AudioOut::wait_for_playback`].
pub struct AudioOut {
    raw_buffer: sys::AudioOutBuffer,
    in_flight: bool,
}

impl AudioOut {
    /// Initializes libnx audio output and returns a guard.
    ///
    /// Returns `None` when another [`AudioOut`] or an
    /// [`Audout`](crate::audout::Audout) is already open.
    pub fn open() -> crate::Result<Option<Self>> {
        if !OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only audio output guard.
        let res = unsafe { sys::audoutInitialize() };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        let raw_buffer = unsafe { mem::zeroed() };
        Ok(Some(Self {
            raw_buffer,
            in_flight: false,
        }))
    }

    /// Submits a static PCM sample buffer for playback.
    ///
    /// `samples` must be non-empty, page-aligned, and its length must be a
    /// multiple of 4096 bytes, as libnx requires. Because the buffer is
    /// `'static` and the buffer record lives inside this guard, libnx may keep
    /// both pointers until playback finishes.
    ///
    /// Call [`AudioOut::wait_for_playback`] after this before submitting again.
    ///
    /// # Panics
    ///
    /// Panics if `samples` is not page-aligned, its length is not a multiple
    /// of 4096 bytes, or a previous buffer is still in flight.
    pub fn submit(&mut self, samples: &'static [u8]) -> crate::Result<()> {
        assert!(!self.in_flight, "an audio buffer is still in flight");
        assert!(!samples.is_empty(), "audio samples must not be empty");
        assert!(
            samples.as_ptr() as usize % 0x1000 == 0,
            "audio sample buffer must be page-aligned"
        );
        assert!(
            samples.len() % 0x1000 == 0,
            "audio sample buffer length must be page-aligned"
        );
        self.raw_buffer.next = core::ptr::null_mut();
        self.raw_buffer.buffer = samples.as_ptr() as *mut core::ffi::c_void;
        self.raw_buffer.buffer_size = samples.len() as u64;
        self.raw_buffer.data_size = samples.len() as u64;
        self.raw_buffer.data_offset = 0;
        // SAFETY: the buffer record lives in `self` and `samples` is static,
        // so both stay valid until playback finishes or the guard exits.
        let res = unsafe { sys::audoutAppendAudioOutBuffer(&mut self.raw_buffer) };
        crate::result::check(res)?;
        self.in_flight = true;
        Ok(())
    }

    /// Waits for the submitted buffer to finish playback.
    ///
    /// Pass `u64::MAX` to wait without a timeout. Calls
    /// `audoutWaitPlayFinish`.
    ///
    /// # Panics
    ///
    /// Panics if no buffer is in flight.
    pub fn wait_for_playback(&mut self, timeout: u64) -> crate::Result<()> {
        assert!(self.in_flight, "no audio buffer is in flight");
        let mut released: *mut sys::AudioOutBuffer = core::ptr::null_mut();
        let mut count = 0;
        // SAFETY: the output pointers are writable and the guard owns the
        // in-flight buffer record.
        let res = unsafe { sys::audoutWaitPlayFinish(&mut released, &mut count, timeout) };
        crate::result::check(res)?;
        self.in_flight = false;
        Ok(())
    }

    /// Starts audio playback.
    pub fn start(&self) -> crate::Result<()> {
        let res = unsafe { sys::audoutStartAudioOut() };
        crate::result::check(res)
    }

    /// Stops audio playback.
    pub fn stop(&self) -> crate::Result<()> {
        let res = unsafe { sys::audoutStopAudioOut() };
        crate::result::check(res)
    }

    /// Returns the current audio output state.
    pub fn state(&self) -> crate::Result<AudioOutState> {
        let mut raw: sys::AudioOutState = 0;
        let res = unsafe { sys::audoutGetAudioOutState(&mut raw) };
        crate::result::check(res)?;
        Ok(AudioOutState::from_raw(raw))
    }

    /// Sets the audio output volume.
    pub fn set_volume(&self, volume: f32) -> crate::Result<()> {
        let res = unsafe { sys::audoutSetAudioOutVolume(volume) };
        crate::result::check(res)
    }

    /// Returns the audio output volume.
    pub fn volume(&self) -> crate::Result<f32> {
        let mut volume = 0.0;
        let res = unsafe { sys::audoutGetAudioOutVolume(&mut volume) };
        crate::result::check(res)?;
        Ok(volume)
    }

    /// Returns the number of queued audio output buffers.
    pub fn buffer_count(&self) -> crate::Result<u32> {
        let mut count = 0;
        let res = unsafe { sys::audoutGetAudioOutBufferCount(&mut count) };
        crate::result::check(res)?;
        Ok(count)
    }

    /// Returns the number of played samples.
    pub fn played_sample_count(&self) -> crate::Result<u64> {
        let mut count = 0;
        let res = unsafe { sys::audoutGetAudioOutPlayedSampleCount(&mut count) };
        crate::result::check(res)?;
        Ok(count)
    }

    /// Flushes queued audio output buffers and returns whether any were
    /// flushed.
    pub fn flush_buffers(&self) -> crate::Result<bool> {
        let mut flushed = false;
        let res = unsafe { sys::audoutFlushAudioOutBuffers(&mut flushed) };
        crate::result::check(res)?;
        Ok(flushed)
    }

    /// Returns the configured sample rate.
    pub fn sample_rate(&self) -> u32 {
        unsafe { sys::audoutGetSampleRate() }
    }

    /// Returns the configured channel count.
    pub fn channel_count(&self) -> u32 {
        unsafe { sys::audoutGetChannelCount() }
    }

    /// Returns the configured PCM format.
    pub fn pcm_format(&self) -> PcmFormat {
        let raw = unsafe { sys::audoutGetPcmFormat() };
        PcmFormat::from_raw(raw)
    }

    /// Returns the cached device state.
    pub fn device_state(&self) -> AudioOutState {
        let raw = unsafe { sys::audoutGetDeviceState() };
        AudioOutState::from_raw(raw)
    }
}

impl Drop for AudioOut {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open audio output session.
        unsafe {
            sys::audoutExit();
        }
        OPEN.release();
    }
}
