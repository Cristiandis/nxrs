//! Game recording service wrappers from `switch/services/grc.h`.
//!
//! [`Grcd`] is an exclusive guard for the global `grcd` service. The movie
//! maker and game movie trimmer are not wrapped because they own threads,
//! transfer memory, events, and a window.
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
        if !GRCD_OPEN.acquire()
        {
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
        // writable, and the guard is open.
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

/// Creates a movie maker in `maker`.
pub fn create_movie_maker(maker: &mut sys::GrcMovieMaker, size: usize) -> crate::Result<()> {
    let res = unsafe { sys::grcCreateMovieMaker(maker, size) };
    crate::result::check(res)
}

/// Aborts movie making for `maker`.
pub fn movie_maker_abort(maker: &mut sys::GrcMovieMaker) -> crate::Result<()> {
    let res = unsafe { sys::grcMovieMakerAbort(maker) };
    crate::result::check(res)
}

/// Closes `maker`.
pub fn movie_maker_close(maker: &mut sys::GrcMovieMaker) {
    // SAFETY: `maker` is a valid movie maker.
    unsafe {
        sys::grcMovieMakerClose(maker);
    }
}

/// Encodes one audio sample into `maker`.
pub fn movie_maker_encode_audio_sample(
    maker: &mut sys::GrcMovieMaker,
    buffer: &[u8],
) -> crate::Result<()> {
    let res = unsafe {
        sys::grcMovieMakerEncodeAudioSample(maker, buffer.as_ptr().cast(), buffer.len())
    };
    crate::result::check(res)
}

/// Finishes `maker` and writes the album entry.
pub fn movie_maker_finish(
    maker: &mut sys::GrcMovieMaker,
    width: i32,
    height: i32,
    userdata: &[u8],
    thumbnail: &[u8],
    entry: &mut sys::CapsApplicationAlbumEntry,
) -> crate::Result<()> {
    let res = unsafe {
        sys::grcMovieMakerFinish(
            maker,
            width,
            height,
            userdata.as_ptr().cast(),
            userdata.len(),
            thumbnail.as_ptr().cast(),
            thumbnail.len(),
            entry,
        )
    };
    crate::result::check(res)
}

/// Returns the error stored in `maker`.
pub fn movie_maker_get_error(maker: &mut sys::GrcMovieMaker) -> crate::Result<()> {
    // SAFETY: `maker` is a valid movie maker.
    let res = unsafe { sys::grcMovieMakerGetError(maker) };
    crate::result::check(res)
}

/// Starts recording with `maker`.
pub fn movie_maker_start(
    maker: &mut sys::GrcMovieMaker,
    param: &sys::GrcOffscreenRecordingParameter,
) -> crate::Result<()> {
    // SAFETY: `maker` and `param` are valid.
    let res = unsafe { sys::grcMovieMakerStart(maker, param) };
    crate::result::check(res)
}

/// Returns the window of `maker`.
///
/// Calls `grcMovieMakerGetNWindow`. Returns `None` when libnx has no
/// window.
pub fn movie_maker_n_window(maker: &mut sys::GrcMovieMaker) -> Option<&sys::NWindow> {
    // SAFETY: `maker` is a valid movie maker.
    let window = unsafe { sys::nxrs_inline_grcMovieMakerGetNWindow(maker) };
    if window.is_null() {
        None
    } else {
        // SAFETY: the window belongs to `maker` and lives while `maker` is
        // borrowed.
        Some(unsafe { &*window })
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
    let res = unsafe {
        sys::grcTrimGameMovie(dst, src, tmem_size, ptr, start, end)
    };
    crate::result::check(res)
}

/// Returns the raw `grcd` service session.
pub fn grcd_service_session() -> *mut sys::Service {
    unsafe { sys::grcdGetServiceSession() }
}
