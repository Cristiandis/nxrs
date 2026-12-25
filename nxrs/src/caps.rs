//! Screenshot and album service wrappers from `switch/services/caps*.h`.
//!
//! The module has one exclusive guard per service: [`Capsa`] (`caps:a`),
//! [`Capsc`] (`caps:c`), [`Capsdc`] (`caps:dc`), [`Capssc`] (`caps:sc`),
//! [`Capssu`] (`caps:su`), and [`Capsu`] (`caps:u`).
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::caps::Capsa;
//!
//! let capsa = Capsa::open()?.expect("caps:a already open");
//! let count = capsa.album_file_count(nxrs_sys::CapsAlbumStorage_CapsAlbumStorage_Sd)?;
//! # let _ = count;
//! # Ok::<(), nxrs::Error>(())
//! ```

use core::mem;
use crate::guard::Guard;
use nxrs_sys as sys;

static CAPSA_OPEN: Guard = Guard::new();
static CAPSC_OPEN: Guard = Guard::new();
static CAPSDC_OPEN: Guard = Guard::new();
static CAPSSC_OPEN: Guard = Guard::new();
static CAPSSU_OPEN: Guard = Guard::new();
static CAPSU_OPEN: Guard = Guard::new();

/// Gets the caps shim library version.
pub fn shim_library_version() -> u64 {
    unsafe { sys::capsGetShimLibraryVersion() }
}

/// Gets the default album start date and time.
pub fn default_start_datetime() -> sys::CapsAlbumFileDateTime {
    // SAFETY: the inline helper takes no pointers.
    unsafe { sys::nxrs_inline_capsGetDefaultStartDateTime() }
}

/// Gets the default album end date and time.
pub fn default_end_datetime() -> sys::CapsAlbumFileDateTime {
    // SAFETY: the inline helper takes no pointers.
    unsafe { sys::nxrs_inline_capsGetDefaultEndDateTime() }
}

/// Converts an application album file entry to an application album entry.
pub fn application_album_entry_from_file_entry(
    input: &sys::CapsApplicationAlbumFileEntry,
) -> sys::CapsApplicationAlbumEntry {
    let mut out: sys::CapsApplicationAlbumEntry = unsafe { mem::zeroed() };
    // SAFETY: both pointers are valid for the call.
    unsafe {
        sys::nxrs_inline_capsConvertApplicationAlbumFileEntryToApplicationAlbumEntry(
            &mut out,
            input as *const _ as *mut _,
        );
    }
    out
}

/// Converts an application album entry to an application album file entry.
pub fn application_album_file_entry_from_entry(
    input: &sys::CapsApplicationAlbumEntry,
) -> sys::CapsApplicationAlbumFileEntry {
    let mut out: sys::CapsApplicationAlbumFileEntry = unsafe { mem::zeroed() };
    // SAFETY: both pointers are valid for the call.
    unsafe {
        sys::nxrs_inline_capsConvertApplicationAlbumEntryToApplicationAlbumFileEntry(
            &mut out,
            input as *const _ as *mut _,
        );
    }
    out
}

/// An exclusive guard for the global `caps:a` service.
pub struct Capsa {
    _private: (),
}

