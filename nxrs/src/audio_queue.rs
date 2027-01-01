//! Gapless audio output from a queue of buffers.
//!
//! An [`AudioQueue`] plays [`AudioBuffer`]s one after another. It owns each
//! buffer while the system plays it and then gives it back, so you can fill it
//! again. Keep at least two buffers queued to avoid gaps.
//!
//! The queue uses the same output as [`crate::audio`] and [`crate::audout`],
//! so only one of them can be open.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::audio_queue::{AudioBuffer, AudioQueue};
//!
//! fn fill(samples: &mut [i16]) { /* write the next part of the sound */ }
//!
//! let mut queue = AudioQueue::open()?.expect("audio output is in use");
//! for _ in 0..3 {
//!     let mut buffer = AudioBuffer::new(2048);
//!     fill(buffer.samples_mut());
//!     queue.push(buffer)?;
//! }
//! queue.start()?;
//! while let Some(mut buffer) = queue.wait(u64::MAX)? {
//!     fill(buffer.samples_mut());
//!     queue.push(buffer)?;
//! }
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::audout::OPEN;
use crate::pages::PageBuf;
use alloc::boxed::Box;
use alloc::vec::Vec;
use core::mem;
use nxrs_sys as sys;

/// Sound samples for an [`AudioQueue`].
///
/// The output is 48000 Hz stereo with 16-bit samples, so the samples alternate
/// between left and right, and 96000 of them last one second.
pub struct AudioBuffer {
    pages: PageBuf,
    len: usize,
}

impl AudioBuffer {
    /// Creates a silent buffer of `len` samples, counting both channels.
    ///
    /// # Panics
    ///
    /// Panics if `len` is 0 or odd.
    pub fn new(len: usize) -> Self {
        check_len(len);
        let bytes = len.checked_mul(2).expect("the audio buffer is too large");
        Self {
            pages: PageBuf::new(bytes),
            len,
        }
    }

    /// Creates a buffer with a copy of `samples`.
    ///
    /// # Panics
    ///
    /// Panics if `samples` is empty or has an odd length.
    pub fn from_samples(samples: &[i16]) -> Self {
        let mut buffer = Self::new(samples.len());
        buffer.samples_mut().copy_from_slice(samples);
        buffer
    }

    /// Returns how many samples fit in this buffer.
    pub fn capacity(&self) -> usize {
        self.pages.len() / 2
    }

    /// Changes how many samples are played, for example for the end of a sound.
    ///
    /// # Panics
    ///
    /// Panics if `len` is 0, odd, or more than [`capacity`](Self::capacity).
    pub fn set_len(&mut self, len: usize) {
        check_len(len);
        assert!(len <= self.capacity(), "the audio buffer is too small");
        self.len = len;
    }

    /// Returns the samples.
    pub fn samples(&self) -> &[i16] {
        // SAFETY: the pages are aligned, initialized, and at least `len`
        // samples long. Every bit pattern is a valid `i16`.
        unsafe { core::slice::from_raw_parts(self.pages.as_ptr().cast(), self.len) }
    }

    /// Returns the samples for writing.
    pub fn samples_mut(&mut self) -> &mut [i16] {
        // SAFETY: as in `samples`, and `&mut self` makes the access exclusive.
        unsafe { core::slice::from_raw_parts_mut(self.pages.as_mut_ptr().cast(), self.len) }
    }
}

fn check_len(len: usize) {
    assert!(
        len != 0 && len.is_multiple_of(2),
        "an audio buffer needs the same number of left and right samples"
    );
}

/// A buffer that the system may be reading.
struct Queued {
    // The system hands back the address of this record to say which buffer it
    // has finished, so the record must not move or be freed before that.
    record: Box<sys::AudioOutBuffer>,
    buffer: AudioBuffer,
}

/// Plays buffers one after another. See the [module docs](self).
pub struct AudioQueue {
    queued: Vec<Queued>,
}

// SAFETY: the raw pointers in the records point to memory that the queue owns,
// and the audio session can be used from any thread.
unsafe impl Send for AudioQueue {}

