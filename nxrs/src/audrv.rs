//! Audio renderer driver wrapper from `switch/audio/driver.h`.
//!
//! [`AudioDriver`] owns a libnx `AudioDriver` created with `audrvCreate` and
//! closed with `audrvClose` in `Drop`. Voice, mix and sink ids are checked
//! against the renderer config before each call.
//!
//! # Playing sound
//!
//! Playback needs the `alloc` feature. Sound data lives in a memory pool that
//! the driver owns, and a voice plays ranges of it:
//!
//! ```rust,ignore
//! use nxrs::audrv::{AudioDriver, WaveBuffer};
//! use nxrs::pages::PageBuf;
//! use nxrs_sys as sys;
//!
//! // `config` is the same value that opened `nxrs::audren::Audren`.
//! let mut driver = AudioDriver::new(&config, 2)?;
//! let pool = driver.add_mem_pool(PageBuf::new(0x10000))?;
//! driver.device_sink_add(c"MainAudioOut", &[0, 1])?;
//! driver.update()?;
//!
//! let samples = [0i16; 2 * 480]; // 10 ms of stereo silence
//! driver.write_pcm16(pool, 0, &samples);
//! driver.voice_init(0, 2, sys::PcmFormat_PcmFormat_Int16, 48_000);
//! driver.voice_set_destination_mix(0, 0);
//! driver.voice_set_mix_factor(0, 1.0, 0, 0);
//! driver.voice_set_mix_factor(0, 1.0, 1, 1);
//! driver.voice_add_wave_buf(0, WaveBuffer::pcm16(pool, 0, 480, 2));
//! driver.voice_start(0);
//! // Call `driver.update()` once per audio frame from here on.
//! # Ok::<(), nxrs::Error>(())
//! ```

#[cfg(feature = "alloc")]
use crate::alloc;
use core::ffi::CStr;
use core::mem;
use nxrs_sys as sys;

/// Alignment that the audio renderer needs for sound data.
#[cfg(feature = "alloc")]
const WAVE_ALIGN: usize = 64;

/// A memory pool added with [`AudioDriver::add_mem_pool`].
#[cfg(feature = "alloc")]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct MemPool(usize);

/// A range of a [`MemPool`] to play with
/// [`AudioDriver::voice_add_wave_buf`].
#[cfg(feature = "alloc")]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct WaveBuffer {
    /// The pool that holds the sound data.
    pub pool: MemPool,
    /// Where the data starts, in bytes. Must be a multiple of 64.
    pub offset: usize,
    /// How long the data is, in bytes.
    pub len: usize,
    /// The first sample frame to play.
    pub start_sample: i32,
    /// The sample frame to stop at.
    pub end_sample: i32,
    /// Plays the range again and again until the voice stops.
    pub looping: bool,
}

#[cfg(feature = "alloc")]
impl WaveBuffer {
    /// Describes `frames` sample frames of interleaved 16-bit sound.
    ///
    /// # Panics
    ///
    /// Panics if the sizes overflow.
    pub fn pcm16(pool: MemPool, offset: usize, frames: usize, channels: usize) -> Self {
        Self {
            pool,
            offset,
            len: frames
                .checked_mul(channels)
                .and_then(|samples| samples.checked_mul(2))
                .expect("the wave buffer is too large"),
            start_sample: 0,
            end_sample: i32::try_from(frames).expect("the wave buffer is too large"),
            looping: false,
        }
    }
}

