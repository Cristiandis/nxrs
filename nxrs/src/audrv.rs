//! Audio renderer driver wrapper from `switch/audio/driver.h`.
//!
//! [`AudioDriver`] owns a libnx `AudioDriver` created with `audrvCreate` and
//! closed with `audrvClose` in `Drop`. Voice, mix and sink ids are checked
//! against the renderer config before each call.
//!
//! The buffer-owning functions stay in `nxrs_sys`: `audrvMemPoolAdd`,
//! `audrvMemPoolAttach`, `audrvMemPoolDetach`, `audrvMemPoolRemove`,
//! `audrvVoiceAddWaveBuf` and `audrvVoiceSetExtraParams` keep caller pointers
//! until later updates or until close, so a safe wrapper must also own the
//! buffers.

use core::ffi::CStr;
use core::mem;
use nxrs_sys as sys;

/// An open audio renderer driver.
pub struct AudioDriver {
    raw: sys::AudioDriver,
    config: sys::AudioRendererConfig,
}

impl AudioDriver {
    /// Creates an audio renderer driver from `config`.
    ///
    /// Calls `audrvCreate`. `Drop` calls `audrvClose`.
    pub fn new(
        config: &sys::AudioRendererConfig,
        num_final_mix_channels: i32,
    ) -> crate::Result<Self> {
        let mut raw: sys::AudioDriver = unsafe { mem::zeroed() };
        let res = unsafe { sys::audrvCreate(&mut raw, config, num_final_mix_channels) };
        crate::result::check(res)?;
        Ok(Self {
            raw,
            config: *config,
        })
    }

    fn check_voice(&self, id: i32) {
        assert!(
            id >= 0 && id < self.config.num_voices,
            "voice id out of range"
        );
    }

    fn check_mix(&self, id: i32) {
        assert!(
            id >= 0 && id < self.config.num_mix_objs,
            "mix id out of range"
        );
    }

    fn check_sink(&self, id: i32) {
        assert!(
            id >= 0 && id < self.config.num_sinks,
            "sink id out of range"
        );
    }