impl AudioQueue {
    /// Opens the audio output.
    ///
    /// Returns `None` when it is already open, also through
    /// [`AudioOut`](crate::audio::AudioOut) or
    /// [`Audout`](crate::audout::Audout).
    pub fn open() -> crate::Result<Option<Self>> {
        if !OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only audio output guard.
        if let Err(err) = crate::result::check(unsafe { sys::audoutInitialize() }) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { queued: Vec::new() }))
    }

    /// Starts playing. Calls `audoutStartAudioOut`.
    pub fn start(&mut self) -> crate::Result<()> {
        // SAFETY: the audio output is open.
        crate::result::check(unsafe { sys::audoutStartAudioOut() })
    }

    /// Stops playing. Calls `audoutStopAudioOut`.
    pub fn stop(&mut self) -> crate::Result<()> {
        // SAFETY: the audio output is open.
        crate::result::check(unsafe { sys::audoutStopAudioOut() })
    }

    /// Adds `buffer` to the end of the queue.
    ///
    /// On an error, such as too many queued buffers, `buffer` is freed. Calls
    /// `audoutAppendAudioOutBuffer`.
    pub fn push(&mut self, mut buffer: AudioBuffer) -> crate::Result<()> {
        // Reserve first, so that nothing can fail once the system has the
        // buffer.
        self.queued.reserve(1);
        let mut record = Box::new(sys::AudioOutBuffer {
            next: core::ptr::null_mut(),
            buffer: buffer.pages.as_mut_ptr().cast(),
            buffer_size: buffer.pages.len() as u64,
            data_size: (buffer.len * 2) as u64,
            data_offset: 0,
        });
        // SAFETY: the record and its page-aligned samples stay in `queued`
        // until the system returns them.
        crate::result::check(unsafe { sys::audoutAppendAudioOutBuffer(&mut *record) })?;
        self.queued.push(Queued { record, buffer });
        Ok(())
    }

    /// Returns a buffer that has finished playing, or `None` if there is none.
    ///
    /// Calls `audoutGetReleasedAudioOutBuffer`.
    pub fn take_finished(&mut self) -> crate::Result<Option<AudioBuffer>> {
        let mut released = core::ptr::null_mut();
        let mut count = 0;
        // SAFETY: both outputs are writable.
        let res = unsafe { sys::audoutGetReleasedAudioOutBuffer(&mut released, &mut count) };
        crate::result::check(res)?;
        Ok(if count == 0 {
            None
        } else {
            self.remove(released)
        })
    }

    /// Waits until a buffer has finished playing and returns it.
    ///
    /// Returns `None` when `timeout_ns` nanoseconds have passed or when the
    /// queue is empty. `u64::MAX` waits forever, also if you never call
    /// [`start`](Self::start).
    ///
    /// Calls `audoutWaitPlayFinish`.
    pub fn wait(&mut self, timeout_ns: u64) -> crate::Result<Option<AudioBuffer>> {
        const TIMED_OUT: u32 = crate::Error::kernel(sys::KernelError_TimedOut);
        let start = crate::arm::system_tick();
        while !self.queued.is_empty() {
            let left = if timeout_ns == u64::MAX {
                u64::MAX
            } else {
                let elapsed = crate::arm::ticks_to_ns(crate::arm::system_tick() - start);
                timeout_ns.saturating_sub(elapsed)
            };
            let mut released = core::ptr::null_mut();
            let mut count = 0;
            // SAFETY: both outputs are writable.
            let res = unsafe { sys::audoutWaitPlayFinish(&mut released, &mut count, left) };
            if res == TIMED_OUT {
                break;
            }
            crate::result::check(res)?;
            if count != 0
                && let Some(buffer) = self.remove(released)
            {
                return Ok(Some(buffer));
            }
            // The system can signal without a finished buffer.
            if left == 0 {
                break;
            }
        }
        Ok(None)
    }

    /// Returns how many buffers are queued, including finished ones that were
    /// not taken yet.
    pub fn len(&self) -> usize {
        self.queued.len()
    }

    /// Returns whether no buffers are queued.
    pub fn is_empty(&self) -> bool {
        self.queued.is_empty()
    }

    /// Sets the volume, where 1.0 is normal. Calls `audoutSetAudioOutVolume`.
    pub fn set_volume(&mut self, volume: f32) -> crate::Result<()> {
        // SAFETY: the audio output is open.
        crate::result::check(unsafe { sys::audoutSetAudioOutVolume(volume) })
    }

    /// Returns the volume. Calls `audoutGetAudioOutVolume`.
    pub fn volume(&self) -> crate::Result<f32> {
        let mut volume = 0.0;
        // SAFETY: `volume` is writable.
        crate::result::check(unsafe { sys::audoutGetAudioOutVolume(&mut volume) })?;
        Ok(volume)
    }

    fn remove(&mut self, released: *mut sys::AudioOutBuffer) -> Option<AudioBuffer> {
        take_released(&mut self.queued, released)
    }
}

/// Takes the buffer whose record is at `released`. The pointer is only
/// compared, never followed.
fn take_released(
    queued: &mut Vec<Queued>,
    released: *const sys::AudioOutBuffer,
) -> Option<AudioBuffer> {
    let index = queued
        .iter()
        .position(|queued| core::ptr::eq(&*queued.record, released))?;
    Some(queued.remove(index).buffer)
}

impl Drop for AudioQueue {
    /// Stops playing and closes the audio output.
    fn drop(&mut self) {
        let _ = self.stop();
        while let Ok(Some(buffer)) = self.take_finished() {
            drop(buffer);
        }
        // SAFETY: this value owns the open audio output.
        unsafe { sys::audoutExit() };
        // The system never said that it is done with these, so their memory
        // must not be used for anything else.
        for queued in self.queued.drain(..) {
            mem::forget(queued);
        }
        OPEN.release();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    fn queued(sample: i16) -> Queued {
        Queued {
            // SAFETY: zero is a valid value for this plain struct.
            record: Box::new(unsafe { mem::zeroed() }),
            buffer: AudioBuffer::from_samples(&[sample, sample]),
        }
    }

    #[test]
    fn buffer_length() {
        let mut buffer = AudioBuffer::new(1000);
        assert_eq!(buffer.samples().len(), 1000);
        assert_eq!(buffer.capacity(), 2048);
        buffer.set_len(2048);
        buffer.samples_mut()[2047] = 7;
        assert_eq!(buffer.samples()[2047], 7);
    }

    #[test]
    #[should_panic(expected = "too small")]
    fn length_over_capacity() {
        AudioBuffer::new(2).set_len(2050);
    }

    #[test]
    fn finished_buffers_are_matched_by_record() {
        let mut list = vec![queued(1), queued(2), queued(3)];
        let second: *const _ = &*list[1].record;
        assert_eq!(take_released(&mut list, second).unwrap().samples(), [2, 2]);
        assert!(take_released(&mut list, core::ptr::null()).is_none());
        assert_eq!(list.len(), 2);
    }
}