impl Capsa {
    /// Initializes the `caps:a` service.
    ///
    /// Returns `None` when another [`Capsa`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !CAPSA_OPEN.acquire()
        {
            return Ok(None);
        }
        // SAFETY: this process holds the only `caps:a` guard.
        let res = unsafe { sys::capsaInitialize() };
        if let Err(err) = crate::result::check(res) {
            CAPSA_OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Gets the album file count for `storage`.
    pub fn album_file_count(&self, storage: sys::CapsAlbumStorage) -> crate::Result<u64> {
        let mut count: u64 = 0;
        let res = unsafe { sys::capsaGetAlbumFileCount(storage, &mut count) };
        crate::result::check(res)?;
        Ok(count)
    }

    /// Lists album entries for `storage` into `entries`.
    ///
    /// Returns the total number of output entries.
    pub fn album_file_list(
        &self,
        storage: sys::CapsAlbumStorage,
        entries: &mut [sys::CapsAlbumEntry],
    ) -> crate::Result<u64> {
        let mut out: u64 = 0;
        // and the `caps:a` guard is open.
        let res = unsafe {
            sys::capsaGetAlbumFileList(
                storage,
                &mut out,
                entries.as_mut_ptr(),
                entries.len() as u64,
            )
        };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Loads an album file into `filebuf`.
    ///
    /// Returns the file size.
    pub fn load_album_file(
        &self,
        file_id: &sys::CapsAlbumFileId,
        filebuf: &mut [u8],
    ) -> crate::Result<u64> {
        let mut out_size: u64 = 0;
        // length, `out_size` is writable, and the guard is open.
        let res = unsafe {
            sys::capsaLoadAlbumFile(
                file_id,
                &mut out_size,
                filebuf.as_mut_ptr().cast(),
                filebuf.len() as u64,
            )
        };
        crate::result::check(res)?;
        Ok(out_size)
    }

    /// Deletes an album file.
    pub fn delete_album_file(&self, file_id: &sys::CapsAlbumFileId) -> crate::Result<()> {
        let res = unsafe { sys::capsaDeleteAlbumFile(file_id) };
        crate::result::check(res)
    }

    /// Copies an album file to `dst_storage`.
    pub fn storage_copy_album_file(
        &self,
        file_id: &sys::CapsAlbumFileId,
        dst_storage: sys::CapsAlbumStorage,
    ) -> crate::Result<()> {
        let res = unsafe { sys::capsaStorageCopyAlbumFile(file_id, dst_storage) };
        crate::result::check(res)
    }

    /// Returns whether `storage` is mounted.
    pub fn is_album_mounted(
        &self,
        storage: sys::CapsAlbumStorage,
    ) -> crate::Result<bool> {
        let mut mounted = false;
        let res = unsafe { sys::capsaIsAlbumMounted(storage, &mut mounted) };
        crate::result::check(res)?;
        Ok(mounted)
    }

    /// Gets album usage information.
    pub fn album_usage(
        &self,
        storage: sys::CapsAlbumStorage,
    ) -> crate::Result<sys::CapsAlbumUsage2> {
        let mut out: sys::CapsAlbumUsage2 = unsafe { mem::zeroed() };
        let res = unsafe { sys::capsaGetAlbumUsage(storage, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the size of an album file.
    pub fn album_file_size(&self, file_id: &sys::CapsAlbumFileId) -> crate::Result<u64> {
        let mut size: u64 = 0;
        // is open.
        let res = unsafe { sys::capsaGetAlbumFileSize(file_id, &mut size) };
        crate::result::check(res)?;
        Ok(size)
    }

    /// Loads a file thumbnail into `image`.
    ///
    /// Returns the image size.
    pub fn load_album_file_thumbnail(
        &self,
        file_id: &sys::CapsAlbumFileId,
        image: &mut [u8],
    ) -> crate::Result<u64> {
        let mut out_size: u64 = 0;
        // `out_size` is writable, and the guard is open.
        let res = unsafe {
            sys::capsaLoadAlbumFileThumbnail(
                file_id,
                &mut out_size,
                image.as_mut_ptr().cast(),
                image.len() as u64,
            )
        };
        crate::result::check(res)?;
        Ok(out_size)
    }

    /// Loads a screenshot image into `image`.
    ///
    /// Returns the width and height.
    pub fn load_album_screenshot_image(
        &self,
        file_id: &sys::CapsAlbumFileId,
        image: &mut [u8],
        workbuf: &mut [u8],
    ) -> crate::Result<(u64, u64)> {
        let mut width: u64 = 0;
        let mut height: u64 = 0;
        // their lengths, and the guard is open.
        let res = unsafe {
            sys::capsaLoadAlbumScreenShotImage(
                &mut width,
                &mut height,
                file_id,
                image.as_mut_ptr().cast(),
                image.len() as u64,
                workbuf.as_mut_ptr().cast(),
                workbuf.len() as u64,
            )
        };
        crate::result::check(res)?;
        Ok((width, height))
    }

    /// Loads a screenshot thumbnail image into `image`.
    ///
    /// Returns the width and height.
    pub fn load_album_screenshot_thumbnail_image(
        &self,
        file_id: &sys::CapsAlbumFileId,
        image: &mut [u8],
        workbuf: &mut [u8],
    ) -> crate::Result<(u64, u64)> {
        let mut width: u64 = 0;
        let mut height: u64 = 0;
        // their lengths, and the guard is open.
        let res = unsafe {
            sys::capsaLoadAlbumScreenShotThumbnailImage(
                &mut width,
                &mut height,
                file_id,
                image.as_mut_ptr().cast(),
                image.len() as u64,
                workbuf.as_mut_ptr().cast(),
                workbuf.len() as u64,
            )
        };
        crate::result::check(res)?;
        Ok((width, height))
    }

    /// Builds an album entry from an application album entry.
    pub fn album_entry_from_application_album_entry(
        &self,
        application_entry: &sys::CapsApplicationAlbumEntry,
        application_id: u64,
    ) -> crate::Result<sys::CapsAlbumEntry> {
        let mut entry: sys::CapsAlbumEntry = unsafe { mem::zeroed() };
        // the guard is open.
        let res = unsafe {
            sys::capsaGetAlbumEntryFromApplicationAlbumEntry(
                &mut entry,
                application_entry,
                application_id,
            )
        };
        crate::result::check(res)?;
        Ok(entry)
    }

    /// Loads a screenshot image with decode options.
    ///
    /// Returns the width and height.
    pub fn load_album_screenshot_image_ex(
        &self,
        file_id: &sys::CapsAlbumFileId,
        opts: &sys::CapsScreenShotDecodeOption,
        image: &mut [u8],
        workbuf: &mut [u8],
    ) -> crate::Result<(u64, u64)> {
        let mut width: u64 = 0;
        let mut height: u64 = 0;
        // their lengths, and the guard is open.
        let res = unsafe {
            sys::capsaLoadAlbumScreenShotImageEx(
                &mut width,
                &mut height,
                file_id,
                opts,
                image.as_mut_ptr().cast(),
                image.len() as u64,
                workbuf.as_mut_ptr().cast(),
                workbuf.len() as u64,
            )
        };
        crate::result::check(res)?;
        Ok((width, height))
    }

    /// Loads a screenshot thumbnail image with decode options.
    ///
    /// Returns the width and height.
    pub fn load_album_screenshot_thumbnail_image_ex(
        &self,
        file_id: &sys::CapsAlbumFileId,
        opts: &sys::CapsScreenShotDecodeOption,
        image: &mut [u8],
        workbuf: &mut [u8],
    ) -> crate::Result<(u64, u64)> {
        let mut width: u64 = 0;
        let mut height: u64 = 0;
        // their lengths, and the guard is open.
        let res = unsafe {
            sys::capsaLoadAlbumScreenShotThumbnailImageEx(
                &mut width,
                &mut height,
                file_id,
                opts,
                image.as_mut_ptr().cast(),
                image.len() as u64,
                workbuf.as_mut_ptr().cast(),
                workbuf.len() as u64,
            )
        };
        crate::result::check(res)?;
        Ok((width, height))
    }

    /// Loads a screenshot image and its attribute.
    ///
    /// Returns the width, height, and attribute.
    pub fn load_album_screenshot_image_ex0(
        &self,
        file_id: &sys::CapsAlbumFileId,
        opts: &sys::CapsScreenShotDecodeOption,
        image: &mut [u8],
        workbuf: &mut [u8],
    ) -> crate::Result<(u64, u64, sys::CapsScreenShotAttribute)> {
        let mut width: u64 = 0;
        let mut height: u64 = 0;
        let mut attr: sys::CapsScreenShotAttribute = unsafe { mem::zeroed() };
        // writable, and the guard is open.
        let res = unsafe {
            sys::capsaLoadAlbumScreenShotImageEx0(
                &mut width,
                &mut height,
                &mut attr,
                file_id,
                opts,
                image.as_mut_ptr().cast(),
                image.len() as u64,
                workbuf.as_mut_ptr().cast(),
                workbuf.len() as u64,
            )
        };
        crate::result::check(res)?;
        Ok((width, height, attr))
    }

    /// Gets album usage information with 3 entries.
    pub fn album_usage3(
        &self,
        storage: sys::CapsAlbumStorage,
    ) -> crate::Result<sys::CapsAlbumUsage3> {
        let mut out: sys::CapsAlbumUsage3 = unsafe { mem::zeroed() };
        let res = unsafe { sys::capsaGetAlbumUsage3(storage, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the album mount result.
    pub fn album_mount_result(&self, storage: sys::CapsAlbumStorage) -> crate::Result<()> {
        let res = unsafe { sys::capsaGetAlbumMountResult(storage) };
        crate::result::check(res)
    }

    /// Gets album usage information with 16 entries.
    pub fn album_usage16(
        &self,
        storage: sys::CapsAlbumStorage,
        flags: u8,
    ) -> crate::Result<sys::CapsAlbumUsage16> {
        let mut out: sys::CapsAlbumUsage16 = unsafe { mem::zeroed() };
        let res = unsafe { sys::capsaGetAlbumUsage16(storage, flags, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the applet id range.
    ///
    /// Returns whether the call was handled, the minimum id, and the maximum
    /// id.
    pub fn min_max_applet_id(&self) -> crate::Result<(bool, u64, u64)> {
        let mut success = false;
        let mut min: u64 = 0;
        let mut max: u64 = 0;
        let res = unsafe {
            sys::capsaGetMinMaxAppletId(&mut success, &mut min, &mut max)
        };
        crate::result::check(res)?;
        Ok((success, min, max))
    }

    /// Gets the album file count for `storage` and `flags`.
    pub fn album_file_count_ex0(
        &self,
        storage: sys::CapsAlbumStorage,
        flags: u8,
    ) -> crate::Result<u64> {
        let mut count: u64 = 0;
        let res = unsafe { sys::capsaGetAlbumFileCountEx0(storage, flags, &mut count) };
        crate::result::check(res)?;
        Ok(count)
    }

    /// Lists album entries for `storage` and `flags` into `entries`.
    ///
    /// Returns the total number of output entries.
    pub fn album_file_list_ex0(
        &self,
        storage: sys::CapsAlbumStorage,
        flags: u8,
        entries: &mut [sys::CapsAlbumEntry],
    ) -> crate::Result<u64> {
        let mut out: u64 = 0;
        // and the guard is open.
        let res = unsafe {
            sys::capsaGetAlbumFileListEx0(
                storage,
                flags,
                &mut out,
                entries.as_mut_ptr(),
                entries.len() as u64,
            )
        };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the last overlay screenshot thumbnail into `image`.
    ///
    /// Returns the file id and output size.
    pub fn last_overlay_screenshot_thumbnail(
        &self,
        image: &mut [u8],
    ) -> crate::Result<(sys::CapsAlbumFileId, u64)> {
        let mut file_id: sys::CapsAlbumFileId = unsafe { mem::zeroed() };
        let mut out_size: u64 = 0;
        let res = unsafe {
            sys::capsaGetLastOverlayScreenShotThumbnail(
                &mut file_id,
                &mut out_size,
                image.as_mut_ptr().cast(),
                image.len() as u64,
            )
        };
        crate::result::check(res)?;
        Ok((file_id, out_size))
    }

    /// Gets the last overlay movie thumbnail into `image`.
    ///
    /// Returns the file id and output size.
    pub fn last_overlay_movie_thumbnail(
        &self,
        image: &mut [u8],
    ) -> crate::Result<(sys::CapsAlbumFileId, u64)> {
        let mut file_id: sys::CapsAlbumFileId = unsafe { mem::zeroed() };
        let mut out_size: u64 = 0;
        let res = unsafe {
            sys::capsaGetLastOverlayMovieThumbnail(
                &mut file_id,
                &mut out_size,
                image.as_mut_ptr().cast(),
                image.len() as u64,
            )
        };
        crate::result::check(res)?;
        Ok((file_id, out_size))
    }

    /// Gets the auto saving album storage.
    pub fn auto_saving_storage(&self) -> crate::Result<sys::CapsAlbumStorage> {
        let mut storage: sys::CapsAlbumStorage = 0;
        let res = unsafe { sys::capsaGetAutoSavingStorage(&mut storage) };
        crate::result::check(res)?;
        Ok(storage)
    }

    /// Gets the required size to copy all files from `src_storage` to
    /// `dst_storage`.
    pub fn required_storage_space_size_to_copy_all(
        &self,
        dst_storage: sys::CapsAlbumStorage,
        src_storage: sys::CapsAlbumStorage,
    ) -> crate::Result<u64> {
        let mut out: u64 = 0;
        let res = unsafe {
            sys::capsaGetRequiredStorageSpaceSizeToCopyAll(
                dst_storage,
                src_storage,
                &mut out,
            )
        };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Loads a screenshot thumbnail image and its attribute.
    ///
    /// Returns the width, height, and attribute.
    pub fn load_album_screenshot_thumbnail_image_ex0(
        &self,
        file_id: &sys::CapsAlbumFileId,
        opts: &sys::CapsScreenShotDecodeOption,
        image: &mut [u8],
        workbuf: &mut [u8],
    ) -> crate::Result<(u64, u64, sys::CapsScreenShotAttribute)> {
        let mut width: u64 = 0;
        let mut height: u64 = 0;
        let mut attr: sys::CapsScreenShotAttribute = unsafe { mem::zeroed() };
        // writable, and the guard is open.
        let res = unsafe {
            sys::capsLoadAlbumScreenShotThumbnailImageEx0(
                &mut width,
                &mut height,
                &mut attr,
                file_id,
                opts,
                image.as_mut_ptr().cast(),
                image.len() as u64,
                workbuf.as_mut_ptr().cast(),
                workbuf.len() as u64,
            )
        };
        crate::result::check(res)?;
        Ok((width, height, attr))
    }

    /// Loads a screenshot image and returns the full output structure.
    pub fn load_album_screenshot_image_ex1(
        &self,
        file_id: &sys::CapsAlbumFileId,
        opts: &sys::CapsScreenShotDecodeOption,
        image: &mut [u8],
        workbuf: &mut [u8],
    ) -> crate::Result<sys::CapsLoadAlbumScreenShotImageOutput> {
        let mut out: sys::CapsLoadAlbumScreenShotImageOutput =
            unsafe { mem::zeroed() };
        // writable, and the guard is open.
        let res = unsafe {
            sys::capsaLoadAlbumScreenShotImageEx1(
                file_id,
                opts,
                &mut out,
                image.as_mut_ptr().cast(),
                image.len() as u64,
                workbuf.as_mut_ptr().cast(),
                workbuf.len() as u64,
            )
        };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Loads a screenshot thumbnail image and returns the full output
    /// structure.
    pub fn load_album_screenshot_thumbnail_image_ex1(
        &self,
        file_id: &sys::CapsAlbumFileId,
        opts: &sys::CapsScreenShotDecodeOption,
        image: &mut [u8],
        workbuf: &mut [u8],
    ) -> crate::Result<sys::CapsLoadAlbumScreenShotImageOutput> {
        let mut out: sys::CapsLoadAlbumScreenShotImageOutput =
            unsafe { mem::zeroed() };
        // writable, and the guard is open.
        let res = unsafe {
            sys::capsaLoadAlbumScreenShotThumbnailImageEx1(
                file_id,
                opts,
                &mut out,
                image.as_mut_ptr().cast(),
                image.len() as u64,
                workbuf.as_mut_ptr().cast(),
                workbuf.len() as u64,
            )
        };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Forces the album storage to unmount.
    pub fn force_album_unmounted(&self, storage: sys::CapsAlbumStorage) -> crate::Result<()> {
        let res = unsafe { sys::capsaForceAlbumUnmounted(storage) };
        crate::result::check(res)
    }

    /// Resets the album mount status.
    pub fn reset_album_mount_status(
        &self,
        storage: sys::CapsAlbumStorage,
    ) -> crate::Result<()> {
        let res = unsafe { sys::capsaResetAlbumMountStatus(storage) };
        crate::result::check(res)
    }

    /// Refreshes the album cache.
    pub fn refresh_album_cache(&self, storage: sys::CapsAlbumStorage) -> crate::Result<()> {
        let res = unsafe { sys::capsaRefreshAlbumCache(storage) };
        crate::result::check(res)
    }

    /// Gets the album cache.
    pub fn album_cache(
        &self,
        storage: sys::CapsAlbumStorage,
    ) -> crate::Result<sys::CapsAlbumCache> {
        let mut cache: sys::CapsAlbumCache = unsafe { mem::zeroed() };
        let res = unsafe { sys::capsaGetAlbumCache(storage, &mut cache) };
        crate::result::check(res)?;
        Ok(cache)
    }

    /// Gets the album cache for a content type.
    pub fn album_cache_ex(
        &self,
        storage: sys::CapsAlbumStorage,
        contents: sys::CapsAlbumFileContents,
    ) -> crate::Result<sys::CapsAlbumCache> {
        let mut cache: sys::CapsAlbumCache = unsafe { mem::zeroed() };
        let res = unsafe { sys::capsaGetAlbumCacheEx(storage, contents, &mut cache) };
        crate::result::check(res)?;
        Ok(cache)
    }

    /// Builds an album entry from an application album entry for the current
    /// ARUID.
    pub fn album_entry_from_application_album_entry_aruid(
        &self,
        application_entry: &sys::CapsApplicationAlbumEntry,
    ) -> crate::Result<sys::CapsAlbumEntry> {
        let mut entry: sys::CapsAlbumEntry = unsafe { mem::zeroed() };
        // the guard is open.
        let res = unsafe {
            sys::capsaGetAlbumEntryFromApplicationAlbumEntryAruid(
                &mut entry,
                application_entry,
            )
        };
        crate::result::check(res)?;
        Ok(entry)
    }

    /// Opens an album movie stream.
    pub fn open_album_movie_stream(&self, file_id: &sys::CapsAlbumFileId) -> crate::Result<u64> {
        let mut stream: u64 = 0;
        // is open.
        let res = unsafe { sys::capsaOpenAlbumMovieStream(&mut stream, file_id) };
        crate::result::check(res)?;
        Ok(stream)
    }

    /// Closes an album movie stream.
    pub fn close_album_movie_stream(&self, stream: u64) -> crate::Result<()> {
        let res = unsafe { sys::capsaCloseAlbumMovieStream(stream) };
        crate::result::check(res)
    }

    /// Gets the size of an album movie stream.
    pub fn album_movie_stream_size(&self, stream: u64) -> crate::Result<u64> {
        let mut size: u64 = 0;
        let res = unsafe { sys::capsaGetAlbumMovieStreamSize(stream, &mut size) };
        crate::result::check(res)?;
        Ok(size)
    }

    /// Reads movie data from an album movie read stream into `buffer`.
    ///
    /// Returns the actual read size.
    pub fn read_movie_data_from_album_movie_read_stream(
        &self,
        stream: u64,
        offset: i64,
        buffer: &mut [u8],
    ) -> crate::Result<u64> {
        let mut actual: u64 = 0;
        // and the guard is open.
        let res = unsafe {
            sys::capsaReadMovieDataFromAlbumMovieReadStream(
                stream,
                offset,
                buffer.as_mut_ptr().cast(),
                buffer.len(),
                &mut actual,
            )
        };
        crate::result::check(res)?;
        Ok(actual)
    }

    /// Gets the broken reason of an album movie read stream.
    pub fn album_movie_read_stream_broken_reason(&self, stream: u64) -> crate::Result<()> {
        let res = unsafe { sys::capsaGetAlbumMovieReadStreamBrokenReason(stream) };
        crate::result::check(res)
    }

    /// Gets the image data size of an album movie read stream.
    pub fn album_movie_read_stream_image_data_size(
        &self,
        stream: u64,
    ) -> crate::Result<u64> {
        let mut size: u64 = 0;
        let res = unsafe {
            sys::capsaGetAlbumMovieReadStreamImageDataSize(stream, &mut size)
        };
        crate::result::check(res)?;
        Ok(size)
    }

    /// Reads image data from an album movie read stream into `buffer`.
    ///
    /// Returns the actual read size.
    pub fn read_image_data_from_album_movie_read_stream(
        &self,
        stream: u64,
        offset: i64,
        buffer: &mut [u8],
    ) -> crate::Result<u64> {
        let mut actual: u64 = 0;
        // and the guard is open.
        let res = unsafe {
            sys::capsaReadImageDataFromAlbumMovieReadStream(
                stream,
                offset,
                buffer.as_mut_ptr().cast(),
                buffer.len(),
                &mut actual,
            )
        };
        crate::result::check(res)?;
        Ok(actual)
    }

    /// Reads the file attribute of an album movie read stream.
    pub fn read_file_attribute_from_album_movie_read_stream(
        &self,
        stream: u64,
    ) -> crate::Result<sys::CapsScreenShotAttribute> {
        let mut attr: sys::CapsScreenShotAttribute = unsafe { mem::zeroed() };
        let res = unsafe {
            sys::capsaReadFileAttributeFromAlbumMovieReadStream(stream, &mut attr)
        };
        crate::result::check(res)?;
        Ok(attr)
    }
}

impl Drop for Capsa {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `caps:a` service.
        unsafe {
            sys::capsaExit();
        }
        CAPSA_OPEN.release();
    }
}

/// An exclusive guard for the global `caps:c` service.
pub struct Capsc {
    _private: (),
}

impl Capsc {
    /// Initializes the `caps:c` service.
    ///
    /// Returns `None` when another [`Capsc`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !CAPSC_OPEN.acquire()
        {
            return Ok(None);
        }
        // SAFETY: this process holds the only `caps:c` guard.
        let res = unsafe { sys::capscInitialize() };
        if let Err(err) = crate::result::check(res) {
            CAPSC_OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Notifies that an album storage is available.
    pub fn notify_album_storage_is_available(
        &self,
        storage: sys::CapsAlbumStorage,
    ) -> crate::Result<()> {
        let res = unsafe { sys::capscNotifyAlbumStorageIsAvailable(storage) };
        crate::result::check(res)
    }

    /// Notifies that an album storage is unavailable.
    pub fn notify_album_storage_is_unavailable(
        &self,
        storage: sys::CapsAlbumStorage,
    ) -> crate::Result<()> {
        let res = unsafe { sys::capscNotifyAlbumStorageIsUnAvailable(storage) };
        crate::result::check(res)
    }

    /// Registers an applet resource user id.
    pub fn register_applet_resource_user_id(
        &self,
        aruid: u64,
        application_id: &sys::CapsApplicationId,
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::capscRegisterAppletResourceUserId(aruid, application_id)
        };
        crate::result::check(res)
    }

    /// Unregisters an applet resource user id.
    pub fn unregister_applet_resource_user_id(
        &self,
        aruid: u64,
        application_id: &sys::CapsApplicationId,
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::capscUnregisterAppletResourceUserId(aruid, application_id)
        };
        crate::result::check(res)
    }

    /// Gets the application id for `aruid`.
    pub fn application_id_from_aruid(
        &self,
        aruid: u64,
    ) -> crate::Result<sys::CapsApplicationId> {
        let mut app_id: sys::CapsApplicationId = unsafe { mem::zeroed() };
        let res = unsafe { sys::capscGetApplicationIdFromAruid(&mut app_id, aruid) };
        crate::result::check(res)?;
        Ok(app_id)
    }

    /// Returns whether `application_id` is registered.
    pub fn check_application_id_registered(&self, application_id: u64) -> crate::Result<()> {
        let res = unsafe { sys::capscCheckApplicationIdRegistered(application_id) };
        crate::result::check(res)
    }

    /// Generates the current album file id.
    pub fn generate_current_album_file_id(
        &self,
        application_id: &sys::CapsApplicationId,
        contents: sys::CapsAlbumFileContents,
    ) -> crate::Result<sys::CapsAlbumFileId> {
        let mut file_id: sys::CapsAlbumFileId = unsafe { mem::zeroed() };
        // the guard is open.
        let res = unsafe {
            sys::capscGenerateCurrentAlbumFileId(application_id, contents, &mut file_id)
        };
        crate::result::check(res)?;
        Ok(file_id)
    }

    /// Generates an application album entry.
    pub fn generate_application_album_entry(
        &self,
        entry: &sys::CapsAlbumEntry,
        application_id: u64,
    ) -> crate::Result<sys::CapsApplicationAlbumEntry> {
        let mut app_entry: sys::CapsApplicationAlbumEntry = unsafe { mem::zeroed() };
        // guard is open.
        let res = unsafe {
            sys::capscGenerateApplicationAlbumEntry(&mut app_entry, entry, application_id)
        };
        crate::result::check(res)?;
        Ok(app_entry)
    }

    /// Saves an album screenshot file.
    pub fn save_album_screenshot_file(
        &self,
        file_id: &sys::CapsAlbumFileId,
        buffer: &[u8],
    ) -> crate::Result<()> {
        // and the guard is open.
        let res = unsafe {
            sys::capscSaveAlbumScreenShotFile(
                file_id,
                buffer.as_ptr().cast(),
                buffer.len() as u64,
            )
        };
        crate::result::check(res)
    }

    /// Saves an album screenshot file with extra fields.
    pub fn save_album_screenshot_file_ex(
        &self,
        file_id: &sys::CapsAlbumFileId,
        version: u64,
        makernote_offset: u64,
        makernote_size: u64,
        buffer: &[u8],
    ) -> crate::Result<()> {
        // and the guard is open.
        let res = unsafe {
            sys::capscSaveAlbumScreenShotFileEx(
                file_id,
                version,
                makernote_offset,
                makernote_size,
                buffer.as_ptr().cast(),
                buffer.len() as u64,
            )
        };
        crate::result::check(res)
    }

    /// Sets the overlay screenshot thumbnail data.
    pub fn set_overlay_screenshot_thumbnail_data(
        &self,
        file_id: &sys::CapsAlbumFileId,
        image: &[u8],
    ) -> crate::Result<()> {
        // and the guard is open.
        let res = unsafe {
            sys::capscSetOverlayScreenShotThumbnailData(
                file_id,
                image.as_ptr().cast(),
                image.len() as u64,
            )
        };
        crate::result::check(res)
    }

    /// Sets the overlay movie thumbnail data.
    pub fn set_overlay_movie_thumbnail_data(
        &self,
        file_id: &sys::CapsAlbumFileId,
        image: &[u8],
    ) -> crate::Result<()> {
        // and the guard is open.
        let res = unsafe {
            sys::capscSetOverlayMovieThumbnailData(
                file_id,
                image.as_ptr().cast(),
                image.len() as u64,
            )
        };
        crate::result::check(res)
    }

    /// Opens an album movie read stream.
    pub fn open_album_movie_read_stream(
        &self,
        file_id: &sys::CapsAlbumFileId,
    ) -> crate::Result<u64> {
        let mut stream: u64 = 0;
        // is open.
        let res = unsafe { sys::capscOpenAlbumMovieReadStream(&mut stream, file_id) };
        crate::result::check(res)?;
        Ok(stream)
    }

    /// Closes an album movie stream.
    pub fn close_album_movie_stream(&self, stream: u64) -> crate::Result<()> {
        let res = unsafe { sys::capscCloseAlbumMovieStream(stream) };
        crate::result::check(res)
    }

    /// Gets the size of an album movie stream.
    pub fn album_movie_stream_size(&self, stream: u64) -> crate::Result<u64> {
        let mut size: u64 = 0;
        let res = unsafe { sys::capscGetAlbumMovieStreamSize(stream, &mut size) };
        crate::result::check(res)?;
        Ok(size)
    }

    /// Reads movie data from an album movie read stream.
    ///
    /// Returns the actual read size.
    pub fn read_movie_data_from_album_movie_read_stream(
        &self,
        stream: u64,
        offset: u64,
        buffer: &mut [u8],
    ) -> crate::Result<u64> {
        let mut actual: u64 = 0;
        // and the guard is open.
        let res = unsafe {
            sys::capscReadMovieDataFromAlbumMovieReadStream(
                stream,
                offset,
                buffer.as_mut_ptr().cast(),
                buffer.len(),
                &mut actual,
            )
        };
        crate::result::check(res)?;
        Ok(actual)
    }

    /// Gets the broken reason of an album movie read stream.
    pub fn album_movie_read_stream_broken_reason(&self, stream: u64) -> crate::Result<()> {
        let res = unsafe { sys::capscGetAlbumMovieReadStreamBrokenReason(stream) };
        crate::result::check(res)
    }

    /// Gets the image data size of an album movie read stream.
    pub fn album_movie_read_stream_image_data_size(
        &self,
        stream: u64,
    ) -> crate::Result<u64> {
        let mut size: u64 = 0;
        let res = unsafe {
            sys::capscGetAlbumMovieReadStreamImageDataSize(stream, &mut size)
        };
        crate::result::check(res)?;
        Ok(size)
    }

    /// Reads image data from an album movie read stream.
    ///
    /// Returns the actual read size.
    pub fn read_image_data_from_album_movie_read_stream(
        &self,
        stream: u64,
        offset: u64,
        buffer: &mut [u8],
    ) -> crate::Result<u64> {
        let mut actual: u64 = 0;
        // and the guard is open.
        let res = unsafe {
            sys::capscReadImageDataFromAlbumMovieReadStream(
                stream,
                offset,
                buffer.as_mut_ptr().cast(),
                buffer.len(),
                &mut actual,
            )
        };
        crate::result::check(res)?;
        Ok(actual)
    }

    /// Reads the file attribute of an album movie read stream.
    pub fn read_file_attribute_from_album_movie_read_stream(
        &self,
        stream: u64,
    ) -> crate::Result<sys::CapsScreenShotAttribute> {
        let mut attr: sys::CapsScreenShotAttribute = unsafe { mem::zeroed() };
        let res = unsafe {
            sys::capscReadFileAttributeFromAlbumMovieReadStream(stream, &mut attr)
        };
        crate::result::check(res)?;
        Ok(attr)
    }

    /// Opens an album movie write stream.
    pub fn open_album_movie_write_stream(
        &self,
        file_id: &sys::CapsAlbumFileId,
    ) -> crate::Result<u64> {
        let mut stream: u64 = 0;
        // is open.
        let res = unsafe { sys::capscOpenAlbumMovieWriteStream(&mut stream, file_id) };
        crate::result::check(res)?;
        Ok(stream)
    }

    /// Finishes an album movie write stream.
    pub fn finish_album_movie_write_stream(&self, stream: u64) -> crate::Result<()> {
        let res = unsafe { sys::capscFinishAlbumMovieWriteStream(stream) };
        crate::result::check(res)
    }

    /// Commits an album movie write stream.
    pub fn commit_album_movie_write_stream(&self, stream: u64) -> crate::Result<()> {
        let res = unsafe { sys::capscCommitAlbumMovieWriteStream(stream) };
        crate::result::check(res)
    }

    /// Discards an album movie write stream.
    pub fn discard_album_movie_write_stream(&self, stream: u64) -> crate::Result<()> {
        let res = unsafe { sys::capscDiscardAlbumMovieWriteStream(stream) };
        crate::result::check(res)
    }

    /// Discards an album movie write stream without deleting the temporary
    /// file.
    pub fn discard_album_movie_write_stream_no_delete(
        &self,
        stream: u64,
    ) -> crate::Result<()> {
        let res = unsafe { sys::capscDiscardAlbumMovieWriteStreamNoDelete(stream) };
        crate::result::check(res)
    }

    /// Commits an album movie write stream and returns the album entry.
    pub fn commit_album_movie_write_stream_ex(
        &self,
        stream: u64,
    ) -> crate::Result<sys::CapsAlbumEntry> {
        let mut entry: sys::CapsAlbumEntry = unsafe { mem::zeroed() };
        let res = unsafe {
            sys::capscCommitAlbumMovieWriteStreamEx(stream, &mut entry)
        };
        crate::result::check(res)?;
        Ok(entry)
    }

    /// Starts the album movie write stream data section.
    pub fn start_album_movie_write_stream_data_section(&self, stream: u64) -> crate::Result<()> {
        let res = unsafe { sys::capscStartAlbumMovieWriteStreamDataSection(stream) };
        crate::result::check(res)
    }

    /// Ends the album movie write stream data section.
    pub fn end_album_movie_write_stream_data_section(&self, stream: u64) -> crate::Result<()> {
        let res = unsafe { sys::capscEndAlbumMovieWriteStreamDataSection(stream) };
        crate::result::check(res)
    }

    /// Starts the album movie write stream meta section.
    pub fn start_album_movie_write_stream_meta_section(&self, stream: u64) -> crate::Result<()> {
        let res = unsafe { sys::capscStartAlbumMovieWriteStreamMetaSection(stream) };
        crate::result::check(res)
    }

    /// Ends the album movie write stream meta section.
    pub fn end_album_movie_write_stream_meta_section(&self, stream: u64) -> crate::Result<()> {
        let res = unsafe { sys::capscEndAlbumMovieWriteStreamMetaSection(stream) };
        crate::result::check(res)
    }

    /// Reads data from an album movie write stream.
    ///
    /// Returns the actual read size.
    pub fn read_data_from_album_movie_write_stream(
        &self,
        stream: u64,
        offset: u64,
        buffer: &mut [u8],
    ) -> crate::Result<u64> {
        let mut actual: u64 = 0;
        // and the guard is open.
        let res = unsafe {
            sys::capscReadDataFromAlbumMovieWriteStream(
                stream,
                offset,
                buffer.as_mut_ptr().cast(),
                buffer.len() as u64,
                &mut actual,
            )
        };
        crate::result::check(res)?;
        Ok(actual)
    }

    /// Writes data to an album movie write stream.
    pub fn write_data_to_album_movie_write_stream(
        &self,
        stream: u64,
        offset: u64,
        buffer: &[u8],
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::capscWriteDataToAlbumMovieWriteStream(
                stream,
                offset,
                buffer.as_ptr().cast(),
                buffer.len() as u64,
            )
        };
        crate::result::check(res)
    }

    /// Writes meta data to an album movie write stream.
    pub fn write_meta_to_album_movie_write_stream(
        &self,
        stream: u64,
        offset: u64,
        buffer: &[u8],
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::capscWriteMetaToAlbumMovieWriteStream(
                stream,
                offset,
                buffer.as_ptr().cast(),
                buffer.len() as u64,
            )
        };
        crate::result::check(res)
    }

    /// Gets the broken reason of an album movie write stream.
    pub fn album_movie_write_stream_broken_reason(&self, stream: u64) -> crate::Result<()> {
        let res = unsafe { sys::capscGetAlbumMovieWriteStreamBrokenReason(stream) };
        crate::result::check(res)
    }

    /// Gets the data size of an album movie write stream.
    pub fn album_movie_write_stream_data_size(&self, stream: u64) -> crate::Result<u64> {
        let mut size: u64 = 0;
        let res = unsafe {
            sys::capscGetAlbumMovieWriteStreamDataSize(stream, &mut size)
        };
        crate::result::check(res)?;
        Ok(size)
    }

    /// Sets the data size of an album movie write stream.
    pub fn set_album_movie_write_stream_data_size(
        &self,
        stream: u64,
        size: u64,
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::capscSetAlbumMovieWriteStreamDataSize(stream, size)
        };
        crate::result::check(res)
    }
}

impl Drop for Capsc {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `caps:c` service.
        unsafe {
            sys::capscExit();
        }
        CAPSC_OPEN.release();
    }
}

/// An exclusive guard for the global `caps:dc` service.
pub struct Capsdc {
    _private: (),
}

impl Capsdc {
    /// Initializes the `caps:dc` service.
    ///
    /// Returns `None` when another [`Capsdc`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !CAPSDC_OPEN.acquire()
        {
            return Ok(None);
        }
        // SAFETY: this process holds the only `caps:dc` guard.
        let res = unsafe { sys::capsdcInitialize() };
        if let Err(err) = crate::result::check(res) {
            CAPSDC_OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Decodes a JPEG image into RGBX.
    pub fn decode_jpeg(
        &self,
        width: u32,
        height: u32,
        opts: &sys::CapsScreenShotDecodeOption,
        jpeg: &[u8],
        out_image: &mut [u8],
    ) -> crate::Result<()> {
        // length, and the guard is open.
        let res = unsafe {
            sys::capsdcDecodeJpeg(
                width,
                height,
                opts,
                jpeg.as_ptr().cast(),
                jpeg.len(),
                out_image.as_mut_ptr().cast(),
                out_image.len(),
            )
        };
        crate::result::check(res)
    }

    /// Shrinks a JPEG image by 2.
    ///
    /// Returns the resulting JPEG size.
    pub fn shrink_jpeg(
        &self,
        width: u32,
        height: u32,
        opts: &sys::CapsScreenShotDecodeOption,
        jpeg: &[u8],
        out_jpeg: &mut [u8],
    ) -> crate::Result<u64> {
        let mut result_size: u64 = 0;
        // length, `result_size` is writable, and the guard is open.
        let res = unsafe {
            sys::capsdcShrinkJpeg(
                width,
                height,
                opts,
                jpeg.as_ptr().cast(),
                jpeg.len(),
                out_jpeg.as_mut_ptr().cast(),
                out_jpeg.len(),
                &mut result_size,
            )
        };
        crate::result::check(res)?;
        Ok(result_size)
    }

    /// Shrinks a JPEG image to the scaled dimensions and quality.
    ///
    /// Returns the resulting JPEG size.
    pub fn shrink_jpeg_ex(
        &self,
        scaled_width: u32,
        scaled_height: u32,
        jpeg_quality: u32,
        opts: &sys::CapsScreenShotDecodeOption,
        jpeg: &[u8],
        out_jpeg: &mut [u8],
    ) -> crate::Result<u64> {
        let mut result_size: u64 = 0;
        // length, `result_size` is writable, and the guard is open.
        let res = unsafe {
            sys::capsdcShrinkJpegEx(
                scaled_width,
                scaled_height,
                jpeg_quality,
                opts,
                jpeg.as_ptr().cast(),
                jpeg.len(),
                out_jpeg.as_mut_ptr().cast(),
                out_jpeg.len(),
                &mut result_size,
            )
        };
        crate::result::check(res)?;
        Ok(result_size)
    }
}

impl Drop for Capsdc {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `caps:dc` service.
        unsafe {
            sys::capsdcExit();
        }
        CAPSDC_OPEN.release();
    }
}

/// An exclusive guard for the global `caps:sc` service.
pub struct Capssc {
    _private: (),
}

impl Capssc {
    /// Initializes the `caps:sc` service.
    ///
    /// Returns `None` when another [`Capssc`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !CAPSSC_OPEN.acquire()
        {
            return Ok(None);
        }
        // SAFETY: this process holds the only `caps:sc` guard.
        let res = unsafe { sys::capsscInitialize() };
        if let Err(err) = crate::result::check(res) {
            CAPSSC_OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Captures a raw image with a timeout.
    pub fn capture_raw_image_with_timeout(
        &self,
        buf: &mut [u8],
        layer_stack: sys::ViLayerStack,
        width: u64,
        height: u64,
        buffer_count: i64,
        buffer_index: i64,
        timeout: i64,
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::capsscCaptureRawImageWithTimeout(
                buf.as_mut_ptr().cast(),
                buf.len(),
                layer_stack,
                width,
                height,
                buffer_count,
                buffer_index,
                timeout,
            )
        };
        crate::result::check(res)
    }

    /// Opens a raw screenshot read stream.
    ///
    /// Returns the size, width, and height.
    pub fn open_raw_screenshot_read_stream(
        &self,
        layer_stack: sys::ViLayerStack,
        timeout: i64,
    ) -> crate::Result<(u64, u64, u64)> {
        let mut size: u64 = 0;
        let mut width: u64 = 0;
        let mut height: u64 = 0;
        let res = unsafe {
            sys::capsscOpenRawScreenShotReadStream(
                &mut size,
                &mut width,
                &mut height,
                layer_stack,
                timeout,
            )
        };
        crate::result::check(res)?;
        Ok((size, width, height))
    }

    /// Closes the raw screenshot read stream.
    pub fn close_raw_screenshot_read_stream(&self) -> crate::Result<()> {
        let res = unsafe { sys::capsscCloseRawScreenShotReadStream() };
        crate::result::check(res)
    }

    /// Reads raw screenshot data into `buf`.
    ///
    /// Returns the number of bytes read.
    pub fn read_raw_screenshot_read_stream(
        &self,
        buf: &mut [u8],
        offset: u64,
    ) -> crate::Result<u64> {
        let mut bytes_read: u64 = 0;
        // and the guard is open.
        let res = unsafe {
            sys::capsscReadRawScreenShotReadStream(
                &mut bytes_read,
                buf.as_mut_ptr().cast(),
                buf.len(),
                offset,
            )
        };
        crate::result::check(res)?;
        Ok(bytes_read)
    }

    /// Captures a JPEG screenshot into `jpeg_buf`.
    ///
    /// Returns the JPEG size.
    pub fn capture_jpeg_screenshot(
        &self,
        jpeg_buf: &mut [u8],
        layer_stack: sys::ViLayerStack,
        timeout: i64,
    ) -> crate::Result<u64> {
        let mut jpeg_size: u64 = 0;
        // writable, and the guard is open.
        let res = unsafe {
            sys::capsscCaptureJpegScreenShot(
                &mut jpeg_size,
                jpeg_buf.as_mut_ptr().cast(),
                jpeg_buf.len(),
                layer_stack,
                timeout,
            )
        };
        crate::result::check(res)?;
        Ok(jpeg_size)
    }
}

impl Drop for Capssc {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `caps:sc` service.
        unsafe {
            sys::capsscExit();
        }
        CAPSSC_OPEN.release();
    }
}

/// An exclusive guard for the global `caps:su` service.
pub struct Capssu {
    _private: (),
}

impl Capssu {
    /// Initializes the `caps:su` service.
    ///
    /// Returns `None` when another [`Capssu`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !CAPSSU_OPEN.acquire()
        {
            return Ok(None);
        }
        // SAFETY: this process holds the only `caps:su` guard.
        let res = unsafe { sys::capssuInitialize() };
        if let Err(err) = crate::result::check(res) {
            CAPSSU_OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Saves a screenshot.
    pub fn save_screenshot(
        &self,
        buffer: &[u8],
        reportoption: sys::AlbumReportOption,
        orientation: sys::AlbumImageOrientation,
    ) -> crate::Result<sys::CapsApplicationAlbumEntry> {
        let mut out: sys::CapsApplicationAlbumEntry = unsafe { mem::zeroed() };
        // and the guard is open.
        let res = unsafe {
            sys::capssuSaveScreenShot(
                buffer.as_ptr().cast(),
                buffer.len(),
                reportoption,
                orientation,
                &mut out,
            )
        };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Saves a screenshot with user data.
    pub fn save_screenshot_with_user_data(
        &self,
        buffer: &[u8],
        reportoption: sys::AlbumReportOption,
        orientation: sys::AlbumImageOrientation,
        userdata: Option<&[u8]>,
    ) -> crate::Result<sys::CapsApplicationAlbumEntry> {
        let mut out: sys::CapsApplicationAlbumEntry = unsafe { mem::zeroed() };
        let (ptr, len) = match userdata {
            Some(data) => (data.as_ptr().cast(), data.len()),
            None => (core::ptr::null(), 0),
        };
        // `len`, `out` is writable, and the guard is open.
        let res = unsafe {
            sys::capssuSaveScreenShotWithUserData(
                buffer.as_ptr().cast(),
                buffer.len(),
                reportoption,
                orientation,
                ptr,
                len,
                &mut out,
            )
        };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Saves a screenshot with user ids.
    pub fn save_screenshot_with_user_ids(
        &self,
        buffer: &[u8],
        reportoption: sys::AlbumReportOption,
        orientation: sys::AlbumImageOrientation,
        uids: &[sys::AccountUid],
    ) -> crate::Result<sys::CapsApplicationAlbumEntry> {
        let mut out: sys::CapsApplicationAlbumEntry = unsafe { mem::zeroed() };
        let count = uids.len().min(8);
        let ptr = if count == 0 {
            core::ptr::null()
        } else {
            uids.as_ptr()
        };
        // `count` entries, `out` is writable, and the guard is open.
        let res = unsafe {
            sys::capssuSaveScreenShotWithUserIds(
                buffer.as_ptr().cast(),
                buffer.len(),
                reportoption,
                orientation,
                ptr,
                count,
                &mut out,
            )
        };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Saves a screenshot with an explicit attribute.
    pub fn save_screenshot_ex0(
        &self,
        buffer: &[u8],
        attr: &sys::CapsScreenShotAttribute,
        reportoption: sys::AlbumReportOption,
    ) -> crate::Result<sys::CapsApplicationAlbumEntry> {
        let mut out: sys::CapsApplicationAlbumEntry = unsafe { mem::zeroed() };
        // the guard is open.
        let res = unsafe {
            sys::capssuSaveScreenShotEx0(
                buffer.as_ptr().cast(),
                buffer.len(),
                attr,
                reportoption,
                &mut out,
            )
        };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Saves a screenshot with an explicit attribute and application data.
    pub fn save_screenshot_ex1(
        &self,
        buffer: &[u8],
        attr: &sys::CapsScreenShotAttribute,
        reportoption: sys::AlbumReportOption,
        appdata: &mut sys::CapsApplicationData,
    ) -> crate::Result<sys::CapsApplicationAlbumEntry> {
        let mut out: sys::CapsApplicationAlbumEntry = unsafe { mem::zeroed() };
        // SAFETY: `buffer` and `attr` are readable, `appdata` and `out` are
        // writable, and the guard is open.
        let res = unsafe {
            sys::capssuSaveScreenShotEx1(
                buffer.as_ptr().cast(),
                buffer.len(),
                attr,
                reportoption,
                appdata,
                &mut out,
            )
        };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Saves a screenshot with an explicit attribute and user id list.
    pub fn save_screenshot_ex2(
        &self,
        buffer: &[u8],
        attr: &sys::CapsScreenShotAttribute,
        reportoption: sys::AlbumReportOption,
        list: &mut sys::CapsUserIdList,
    ) -> crate::Result<sys::CapsApplicationAlbumEntry> {
        let mut out: sys::CapsApplicationAlbumEntry = unsafe { mem::zeroed() };
        // SAFETY: `buffer` and `attr` are readable, `list` and `out` are
        // writable, and the guard is open.
        let res = unsafe {
            sys::capssuSaveScreenShotEx2(
                buffer.as_ptr().cast(),
                buffer.len(),
                attr,
                reportoption,
                list,
                &mut out,
            )
        };
        crate::result::check(res)?;
        Ok(out)
    }
}

impl Drop for Capssu {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `caps:su` service.
        unsafe {
            sys::capssuExit();
        }
        CAPSSU_OPEN.release();
    }
}

/// An exclusive guard for the global `caps:u` service.
pub struct Capsu {
    _private: (),
}

impl Capsu {
    /// Initializes the `caps:u` service.
    ///
    /// Returns `None` when another [`Capsu`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !CAPSU_OPEN.acquire()
        {
            return Ok(None);
        }
        // SAFETY: this process holds the only `caps:u` guard.
        let res = unsafe { sys::capsuInitialize() };
        if let Err(err) = crate::result::check(res) {
            CAPSU_OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Lists application album file entries.
    ///
    /// Returns the total number of output entries.
    pub fn album_file_list_deprecated1(
        &self,
        entries: &mut [sys::CapsApplicationAlbumFileEntry],
        content_type: sys::CapsContentType,
        start_datetime: Option<&sys::CapsAlbumFileDateTime>,
        end_datetime: Option<&sys::CapsAlbumFileDateTime>,
    ) -> crate::Result<usize> {
        let count = entries.len().min(i32::MAX as usize) as sys::s32;
        let mut total: sys::s32 = 0;
        let start = start_datetime.map_or(core::ptr::null(), |v| v as *const _);
        let end = end_datetime.map_or(core::ptr::null(), |v| v as *const _);
        // are readable when set, `total` is writable, and the guard is open.
        let res = unsafe {
            sys::capsuGetAlbumFileListDeprecated1(
                entries.as_mut_ptr(),
                count,
                content_type,
                start,
                end,
                &mut total,
            )
        };
        crate::result::check(res)?;
        Ok(total.max(0) as usize)
    }

    /// Lists application album file entries for `uid`.
    ///
    /// Returns the total number of output entries.
    pub fn album_file_list_deprecated2(
        &self,
        entries: &mut [sys::CapsApplicationAlbumFileEntry],
        content_type: sys::CapsContentType,
        start_datetime: Option<&sys::CapsAlbumFileDateTime>,
        end_datetime: Option<&sys::CapsAlbumFileDateTime>,
        uid: sys::AccountUid,
    ) -> crate::Result<usize> {
        let count = entries.len().min(i32::MAX as usize) as sys::s32;
        let mut total: sys::s32 = 0;
        let start = start_datetime.map_or(core::ptr::null(), |v| v as *const _);
        let end = end_datetime.map_or(core::ptr::null(), |v| v as *const _);
        // are readable when set, `total` is writable, and the guard is open.
        let res = unsafe {
            sys::capsuGetAlbumFileListDeprecated2(
                entries.as_mut_ptr(),
                count,
                content_type,
                start,
                end,
                uid,
                &mut total,
            )
        };
        crate::result::check(res)?;
        Ok(total.max(0) as usize)
    }

    /// Lists application album entries.
    ///
    /// Returns the total number of output entries.
    pub fn album_file_list3(
        &self,
        entries: &mut [sys::CapsApplicationAlbumEntry],
        content_type: sys::CapsContentType,
        start_datetime: Option<&sys::CapsAlbumFileDateTime>,
        end_datetime: Option<&sys::CapsAlbumFileDateTime>,
    ) -> crate::Result<usize> {
        let count = entries.len().min(i32::MAX as usize) as sys::s32;
        let mut total: sys::s32 = 0;
        let start = start_datetime.map_or(core::ptr::null(), |v| v as *const _);
        let end = end_datetime.map_or(core::ptr::null(), |v| v as *const _);
        // are readable when set, `total` is writable, and the guard is open.
        let res = unsafe {
            sys::capsuGetAlbumFileList3(
                entries.as_mut_ptr(),
                count,
                content_type,
                start,
                end,
                &mut total,
            )
        };
        crate::result::check(res)?;
        Ok(total.max(0) as usize)
    }

    /// Lists application album entries for `uid`.
    ///
    /// Returns the total number of output entries.
    pub fn album_file_list4(
        &self,
        entries: &mut [sys::CapsApplicationAlbumEntry],
        content_type: sys::CapsContentType,
        start_datetime: Option<&sys::CapsAlbumFileDateTime>,
        end_datetime: Option<&sys::CapsAlbumFileDateTime>,
        uid: sys::AccountUid,
    ) -> crate::Result<usize> {
        let count = entries.len().min(i32::MAX as usize) as sys::s32;
        let mut total: sys::s32 = 0;
        let start = start_datetime.map_or(core::ptr::null(), |v| v as *const _);
        let end = end_datetime.map_or(core::ptr::null(), |v| v as *const _);
        // are readable when set, `total` is writable, and the guard is open.
        let res = unsafe {
            sys::capsuGetAlbumFileList4(
                entries.as_mut_ptr(),
                count,
                content_type,
                start,
                end,
                uid,
                &mut total,
            )
        };
        crate::result::check(res)?;
        Ok(total.max(0) as usize)
    }

    /// Deletes an application album file.
    pub fn delete_album_file(
        &self,
        content_type: sys::CapsContentType,
        entry: &sys::CapsApplicationAlbumFileEntry,
    ) -> crate::Result<()> {
        let res = unsafe { sys::capsuDeleteAlbumFile(content_type, entry) };
        crate::result::check(res)
    }

    /// Gets the size of an application album file.
    pub fn album_file_size(
        &self,
        entry: &sys::CapsApplicationAlbumFileEntry,
    ) -> crate::Result<u64> {
        let mut size: u64 = 0;
        // open.
        let res = unsafe { sys::capsuGetAlbumFileSize(entry, &mut size) };
        crate::result::check(res)?;
        Ok(size)
    }

    /// Loads an application screenshot image.
    ///
    /// Returns the width, height, attribute, and user data size.
    pub fn load_album_screenshot_image(
        &self,
        entry: &sys::CapsApplicationAlbumFileEntry,
        option: &sys::CapsScreenShotDecodeOption,
        userdata: &mut [u8],
        image: &mut [u8],
        workbuf: &mut [u8],
    ) -> crate::Result<(i32, i32, sys::CapsScreenShotAttributeForApplication, u32)> {
        let mut width: sys::s32 = 0;
        let mut height: sys::s32 = 0;
        let mut attr: sys::CapsScreenShotAttributeForApplication =
            unsafe { mem::zeroed() };
        let mut userdata_size: u32 = 0;
        // writable for their lengths, and the guard is open.
        let res = unsafe {
            sys::capsuLoadAlbumScreenShotImage(
                &mut width,
                &mut height,
                &mut attr,
                userdata.as_mut_ptr().cast(),
                userdata.len(),
                &mut userdata_size,
                image.as_mut_ptr().cast(),
                image.len(),
                workbuf.as_mut_ptr().cast(),
                workbuf.len(),
                entry,
                option,
            )
        };
        crate::result::check(res)?;
        Ok((width, height, attr, userdata_size))
    }

    /// Loads an application screenshot thumbnail image.
    ///
    /// Returns the width, height, attribute, and user data size.
    pub fn load_album_screenshot_thumbnail_image(
        &self,
        entry: &sys::CapsApplicationAlbumFileEntry,
        option: &sys::CapsScreenShotDecodeOption,
        userdata: &mut [u8],
        image: &mut [u8],
        workbuf: &mut [u8],
    ) -> crate::Result<(i32, i32, sys::CapsScreenShotAttributeForApplication, u32)> {
        let mut width: sys::s32 = 0;
        let mut height: sys::s32 = 0;
        let mut attr: sys::CapsScreenShotAttributeForApplication =
            unsafe { mem::zeroed() };
        let mut userdata_size: u32 = 0;
        // writable for their lengths, and the guard is open.
        let res = unsafe {
            sys::capsuLoadAlbumScreenShotThumbnailImage(
                &mut width,
                &mut height,
                &mut attr,
                userdata.as_mut_ptr().cast(),
                userdata.len(),
                &mut userdata_size,
                image.as_mut_ptr().cast(),
                image.len(),
                workbuf.as_mut_ptr().cast(),
                workbuf.len(),
                entry,
                option,
            )
        };
        crate::result::check(res)?;
        Ok((width, height, attr, userdata_size))
    }

    /// Prechecks whether contents can be created.
    pub fn precheck_to_create_contents(
        &self,
        content_type: sys::CapsContentType,
        unk: u64,
    ) -> crate::Result<()> {
        let res = unsafe { sys::capsuPrecheckToCreateContents(content_type, unk) };
        crate::result::check(res)
    }

    /// Opens an application album movie stream.
    pub fn open_album_movie_stream(
        &self,
        entry: &sys::CapsApplicationAlbumFileEntry,
    ) -> crate::Result<u64> {
        let mut stream: u64 = 0;
        // is open.
        let res = unsafe { sys::capsuOpenAlbumMovieStream(&mut stream, entry) };
        crate::result::check(res)?;
        Ok(stream)
    }

    /// Closes an application album movie stream.
    pub fn close_album_movie_stream(&self, stream: u64) -> crate::Result<()> {
        let res = unsafe { sys::capsuCloseAlbumMovieStream(stream) };
        crate::result::check(res)
    }

    /// Gets the size of an application album movie stream.
    pub fn album_movie_stream_size(&self, stream: u64) -> crate::Result<u64> {
        let mut size: u64 = 0;
        let res = unsafe { sys::capsuGetAlbumMovieStreamSize(stream, &mut size) };
        crate::result::check(res)?;
        Ok(size)
    }

    /// Reads an application album movie stream.
    ///
    /// Returns the actual read size.
    pub fn read_album_movie_stream(
        &self,
        stream: u64,
        offset: i64,
        buffer: &mut [u8],
    ) -> crate::Result<u64> {
        let mut actual: u64 = 0;
        // and the guard is open.
        let res = unsafe {
            sys::capsuReadAlbumMovieStream(
                stream,
                offset,
                buffer.as_mut_ptr().cast(),
                buffer.len(),
                &mut actual,
            )
        };
        crate::result::check(res)?;
        Ok(actual)
    }

    /// Gets the broken reason of an application album movie stream.
    pub fn album_movie_stream_broken_reason(&self, stream: u64) -> crate::Result<()> {
        let res = unsafe { sys::capsuGetAlbumMovieStreamBrokenReason(stream) };
        crate::result::check(res)
    }
}

impl Drop for Capsu {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `caps:u` service.
        unsafe {
            sys::capsuExit();
        }
        CAPSU_OPEN.release();
    }
}
