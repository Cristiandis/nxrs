//! Audio service wrappers from `switch/services/aud.h`.
//!
//! [`Auda`] is an exclusive guard for `aud:a`. [`Audd`] is an exclusive
//! guard for `aud:d`.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::aud::Auda;
//!
//! let auda = Auda::open()?.expect("aud:a already open");
//! let volume = auda.output_process_master_volume(1)?;
//! # let _ = volume;
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use nxrs_sys as sys;

static AUDA_OPEN: Guard = Guard::new();
static AUDD_OPEN: Guard = Guard::new();

/// An exclusive guard for the global `aud:a` service.
pub struct Auda {
    _private: (),
}

impl Auda {
    /// Initializes the `aud:a` service.
    ///
    /// Returns `None` when another [`Auda`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !AUDA_OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only `aud:a` guard.
        let res = unsafe { sys::audaInitialize() };
        if let Err(err) = crate::result::check(res) {
            AUDA_OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Requests audio suspend for `pid`.
    pub fn request_suspend_audio(&self, pid: u64, delay: u64) -> crate::Result<()> {
        let res = unsafe { sys::audaRequestSuspendAudio(pid, delay) };
        crate::result::check(res)
    }

    /// Requests audio resume for `pid`.
    pub fn request_resume_audio(&self, pid: u64, delay: u64) -> crate::Result<()> {
        let res = unsafe { sys::audaRequestResumeAudio(pid, delay) };
        crate::result::check(res)
    }

    /// Gets the audio output process master volume.
    pub fn output_process_master_volume(&self, pid: u64) -> crate::Result<f32> {
        let mut out: f32 = 0.0;
        let res = unsafe { sys::audaGetAudioOutputProcessMasterVolume(pid, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Sets the audio output process master volume.
    pub fn set_output_process_master_volume(
        &self,
        pid: u64,
        delay: u64,
        volume: f32,
    ) -> crate::Result<()> {
        let res = unsafe { sys::audaSetAudioOutputProcessMasterVolume(pid, delay, volume) };
        crate::result::check(res)
    }

    /// Gets the audio input process master volume.
    pub fn input_process_master_volume(&self, pid: u64) -> crate::Result<f32> {
        let mut out: f32 = 0.0;
        let res = unsafe { sys::audaGetAudioInputProcessMasterVolume(pid, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Sets the audio input process master volume.
    pub fn set_input_process_master_volume(
        &self,
        pid: u64,
        delay: u64,
        volume: f32,
    ) -> crate::Result<()> {
        let res = unsafe { sys::audaSetAudioInputProcessMasterVolume(pid, delay, volume) };
        crate::result::check(res)
    }

    /// Gets the audio output process record volume.
    pub fn output_process_record_volume(&self, pid: u64) -> crate::Result<f32> {
        let mut out: f32 = 0.0;
        let res = unsafe { sys::audaGetAudioOutputProcessRecordVolume(pid, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Sets the audio output process record volume.
    pub fn set_output_process_record_volume(
        &self,
        pid: u64,
        delay: u64,
        volume: f32,
    ) -> crate::Result<()> {
        let res = unsafe { sys::audaSetAudioOutputProcessRecordVolume(pid, delay, volume) };
        crate::result::check(res)
    }
}

impl Drop for Auda {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `aud:a` service.
        unsafe {
            sys::audaExit();
        }
        AUDA_OPEN.release();
    }
}

/// An exclusive guard for the global `aud:d` service.
pub struct Audd {
    _private: (),
}

impl Audd {
    /// Initializes the `aud:d` service.
    ///
    /// Returns `None` when another [`Audd`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !AUDD_OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only `aud:d` guard.
        let res = unsafe { sys::auddInitialize() };
        if let Err(err) = crate::result::check(res) {
            AUDD_OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Requests audio suspend for `pid` in debug mode.
    pub fn request_suspend_audio_for_debug(&self, pid: u64, delay: u64) -> crate::Result<()> {
        let res = unsafe { sys::auddRequestSuspendAudioForDebug(pid, delay) };
        crate::result::check(res)
    }

    /// Requests audio resume for `pid` in debug mode.
    pub fn request_resume_audio_for_debug(&self, pid: u64, delay: u64) -> crate::Result<()> {
        let res = unsafe { sys::auddRequestResumeAudioForDebug(pid, delay) };
        crate::result::check(res)
    }
}

impl Drop for Audd {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `aud:d` service.
        unsafe {
            sys::auddExit();
        }
        AUDD_OPEN.release();
    }
}

impl Auda {
    /// Gets the Service for aud:a.
    ///
    /// Calls `audaGetServiceSession`.
    pub fn service_session(&self) -> *mut sys::Service {
        unsafe { sys::audaGetServiceSession() }
    }
}

impl Audd {
    /// Gets the Service for aud:d.
    ///
    /// Calls `auddGetServiceSession`.
    pub fn service_session(&self) -> *mut sys::Service {
        unsafe { sys::auddGetServiceSession() }
    }
}