/// An open audio renderer driver.
pub struct AudioDriver {
    raw: sys::AudioDriver,
    config: sys::AudioRendererConfig,
    #[cfg(feature = "alloc")]
    pools: alloc::vec::Vec<&'static mut [u8]>,
    // libnx links these into its voice queues. They are reused once they are
    // done and freed after `audrvClose`.
    #[cfg(feature = "alloc")]
    wave_bufs: alloc::vec::Vec<*mut sys::AudioDriverWaveBuf>,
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
            #[cfg(feature = "alloc")]
            pools: alloc::vec::Vec::new(),
            #[cfg(feature = "alloc")]
            wave_bufs: alloc::vec::Vec::new(),
        })
    }

    /// Adds memory for sound data and makes it visible to the audio renderer.
    ///
    /// The audio hardware can read the memory at any time, so the driver
    /// keeps it for the rest of the program. Call [`update`](Self::update)
    /// before playing from a new pool.
    ///
    /// Fails with an out-of-memory error when the renderer config has no room
    /// for more pools.
    #[cfg(feature = "alloc")]
    pub fn add_mem_pool(&mut self, memory: crate::pages::PageBuf) -> crate::Result<MemPool> {
        // SAFETY: the buffer is page-aligned and valid for its length.
        let id = unsafe {
            sys::audrvMemPoolAdd(
                &mut self.raw,
                memory.as_ptr().cast_mut().cast(),
                memory.len(),
            )
        };
        if id < 0 {
            return Err(out_of_slots());
        }
        let memory = memory.leak();
        flush(memory);
        self.pools.push(memory);
        // SAFETY: `id` was just returned by `audrvMemPoolAdd`.
        let attached = unsafe { sys::audrvMemPoolAttach(&mut self.raw, id) };
        debug_assert!(attached, "a new memory pool can always be attached");
        Ok(MemPool(self.pools.len() - 1))
    }

    /// Returns the size of a memory pool in bytes.
    #[cfg(feature = "alloc")]
    pub fn mem_pool_len(&self, pool: MemPool) -> usize {
        self.pool(pool).len()
    }

    #[cfg(feature = "alloc")]
    fn pool(&self, pool: MemPool) -> &[u8] {
        self.pools
            .get(pool.0)
            .expect("the memory pool belongs to another driver")
    }

    /// Copies sound data into a memory pool.
    ///
    /// Writing to a range that is playing is audible but otherwise harmless.
    ///
    /// # Panics
    ///
    /// Panics if the data does not fit in the pool at `offset`.
    #[cfg(feature = "alloc")]
    pub fn write_mem_pool(&mut self, pool: MemPool, offset: usize, data: &[u8]) {
        let pool = self
            .pools
            .get_mut(pool.0)
            .expect("the memory pool belongs to another driver");
        let target = offset
            .checked_add(data.len())
            .and_then(|end| pool.get_mut(offset..end))
            .expect("the data does not fit in the memory pool");
        target.copy_from_slice(data);
        flush(target);
    }

    /// Copies 16-bit samples into a memory pool at a byte offset.
    ///
    /// # Panics
    ///
    /// Panics if the samples do not fit in the pool at `offset`.
    #[cfg(feature = "alloc")]
    pub fn write_pcm16(&mut self, pool: MemPool, offset: usize, samples: &[i16]) {
        // SAFETY: every `i16` is two initialized bytes.
        let bytes = unsafe {
            core::slice::from_raw_parts(samples.as_ptr().cast(), mem::size_of_val(samples))
        };
        self.write_mem_pool(pool, offset, bytes);
    }

    /// Adds sound data to the end of a voice's queue.
    ///
    /// Call this after [`voice_init`](Self::voice_init). Returns `false` if
    /// libnx rejects the buffer.
    ///
    /// # Panics
    ///
    /// Panics if the range is outside the pool, is empty, does not start at a
    /// multiple of 64, or has sample positions out of order.
    #[cfg(feature = "alloc")]
    pub fn voice_add_wave_buf(&mut self, id: i32, wave: WaveBuffer) -> bool {
        self.check_voice(id);
        assert!(wave.len > 0, "the wave buffer is empty");
        assert!(
            wave.offset % WAVE_ALIGN == 0,
            "the offset must be a multiple of 64"
        );
        assert!(
            0 <= wave.start_sample && wave.start_sample < wave.end_sample,
            "invalid sample range"
        );
        let data = wave
            .offset
            .checked_add(wave.len)
            .and_then(|end| self.pool(wave.pool).get(wave.offset..end))
            .expect("the wave buffer is outside its memory pool")
            .as_ptr();
        // SAFETY: zero is a valid `AudioDriverWaveBuf` in the free state.
        let mut raw: sys::AudioDriverWaveBuf = unsafe { mem::zeroed() };
        raw.__bindgen_anon_1.data_raw = data.cast();
        raw.size = wave.len as u64;
        raw.start_sample_offset = wave.start_sample;
        raw.end_sample_offset = wave.end_sample;
        raw.is_looping = wave.looping;

        let done = self.wave_bufs.iter().copied().find(|&ptr| {
            // SAFETY: the pointers stay valid until this driver is dropped.
            let state = unsafe { (*ptr).state() };
            state == sys::AudioDriverWaveBufState_AudioDriverWaveBufState_Free
                || state == sys::AudioDriverWaveBufState_AudioDriverWaveBufState_Done
        });
        let slot = done.unwrap_or_else(|| {
            let ptr = alloc::boxed::Box::into_raw(alloc::boxed::Box::new(raw));
            self.wave_bufs.push(ptr);
            ptr
        });
        // SAFETY: libnx has unlinked `slot`, because it is new, free or done.
        // It stays allocated until after `audrvClose`, and the sound data
        // stays in a pool that is never freed.
        unsafe {
            slot.write(raw);
            sys::audrvVoiceAddWaveBuf(&mut self.raw, id, slot)
        }
    }

    /// Returns how many wave buffers are waiting or playing on all voices.
    ///
    /// Call [`update`](Self::update) first to refresh the value.
    #[cfg(feature = "alloc")]
    pub fn queued_wave_bufs(&self) -> usize {
        self.wave_bufs
            .iter()
            .filter(|&&ptr| {
                // SAFETY: the pointers stay valid until this driver is dropped.
                let state = unsafe { (*ptr).state() };
                state != sys::AudioDriverWaveBufState_AudioDriverWaveBufState_Free
                    && state != sys::AudioDriverWaveBufState_AudioDriverWaveBufState_Done
            })
            .count()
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
        let id = unsafe {
            sys::audrvDeviceSinkAdd(
                &mut self.raw,
                device_name.as_ptr(),
                channel_ids.len() as i32,
                channel_ids.as_ptr(),
            )
        };
        if id < 0 {
            return Err(out_of_slots());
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
        let id = unsafe { sys::audrvMixAdd(&mut self.raw, sample_rate, num_channels) };
        if id < 0 {
            return Err(out_of_slots());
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
        assert!(
            (0..24).contains(&src_channel_id),
            "source channel out of range"
        );
        assert!(
            (0..24).contains(&dest_channel_id),
            "destination channel out of range"
        );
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
        assert!(
            (0..6).contains(&src_channel_id),
            "source channel out of range"
        );
        assert!(
            (0..24).contains(&dest_channel_id),
            "destination channel out of range"
        );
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
        // SAFETY: the driver is open and not used after this.
        unsafe { sys::audrvClose(&mut self.raw) }
        #[cfg(feature = "alloc")]
        for ptr in self.wave_bufs.drain(..) {
            // SAFETY: `ptr` came from `Box::into_raw`, and libnx has freed the
            // voice queues that linked to it.
            drop(unsafe { alloc::boxed::Box::from_raw(ptr) });
        }
    }
}

/// libnx reports a full table as `-1`, which is not a result code.
fn out_of_slots() -> crate::Error {
    const LIBNX_MODULE: u32 = 345;
    crate::Error::from_raw(LIBNX_MODULE | (sys::LibnxError_OutOfMemory << 9))
        .expect("the code is not zero")
}

/// Writes cached bytes to memory, where the audio hardware reads them.
#[cfg(feature = "alloc")]
fn flush(data: &[u8]) {
    // SAFETY: the range is readable, and cleaning it does not change it.
    unsafe { sys::armDCacheFlush(data.as_ptr().cast_mut().cast(), data.len()) }
}
