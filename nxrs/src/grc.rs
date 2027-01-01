//! Game recording service wrappers from `switch/services/grc.h`.
//!
//! [`Grcd`] is an exclusive guard for the global `grcd` service.
//! [`MovieMaker`] records what the program draws into an album movie.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::grc::{offscreen_recording_parameter, Grcd};
//!
//! let param = offscreen_recording_parameter();
//! # let _ = param;
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use nxrs_sys as sys;

static GRCD_OPEN: Guard = Guard::new();

/// Creates an offscreen recording parameter with default values.
pub fn offscreen_recording_parameter() -> sys::GrcOffscreenRecordingParameter {
    let mut param: sys::GrcOffscreenRecordingParameter = unsafe { core::mem::zeroed() };
    unsafe {
        sys::grcCreateOffscreenRecordingParameter(&mut param);
    }
    param
}

/// An exclusive guard for the global `grcd` service.
pub struct Grcd {
    _private: (),
}

impl Grcd {
    /// Initializes the `grcd` service.
    ///
    /// Returns `None` when another [`Grcd`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !GRCD_OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only `grcd` guard.
        let res = unsafe { sys::grcdInitialize() };
        if let Err(err) = crate::result::check(res) {
            GRCD_OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Begins a transfer session.
    pub fn begin(&self) -> crate::Result<()> {
        let res = unsafe { sys::grcdBegin() };
        crate::result::check(res)
    }

    /// Transfers one stream buffer.
    ///
    /// Returns the frame count, data size, and start timestamp.
    pub fn transfer(
        &self,
        stream: sys::GrcStream,
        buffer: &mut [u8],
    ) -> crate::Result<(u32, u32, u64)> {
        let mut num_frames: u32 = 0;
        let mut data_size: u32 = 0;
        let mut start_timestamp: u64 = 0;
        let res = unsafe {
            sys::grcdTransfer(
                stream,
                buffer.as_mut_ptr().cast(),
                buffer.len(),
                &mut num_frames,
                &mut data_size,
                &mut start_timestamp,
            )
        };
        crate::result::check(res)?;
        Ok((num_frames, data_size, start_timestamp))
    }
}

impl Drop for Grcd {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `grcd` service.
        unsafe {
            sys::grcdExit();
        }
        GRCD_OPEN.release();
    }
}

/// Records what the program draws into an album movie.
///
/// Dropping it aborts a running recording and calls `grcMovieMakerClose`.
pub struct MovieMaker {
    raw: sys::GrcMovieMaker,
}

impl MovieMaker {
    /// Creates a movie maker with `size` bytes of working memory.
    ///
    /// `GRC_MOVIEMAKER_WORKMEMORY_SIZE_DEFAULT` in `nxrs_sys` is a good size.
    /// Only applications can do this, on 5.0.0 and later.
    ///
    /// Calls `grcCreateMovieMaker`.
    pub fn new(size: usize) -> crate::Result<Self> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut raw: sys::GrcMovieMaker = unsafe { core::mem::zeroed() };
        // SAFETY: `raw` is writable.
        crate::result::check(unsafe { sys::grcCreateMovieMaker(&mut raw, size) })?;
        Ok(Self { raw })
    }

    /// Aborts movie making for `maker`.
    pub fn abort(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::grcMovieMakerAbort(&mut self.raw) };
        crate::result::check(res)
    }

    /// Encodes one audio sample into `maker`.
    pub fn encode_audio_sample(&mut self, buffer: &[u8]) -> crate::Result<()> {
        let res = unsafe {
            sys::grcMovieMakerEncodeAudioSample(&mut self.raw, buffer.as_ptr().cast(), buffer.len())
        };
        crate::result::check(res)
    }

    /// Returns the error stored in `maker`.
    pub fn error(&mut self) -> crate::Result<()> {
        // SAFETY: `maker` is a valid movie maker.
        let res = unsafe { sys::grcMovieMakerGetError(&mut self.raw) };
        crate::result::check(res)
    }

    /// Starts recording with `maker`.
    pub fn start(&mut self, param: &sys::GrcOffscreenRecordingParameter) -> crate::Result<()> {
        // SAFETY: `maker` and `param` are valid.
        let res = unsafe { sys::grcMovieMakerStart(&mut self.raw, param) };
        crate::result::check(res)
    }

    /// Returns the window of `maker`.
    ///
    /// Calls `grcMovieMakerGetNWindow`. Returns `None` when libnx has no
    /// window.
    pub fn native_window(&mut self) -> Option<&sys::NWindow> {
        // SAFETY: `maker` is a valid movie maker.
        let window = unsafe { sys::nxrs_inline_grcMovieMakerGetNWindow(&mut self.raw) };
        if window.is_null() {
            None
        } else {
            // SAFETY: the window belongs to `maker` and lives while `maker` is
            // borrowed.
            Some(unsafe { &*window })
        }
    }

    /// Stops recording and saves the movie to the album.
    ///
    /// `userdata` is stored with the album entry and may be empty, and so may
    /// `thumbnail`. Returns the new album entry.
    ///
    /// Calls `grcMovieMakerFinish`.
    pub fn finish(
        &mut self,
        width: i32,
        height: i32,
        userdata: &[u8],
        thumbnail: &[u8],
    ) -> crate::Result<sys::CapsApplicationAlbumEntry> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut entry: sys::CapsApplicationAlbumEntry = unsafe { core::mem::zeroed() };
        // SAFETY: both slices are readable for their lengths and the outputs are
        // writable.
        let res = unsafe {
            sys::grcMovieMakerFinish(
                &mut self.raw,
                width,
                height,
                userdata.as_ptr().cast(),
                userdata.len(),
                thumbnail.as_ptr().cast(),
                thumbnail.len(),
                &mut entry,
            )
        };
        crate::result::check(res)?;
        Ok(entry)
    }
}

impl Drop for MovieMaker {
    fn drop(&mut self) {
        // SAFETY: this value owns the movie maker.
        unsafe { sys::grcMovieMakerClose(&mut self.raw) };
    }
}

/// Trims a game movie.
///
/// `thumbnail` may be empty, in which case a null pointer is passed.
/// Otherwise it must hold at least `1280 * 720 * 4` bytes (RGBA8).
///
/// # Panics
///
/// Panics if `thumbnail` is non-empty but shorter than `1280 * 720 * 4`
/// bytes.
pub fn trim_game_movie(
    dst: &mut sys::GrcGameMovieId,
    src: &sys::GrcGameMovieId,
    tmem_size: usize,
    thumbnail: &[u8],
    start: i32,
    end: i32,
) -> crate::Result<()> {
    const THUMBNAIL_SIZE: usize = 1280 * 720 * 4;
    let ptr = if thumbnail.is_empty() {
        core::ptr::null()
    } else {
        assert!(
            thumbnail.len() >= THUMBNAIL_SIZE,
            "game movie thumbnail must be at least 1280x720 RGBA8"
        );
        thumbnail.as_ptr().cast()
    };
    // SAFETY: `ptr` is either null or points to at least `THUMBNAIL_SIZE`
    // bytes, and the ids are valid.
    let res = unsafe { sys::grcTrimGameMovie(dst, src, tmem_size, ptr, start, end) };
    crate::result::check(res)
}

impl Grcd {
    /// Returns the raw `grcd` service session.
    pub fn service_session(&self) -> *mut sys::Service {
        unsafe { sys::grcdGetServiceSession() }
    }
}