    /// Updates the audio renderer. Calls `audrvUpdate`.
    pub fn update(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::audrvUpdate(&mut self.raw) };
        crate::result::check(res)
    }

    /// Adds a device sink with `device_name` and channel ids.
    ///
    /// Calls `audrvDeviceSinkAdd` and returns the sink id.
    ///
    /// # Panics
    ///
    /// Panics if `channel_ids` is empty or longer than 6 entries.
    pub fn device_sink_add(
        &mut self,
        device_name: &CStr,
        channel_ids: &[u8],
    ) -> crate::Result<i32> {
        assert!(
            !channel_ids.is_empty() && channel_ids.len() <= 6,
            "invalid channel count"
        );
        // `channel_ids` is readable for its length.
        let id = unsafe {
            sys::audrvDeviceSinkAdd(
                &mut self.raw,
                device_name.as_ptr(),
                channel_ids.len() as i32,
                channel_ids.as_ptr(),
            )
        };
        if id < 0 {
            return Err(crate::Error::from_raw(id as u32).unwrap());
        }
        assert!(id < self.config.num_sinks, "sink id out of range");
        Ok(id)
    }

    /// Removes a sink. Calls `audrvSinkRemove`.
    pub fn sink_remove(&mut self, id: i32) {
        self.check_sink(id);
        unsafe { sys::audrvSinkRemove(&mut self.raw, id) }
    }

    /// Adds a mix and returns its id. Calls `audrvMixAdd`.
    pub fn mix_add(&mut self, sample_rate: i32, num_channels: i32) -> crate::Result<i32> {
        // values.
        let id = unsafe { sys::audrvMixAdd(&mut self.raw, sample_rate, num_channels) };
        if id < 0 {
            return Err(crate::Error::from_raw(id as u32).unwrap());
        }
        assert!(id < self.config.num_mix_objs, "mix id out of range");
        Ok(id)
    }

    /// Removes a mix. Calls `audrvMixRemove`.
    pub fn mix_remove(&mut self, id: i32) {
        self.check_mix(id);
        unsafe { sys::audrvMixRemove(&mut self.raw, id) }
    }

    /// Sets the destination mix of a mix. Calls libnx's `audrvMixSetDestinationMix`.
    pub fn mix_set_destination_mix(&mut self, id: i32, mix_id: i32) {
        self.check_mix(id);
        unsafe {
            sys::nxrs_inline_audrvMixSetDestinationMix(&mut self.raw, id, mix_id);
        }
    }

    /// Sets a mix factor. Calls libnx's `audrvMixSetMixFactor`.
    ///
    /// # Panics
    ///
    /// Panics if a channel index is 24 or more.
    pub fn mix_set_mix_factor(
        &mut self,
        id: i32,
        factor: f32,
        src_channel_id: i32,
        dest_channel_id: i32,
    ) {
        self.check_mix(id);
        assert!((0..24).contains(&src_channel_id), "source channel out of range");
        assert!((0..24).contains(&dest_channel_id), "destination channel out of range");
        unsafe {
            sys::nxrs_inline_audrvMixSetMixFactor(
                &mut self.raw,
                id,
                factor,
                src_channel_id,
                dest_channel_id,
            );
        }
    }

    /// Sets the volume of a mix. Calls libnx's `audrvMixSetVolume`.
    pub fn mix_set_volume(&mut self, id: i32, volume: f32) {
        self.check_mix(id);
        unsafe {
            sys::nxrs_inline_audrvMixSetVolume(&mut self.raw, id, volume);
        }
    }

    /// Initializes a voice. Calls `audrvVoiceInit`.
    ///
    /// # Panics
    ///
    /// Panics if `num_channels` is outside the range 1 to 6.
    pub fn voice_init(
        &mut self,
        id: i32,
        num_channels: i32,
        format: sys::PcmFormat,
        sample_rate: i32,
    ) -> bool {
        self.check_voice(id);
        assert!((1..=6).contains(&num_channels), "invalid channel count");
        unsafe { sys::audrvVoiceInit(&mut self.raw, id, num_channels, format, sample_rate) }
    }

    /// Drops a voice. Calls `audrvVoiceDrop`.
    pub fn voice_drop(&mut self, id: i32) {
        self.check_voice(id);
        unsafe { sys::audrvVoiceDrop(&mut self.raw, id) }
    }

    /// Stops a voice. Calls `audrvVoiceStop`.
    pub fn voice_stop(&mut self, id: i32) {
        self.check_voice(id);
        unsafe { sys::audrvVoiceStop(&mut self.raw, id) }
    }

    /// Returns `true` when a voice is paused. Calls `audrvVoiceIsPaused`.
    pub fn voice_is_paused(&mut self, id: i32) -> bool {
        self.check_voice(id);
        unsafe { sys::audrvVoiceIsPaused(&mut self.raw, id) }
    }

    /// Returns `true` when a voice is playing. Calls `audrvVoiceIsPlaying`.
    pub fn voice_is_playing(&mut self, id: i32) -> bool {
        self.check_voice(id);
        unsafe { sys::audrvVoiceIsPlaying(&mut self.raw, id) }
    }

    /// Returns the wave buffer sequence of a voice. Calls
    /// `audrvVoiceGetWaveBufSeq`.
    pub fn voice_get_wave_buf_seq(&mut self, id: i32) -> u32 {
        self.check_voice(id);
        unsafe { sys::audrvVoiceGetWaveBufSeq(&mut self.raw, id) }
    }

    /// Returns the played sample count of a voice. Calls
    /// `audrvVoiceGetPlayedSampleCount`.
    pub fn voice_get_played_sample_count(&mut self, id: i32) -> u32 {
        self.check_voice(id);
        unsafe { sys::audrvVoiceGetPlayedSampleCount(&mut self.raw, id) }
    }

    /// Returns the voice drop count. Calls `audrvVoiceGetVoiceDropsCount`.
    pub fn voice_get_voice_drops_count(&mut self, id: i32) -> u32 {
        self.check_voice(id);
        unsafe { sys::audrvVoiceGetVoiceDropsCount(&mut self.raw, id) }
    }

    /// Sets a biquad filter of a voice. Calls `audrvVoiceSetBiquadFilter`.
    ///
    /// # Panics
    ///
    /// Panics if `biquad_id` is 2 or more.
    #[allow(clippy::too_many_arguments)]
    pub fn voice_set_biquad_filter(
        &mut self,
        id: i32,
        biquad_id: i32,
        a0: f32,
        a1: f32,
        a2: f32,
        b0: f32,
        b1: f32,
        b2: f32,
    ) {
        self.check_voice(id);
        assert!((0..2).contains(&biquad_id), "biquad id out of range");
        unsafe {
            sys::audrvVoiceSetBiquadFilter(&mut self.raw, id, biquad_id, a0, a1, a2, b0, b1, b2);
        }
    }

    /// Clears a biquad filter of a voice. Calls libnx's `audrvVoiceClearBiquadFilter`.
    ///
    /// # Panics
    ///
    /// Panics if `biquad_id` is 2 or more.
    pub fn voice_clear_biquad_filter(&mut self, id: i32, biquad_id: i32) {
        self.check_voice(id);
        assert!((0..2).contains(&biquad_id), "biquad id out of range");
        unsafe {
            sys::nxrs_inline_audrvVoiceClearBiquadFilter(&mut self.raw, id, biquad_id);
        }
    }

    /// Sets the destination mix of a voice. Calls libnx's `audrvVoiceSetDestinationMix`.
    pub fn voice_set_destination_mix(&mut self, id: i32, mix_id: i32) {
        self.check_voice(id);
        unsafe {
            sys::nxrs_inline_audrvVoiceSetDestinationMix(&mut self.raw, id, mix_id);
        }
    }

    /// Sets a voice mix factor. Calls libnx's `audrvVoiceSetMixFactor`.
    ///
    /// # Panics
    ///
    /// Panics if `src_channel_id` is 6 or more or `dest_channel_id` is 24 or
    /// more.
    pub fn voice_set_mix_factor(
        &mut self,
        id: i32,
        factor: f32,
        src_channel_id: i32,
        dest_channel_id: i32,
    ) {
        self.check_voice(id);
        assert!((0..6).contains(&src_channel_id), "source channel out of range");
        assert!((0..24).contains(&dest_channel_id), "destination channel out of range");
        unsafe {
            sys::nxrs_inline_audrvVoiceSetMixFactor(
                &mut self.raw,
                id,
                factor,
                src_channel_id,
                dest_channel_id,
            );
        }
    }

    /// Pauses or resumes a voice. Calls libnx's `audrvVoiceSetPaused`.
    pub fn voice_set_paused(&mut self, id: i32, paused: bool) {
        self.check_voice(id);
        unsafe {
            sys::nxrs_inline_audrvVoiceSetPaused(&mut self.raw, id, paused);
        }
    }

    /// Sets the pitch of a voice. Calls libnx's `audrvVoiceSetPitch`.
    pub fn voice_set_pitch(&mut self, id: i32, pitch: f32) {
        self.check_voice(id);
        unsafe {
            sys::nxrs_inline_audrvVoiceSetPitch(&mut self.raw, id, pitch);
        }
    }

    /// Sets the priority of a voice. Calls libnx's `audrvVoiceSetPriority`.
    pub fn voice_set_priority(&mut self, id: i32, priority: i32) {
        self.check_voice(id);
        unsafe {
            sys::nxrs_inline_audrvVoiceSetPriority(&mut self.raw, id, priority);
        }
    }

    /// Sets the volume of a voice. Calls libnx's `audrvVoiceSetVolume`.
    pub fn voice_set_volume(&mut self, id: i32, volume: f32) {
        self.check_voice(id);
        unsafe {
            sys::nxrs_inline_audrvVoiceSetVolume(&mut self.raw, id, volume);
        }
    }

    /// Starts a voice. Calls libnx's `audrvVoiceStart`.
    pub fn voice_start(&mut self, id: i32) {
        self.check_voice(id);
        unsafe {
            sys::nxrs_inline_audrvVoiceStart(&mut self.raw, id);
        }
    }
}

impl Drop for AudioDriver {
    fn drop(&mut self) {
        unsafe { sys::audrvClose(&mut self.raw) }
    }
}
