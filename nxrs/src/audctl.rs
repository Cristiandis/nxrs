//! Audio control service wrappers from `switch/services/audctl.h`.
//!
//! [`Audctl`] is an exclusive guard for the global `audctl` service.
//! Events that the service hands out are returned as owned
//! [`Event`](crate::sync::Event) values.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::audctl::Audctl;
//!
//! let audctl = Audctl::open()?.expect("audctl already open");
//! let volume = audctl.target_volume(nxrs_sys::AudioTarget_AudioTarget_Speaker)?;
//! # let _ = volume;
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

/// An exclusive guard for the global `audctl` service.
pub struct Audctl {
    _private: (),
}

impl Audctl {
    /// Initializes the `audctl` service.
    ///
    /// Returns `None` when another [`Audctl`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only `audctl` guard.
        let res = unsafe { sys::audctlInitialize() };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Gets the target volume.
    pub fn target_volume(&self, target: sys::AudioTarget) -> crate::Result<i32> {
        let mut out: i32 = 0;
        let res = unsafe { sys::audctlGetTargetVolume(&mut out, target) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Sets the target volume.
    pub fn set_target_volume(&self, target: sys::AudioTarget, volume: i32) -> crate::Result<()> {
        let res = unsafe { sys::audctlSetTargetVolume(target, volume) };
        crate::result::check(res)
    }

    /// Gets the minimum target volume.
    pub fn target_volume_min(&self) -> crate::Result<i32> {
        let mut out: i32 = 0;
        let res = unsafe { sys::audctlGetTargetVolumeMin(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the maximum target volume.
    pub fn target_volume_max(&self) -> crate::Result<i32> {
        let mut out: i32 = 0;
        let res = unsafe { sys::audctlGetTargetVolumeMax(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns whether `target` is muted.
    pub fn is_target_mute(&self, target: sys::AudioTarget) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::audctlIsTargetMute(&mut out, target) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Sets the mute state for `target`.
    pub fn set_target_mute(&self, target: sys::AudioTarget, mute: bool) -> crate::Result<()> {
        let res = unsafe { sys::audctlSetTargetMute(target, mute) };
        crate::result::check(res)
    }

    /// Returns whether `target` is connected.
    pub fn is_target_connected(&self, target: sys::AudioTarget) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::audctlIsTargetConnected(&mut out, target) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Sets the default target with fade times in nanoseconds.
    pub fn set_default_target(
        &self,
        target: sys::AudioTarget,
        fade_in_ns: u64,
        fade_out_ns: u64,
    ) -> crate::Result<()> {
        let res = unsafe { sys::audctlSetDefaultTarget(target, fade_in_ns, fade_out_ns) };
        crate::result::check(res)
    }

    /// Gets the default target.
    pub fn default_target(&self) -> crate::Result<sys::AudioTarget> {
        let mut out: sys::AudioTarget = 0;
        let res = unsafe { sys::audctlGetDefaultTarget(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the audio output mode for `target`.
    pub fn audio_output_mode(
        &self,
        target: sys::AudioTarget,
    ) -> crate::Result<sys::AudioOutputMode> {
        let mut out: sys::AudioOutputMode = 0;
        let res = unsafe { sys::audctlGetAudioOutputMode(&mut out, target) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Sets the audio output mode for `target`.
    pub fn set_audio_output_mode(
        &self,
        target: sys::AudioTarget,
        mode: sys::AudioOutputMode,
    ) -> crate::Result<()> {
        let res = unsafe { sys::audctlSetAudioOutputMode(target, mode) };
        crate::result::check(res)
    }

    /// Sets the force mute policy.
    pub fn set_force_mute_policy(&self, policy: sys::AudioForceMutePolicy) -> crate::Result<()> {
        let res = unsafe { sys::audctlSetForceMutePolicy(policy) };
        crate::result::check(res)
    }

    /// Gets the force mute policy.
    pub fn force_mute_policy(&self) -> crate::Result<sys::AudioForceMutePolicy> {
        let mut out: sys::AudioForceMutePolicy = 0;
        let res = unsafe { sys::audctlGetForceMutePolicy(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the output mode setting for `target`.
    pub fn output_mode_setting(
        &self,
        target: sys::AudioTarget,
    ) -> crate::Result<sys::AudioOutputMode> {
        let mut out: sys::AudioOutputMode = 0;
        let res = unsafe { sys::audctlGetOutputModeSetting(&mut out, target) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Sets the output mode setting for `target`.
    pub fn set_output_mode_setting(
        &self,
        target: sys::AudioTarget,
        mode: sys::AudioOutputMode,
    ) -> crate::Result<()> {
        let res = unsafe { sys::audctlSetOutputModeSetting(target, mode) };
        crate::result::check(res)
    }

    /// Sets the output target.
    pub fn set_output_target(&self, target: sys::AudioTarget) -> crate::Result<()> {
        let res = unsafe { sys::audctlSetOutputTarget(target) };
        crate::result::check(res)
    }

    /// Forces the input target to be enabled or disabled.
    pub fn set_input_target_force_enabled(&self, enable: bool) -> crate::Result<()> {
        let res = unsafe { sys::audctlSetInputTargetForceEnabled(enable) };
        crate::result::check(res)
    }

    /// Sets the headphone output level mode.
    pub fn set_headphone_output_level_mode(
        &self,
        mode: sys::AudioHeadphoneOutputLevelMode,
    ) -> crate::Result<()> {
        let res = unsafe { sys::audctlSetHeadphoneOutputLevelMode(mode) };
        crate::result::check(res)
    }

    /// Gets the headphone output level mode.
    pub fn headphone_output_level_mode(&self) -> crate::Result<sys::AudioHeadphoneOutputLevelMode> {
        let mut out: sys::AudioHeadphoneOutputLevelMode = 0;
        let res = unsafe { sys::audctlGetHeadphoneOutputLevelMode(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the audio output target for play reports.
    pub fn audio_output_target_for_play_report(&self) -> crate::Result<sys::AudioTarget> {
        let mut out: sys::AudioTarget = 0;
        let res = unsafe { sys::audctlGetAudioOutputTargetForPlayReport(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Notifies that a headphone volume warning was displayed.
    pub fn notify_headphone_volume_warning_displayed_event(&self) -> crate::Result<()> {
        let res = unsafe { sys::audctlNotifyHeadphoneVolumeWarningDisplayedEvent() };
        crate::result::check(res)
    }

    /// Sets the system output master volume.
    pub fn set_system_output_master_volume(&self, volume: f32) -> crate::Result<()> {
        let res = unsafe { sys::audctlSetSystemOutputMasterVolume(volume) };
        crate::result::check(res)
    }

    /// Gets the system output master volume.
    pub fn system_output_master_volume(&self) -> crate::Result<f32> {
        let mut out: f32 = 0.0;
        let res = unsafe { sys::audctlGetSystemOutputMasterVolume(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the active output target.
    pub fn active_output_target(&self) -> crate::Result<sys::AudioTarget> {
        let mut out: sys::AudioTarget = 0;
        let res = unsafe { sys::audctlGetActiveOutputTarget(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }
}

impl Drop for Audctl {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `audctl` service.
        unsafe {
            sys::audctlExit();
        }
        OPEN.release();
    }
}

impl Audctl {
    /// Calls libnx's `audctlAcquireAudioOutputDeviceUpdateEventForPlayReport`, which libnx
    /// does not document.
    pub fn acquire_audio_output_device_update_event_for_play_report(
        &self,
    ) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut event_out: sys::Event = unsafe { core::mem::zeroed() };
        let res =
            unsafe { sys::audctlAcquireAudioOutputDeviceUpdateEventForPlayReport(&mut event_out) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(event_out) })
    }

    /// Calls libnx's `audctlAcquireAudioVolumeUpdateEventForPlayReport`, which libnx does not
    /// document.
    pub fn acquire_audio_volume_update_event_for_play_report(
        &self,
    ) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut event_out: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::audctlAcquireAudioVolumeUpdateEventForPlayReport(&mut event_out) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(event_out) })
    }

    /// Gets the service session.
    ///
    /// Calls `audctlGetServiceSession`.
    pub fn service_session(&self) -> *mut sys::Service {
        unsafe { sys::audctlGetServiceSession() }
    }
}
