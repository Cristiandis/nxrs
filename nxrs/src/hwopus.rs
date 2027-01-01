//! Opus audio decoding in hardware (`hwopus`).
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::hwopus::Decoder;
//!
//! # let packet: &[u8] = &[];
//! let mut decoder = Decoder::new(48_000, 2)?;
//! // The longest packet is 120 ms, which is 5760 samples per channel.
//! let mut pcm = [0i16; 5760 * 2];
//! let samples = decoder.decode(packet, &mut pcm)?;
//! let audio = &pcm[..samples * 2];
//! # let _ = audio;
//! # Ok::<(), nxrs::Error>(())
//! ```

use alloc::vec::Vec;
use core::mem;
use nxrs_sys as sys;

/// An Opus decoder.
pub struct Decoder {
    raw: sys::HwopusDecoder,
    channels: usize,
    input: Vec<u8>,
}

impl Decoder {
    /// Creates a decoder for mono or stereo audio.
    ///
    /// `sample_rate` must be 8000, 12000, 16000, 24000 or 48000. Calls
    /// `hwopusDecoderInitialize`.
    ///
    /// # Panics
    ///
    /// Panics if `channels` is not 1 or 2.
    pub fn new(sample_rate: u32, channels: u8) -> crate::Result<Self> {
        assert!((1..=2).contains(&channels), "channels must be 1 or 2");
        // SAFETY: zero is a valid value for this plain struct.
        let mut raw: sys::HwopusDecoder = unsafe { mem::zeroed() };
        // SAFETY: `raw` is writable.
        crate::result::check(unsafe {
            sys::hwopusDecoderInitialize(&mut raw, sample_rate as i32, i32::from(channels))
        })?;
        Ok(Self {
            raw,
            channels: usize::from(channels),
            input: Vec::new(),
        })
    }

    /// Creates a decoder for surround audio, on 3.0.0 and later.
    ///
    /// Each packet holds `streams` Opus streams, and the first
    /// `stereo_streams` of them are stereo. `channel_mapping` has one entry
    /// per output channel: the decoded channel it plays, or 255 for silence.
    /// Calls `hwopusDecoderMultistreamInitialize`.
    ///
    /// # Panics
    ///
    /// Panics if `channel_mapping` is empty or has more than 255 entries.
    pub fn new_multistream(
        sample_rate: u32,
        streams: u8,
        stereo_streams: u8,
        channel_mapping: &[u8],
    ) -> crate::Result<Self> {
        let channels = channel_mapping.len();
        assert!(
            (1..=255).contains(&channels),
            "there must be 1 to 255 channels"
        );
        // libnx takes a mutable pointer, so give it a copy.
        let mut mapping = [0u8; 256];
        mapping[..channels].copy_from_slice(channel_mapping);
        // SAFETY: zero is a valid value for this plain struct.
        let mut raw: sys::HwopusDecoder = unsafe { mem::zeroed() };
        // SAFETY: `raw` is writable and `mapping` has an entry per channel.
        crate::result::check(unsafe {
            sys::hwopusDecoderMultistreamInitialize(
                &mut raw,
                sample_rate as i32,
                channels as i32,
                i32::from(streams),
                i32::from(stereo_streams),
                mapping.as_mut_ptr(),
            )
        })?;
        Ok(Self {
            raw,
            channels,
            input: Vec::new(),
        })
    }

    /// Returns the number of output channels.
    pub fn channels(&self) -> usize {
        self.channels
    }

    /// Decodes one Opus packet into interleaved samples.
    ///
    /// Returns the number of samples per channel. Calls
    /// `hwopusDecodeInterleaved`.
    pub fn decode(&mut self, packet: &[u8], out: &mut [i16]) -> crate::Result<usize> {
        // The service wants a big-endian size and "final range" before the
        // packet. The final range is optional.
        let size = u32::try_from(packet.len()).expect("the packet is too large");
        self.input.clear();
        self.input.extend_from_slice(&size.to_be_bytes());
        self.input.extend_from_slice(&[0; 4]);
        self.input.extend_from_slice(packet);
        let (mut consumed, mut samples) = (0, 0);
        // SAFETY: both buffers are valid for their sizes in bytes.
        crate::result::check(unsafe {
            sys::hwopusDecodeInterleaved(
                &mut self.raw,
                &mut consumed,
                &mut samples,
                self.input.as_ptr().cast(),
                self.input.len(),
                out.as_mut_ptr(),
                mem::size_of_val(out),
            )
        })?;
        Ok(usize::try_from(samples).unwrap_or(0))
    }
}

impl Drop for Decoder {
    fn drop(&mut self) {
        // SAFETY: this value owns the decoder.
        unsafe { sys::hwopusDecoderExit(&mut self.raw) };
    }
}
