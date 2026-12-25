//! Content manager service wrappers from `switch/services/ncm.h`.
//!
//! [`Ncm`] is an exclusive guard for the global `ncm` service.
//! [`ContentStorage`] and [`ContentMetaDatabase`] wrap child sessions and close
//! them in `Drop`.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::ncm::Ncm;
//!
//! let ncm = Ncm::open()?.expect("ncm already open");
//! let mut cs = ncm.open_content_storage(nxrs_sys::NcmStorageId_NcmStorageId_SdCard)?;
//! let count = cs.content_count()?;
//! # let _ = count;
//! # Ok::<(), nxrs::Error>(())
//! ```

use core::ffi::CStr;
use core::marker::PhantomData;
use core::mem;
use crate::guard::Guard;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

/// An exclusive guard for the global `ncm` service.
pub struct Ncm {
    _private: (),
}

impl Ncm {
    /// Initializes the `ncm` service.
    ///
    /// Returns `None` when another [`Ncm`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !OPEN.acquire()
        {
            return Ok(None);
        }
        // SAFETY: this process holds the only `ncm` guard.
        let res = unsafe { sys::ncmInitialize() };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Creates the content storage for `storage_id`.
    pub fn create_content_storage(&self, storage_id: sys::NcmStorageId) -> crate::Result<()> {
        let res = unsafe { sys::ncmCreateContentStorage(storage_id) };
        crate::result::check(res)
    }

    /// Creates the content meta database for `storage_id`.
    pub fn create_content_meta_database(
        &self,
        storage_id: sys::NcmStorageId,
    ) -> crate::Result<()> {
        let res = unsafe { sys::ncmCreateContentMetaDatabase(storage_id) };
        crate::result::check(res)
    }

    /// Verifies the content storage for `storage_id`.
    pub fn verify_content_storage(&self, storage_id: sys::NcmStorageId) -> crate::Result<()> {
        let res = unsafe { sys::ncmVerifyContentStorage(storage_id) };
        crate::result::check(res)
    }

    /// Verifies the content meta database for `storage_id`.
    pub fn verify_content_meta_database(
        &self,
        storage_id: sys::NcmStorageId,
    ) -> crate::Result<()> {
        let res = unsafe { sys::ncmVerifyContentMetaDatabase(storage_id) };
        crate::result::check(res)
    }

    /// Opens the content storage for `storage_id`.
    pub fn open_content_storage(
        &self,
        storage_id: sys::NcmStorageId,
    ) -> crate::Result<ContentStorage<'_>> {
        let mut raw: sys::NcmContentStorage = unsafe { mem::zeroed() };
        let res = unsafe { sys::ncmOpenContentStorage(&mut raw, storage_id) };
        crate::result::check(res)?;
        Ok(ContentStorage {
            raw,
            _guard: PhantomData,
        })
    }

    /// Opens the content meta database for `storage_id`.
    pub fn open_content_meta_database(
        &self,
        storage_id: sys::NcmStorageId,
    ) -> crate::Result<ContentMetaDatabase<'_>> {
        let mut raw: sys::NcmContentMetaDatabase = unsafe { mem::zeroed() };
        let res = unsafe { sys::ncmOpenContentMetaDatabase(&mut raw, storage_id) };
        crate::result::check(res)?;
        Ok(ContentMetaDatabase {
            raw,
            _guard: PhantomData,
        })
    }

    /// Closes the content storage forcibly.
    pub fn close_content_storage_forcibly(
        &self,
        storage_id: sys::NcmStorageId,
    ) -> crate::Result<()> {
        let res = unsafe { sys::ncmCloseContentStorageForcibly(storage_id) };
        crate::result::check(res)
    }

    /// Closes the content meta database forcibly.
    pub fn close_content_meta_database_forcibly(
        &self,
        storage_id: sys::NcmStorageId,
    ) -> crate::Result<()> {
        let res = unsafe { sys::ncmCloseContentMetaDatabaseForcibly(storage_id) };
        crate::result::check(res)
    }

    /// Cleans the content meta database for `storage_id`.
    pub fn cleanup_content_meta_database(
        &self,
        storage_id: sys::NcmStorageId,
    ) -> crate::Result<()> {
        let res = unsafe { sys::ncmCleanupContentMetaDatabase(storage_id) };
        crate::result::check(res)
    }

    /// Activates the content storage for `storage_id`.
    pub fn activate_content_storage(
        &self,
        storage_id: sys::NcmStorageId,
    ) -> crate::Result<()> {
        let res = unsafe { sys::ncmActivateContentStorage(storage_id) };
        crate::result::check(res)
    }

    /// Inactivates the content storage for `storage_id`.
    pub fn inactivate_content_storage(
        &self,
        storage_id: sys::NcmStorageId,
    ) -> crate::Result<()> {
        let res = unsafe { sys::ncmInactivateContentStorage(storage_id) };
        crate::result::check(res)
    }

    /// Activates the content meta database for `storage_id`.
    pub fn activate_content_meta_database(
        &self,
        storage_id: sys::NcmStorageId,
    ) -> crate::Result<()> {
        let res = unsafe { sys::ncmActivateContentMetaDatabase(storage_id) };
        crate::result::check(res)
    }

    /// Inactivates the content meta database for `storage_id`.
    pub fn inactivate_content_meta_database(
        &self,
        storage_id: sys::NcmStorageId,
    ) -> crate::Result<()> {
        let res = unsafe { sys::ncmInactivateContentMetaDatabase(storage_id) };
        crate::result::check(res)
    }

    /// Invalidates the rights id cache.
    pub fn invalidate_rights_id_cache(&self) -> crate::Result<()> {
        let res = unsafe { sys::ncmInvalidateRightsIdCache() };
        crate::result::check(res)
    }

    /// Activates the FS content storage for `fs_storage_id`.
    pub fn activate_fs_content_storage(
        &self,
        fs_storage_id: sys::FsContentStorageId,
    ) -> crate::Result<()> {
        let res = unsafe { sys::ncmActivateFsContentStorage(fs_storage_id) };
        crate::result::check(res)
    }
}

impl Drop for Ncm {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `ncm` service.
        unsafe {
            sys::ncmExit();
        }
        OPEN.release();
    }
}

/// A content storage child session.
pub struct ContentStorage<'a> {
    raw: sys::NcmContentStorage,
    _guard: PhantomData<&'a Ncm>,
}

impl ContentStorage<'_> {
    /// Generates a placeholder id.
    pub fn generate_placeholder_id(&mut self) -> crate::Result<sys::NcmPlaceHolderId> {
        let mut id: sys::NcmPlaceHolderId = unsafe { mem::zeroed() };
        let res = unsafe { sys::ncmContentStorageGeneratePlaceHolderId(&mut self.raw, &mut id) };
        crate::result::check(res)?;
        Ok(id)
    }

    /// Creates a placeholder for `content_id`.
    pub fn create_placeholder(
        &mut self,
        content_id: &sys::NcmContentId,
        placeholder_id: &sys::NcmPlaceHolderId,
        size: i64,
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::ncmContentStorageCreatePlaceHolder(
                &mut self.raw,
                content_id,
                placeholder_id,
                size,
            )
        };
        crate::result::check(res)
    }

    /// Deletes the placeholder.
    pub fn delete_placeholder(
        &mut self,
        placeholder_id: &sys::NcmPlaceHolderId,
    ) -> crate::Result<()> {
        // open.
        let res = unsafe {
            sys::ncmContentStorageDeletePlaceHolder(&mut self.raw, placeholder_id)
        };
        crate::result::check(res)
    }

    /// Returns whether the placeholder exists.
    pub fn has_placeholder(
        &mut self,
        placeholder_id: &sys::NcmPlaceHolderId,
    ) -> crate::Result<bool> {
        let mut out = false;
        // content storage is open.
        let res = unsafe {
            sys::ncmContentStorageHasPlaceHolder(
                &mut self.raw,
                &mut out,
                placeholder_id,
            )
        };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Writes `data` into a placeholder at `offset`.
    pub fn write_placeholder(
        &mut self,
        placeholder_id: &sys::NcmPlaceHolderId,
        offset: u64,
        data: &[u8],
    ) -> crate::Result<()> {
        // length, and the content storage is open.
        let res = unsafe {
            sys::ncmContentStorageWritePlaceHolder(
                &mut self.raw,
                placeholder_id,
                offset,
                data.as_ptr().cast(),
                data.len(),
            )
        };
        crate::result::check(res)
    }

    /// Registers a placeholder as `content_id`.
    pub fn register(
        &mut self,
        content_id: &sys::NcmContentId,
        placeholder_id: &sys::NcmPlaceHolderId,
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::ncmContentStorageRegister(&mut self.raw, content_id, placeholder_id)
        };
        crate::result::check(res)
    }

    /// Deletes `content_id`.
    pub fn delete(&mut self, content_id: &sys::NcmContentId) -> crate::Result<()> {
        let res = unsafe { sys::ncmContentStorageDelete(&mut self.raw, content_id) };
        crate::result::check(res)
    }

    /// Returns whether `content_id` exists.
    pub fn has(&mut self, content_id: &sys::NcmContentId) -> crate::Result<bool> {
        let mut out = false;
        // content storage is open.
        let res = unsafe {
            sys::ncmContentStorageHas(&mut self.raw, &mut out, content_id)
        };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the path for `content_id` into `out_path`.
    pub fn get_path(
        &mut self,
        out_path: &mut [u8],
        content_id: &sys::NcmContentId,
    ) -> crate::Result<()> {
        // readable, and the content storage is open.
        let res = unsafe {
            sys::ncmContentStorageGetPath(
                &mut self.raw,
                out_path.as_mut_ptr().cast(),
                out_path.len(),
                content_id,
            )
        };
        crate::result::check(res)
    }

    /// Gets the path for `placeholder_id` into `out_path`.
    pub fn get_placeholder_path(
        &mut self,
        out_path: &mut [u8],
        placeholder_id: &sys::NcmPlaceHolderId,
    ) -> crate::Result<()> {
        // readable, and the content storage is open.
        let res = unsafe {
            sys::ncmContentStorageGetPlaceHolderPath(
                &mut self.raw,
                out_path.as_mut_ptr().cast(),
                out_path.len(),
                placeholder_id,
            )
        };
        crate::result::check(res)
    }

    /// Cleans all placeholders.
    pub fn cleanup_all_placeholder(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::ncmContentStorageCleanupAllPlaceHolder(&mut self.raw) };
        crate::result::check(res)
    }

    /// Lists placeholders into `out_ids`.
    ///
    /// Returns the output count.
    pub fn list_placeholder(
        &mut self,
        out_ids: &mut [sys::NcmPlaceHolderId],
    ) -> crate::Result<usize> {
        let count = out_ids.len().min(i32::MAX as usize) as sys::s32;
        let mut out_count: sys::s32 = 0;
        // writable, and the content storage is open.
        let res = unsafe {
            sys::ncmContentStorageListPlaceHolder(
                &mut self.raw,
                out_ids.as_mut_ptr(),
                count,
                &mut out_count,
            )
        };
        crate::result::check(res)?;
        Ok(out_count.max(0) as usize)
    }

    /// Gets the content count.
    pub fn content_count(&mut self) -> crate::Result<i32> {
        let mut count: sys::s32 = 0;
        let res = unsafe {
            sys::ncmContentStorageGetContentCount(&mut self.raw, &mut count)
        };
        crate::result::check(res)?;
        Ok(count)
    }

    /// Lists content ids into `out_ids`.
    ///
    /// Returns the output count.
    pub fn list_content_id(
        &mut self,
        out_ids: &mut [sys::NcmContentId],
        start_offset: i32,
    ) -> crate::Result<usize> {
        let count = out_ids.len().min(i32::MAX as usize) as sys::s32;
        let mut out_count: sys::s32 = 0;
        // writable, and the content storage is open.
        let res = unsafe {
            sys::ncmContentStorageListContentId(
                &mut self.raw,
                out_ids.as_mut_ptr(),
                count,
                &mut out_count,
                start_offset,
            )
        };
        crate::result::check(res)?;
        Ok(out_count.max(0) as usize)
    }

    /// Gets the size of `content_id`.
    pub fn size_from_content_id(
        &mut self,
        content_id: &sys::NcmContentId,
    ) -> crate::Result<i64> {
        let mut size: i64 = 0;
        // content storage is open.
        let res = unsafe {
            sys::ncmContentStorageGetSizeFromContentId(
                &mut self.raw,
                &mut size,
                content_id,
            )
        };
        crate::result::check(res)?;
        Ok(size)
    }

    /// Disables the content storage forcibly.
    pub fn disable_forcibly(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::ncmContentStorageDisableForcibly(&mut self.raw) };
        crate::result::check(res)
    }

    /// Reverts a placeholder to `old_content_id` and `new_content_id`.
    pub fn revert_to_placeholder(
        &mut self,
        placeholder_id: &sys::NcmPlaceHolderId,
        old_content_id: &sys::NcmContentId,
        new_content_id: &sys::NcmContentId,
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::ncmContentStorageRevertToPlaceHolder(
                &mut self.raw,
                placeholder_id,
                old_content_id,
                new_content_id,
            )
        };
        crate::result::check(res)
    }

    /// Sets the placeholder size.
    pub fn set_placeholder_size(
        &mut self,
        placeholder_id: &sys::NcmPlaceHolderId,
        size: i64,
    ) -> crate::Result<()> {
        // open.
        let res = unsafe {
            sys::ncmContentStorageSetPlaceHolderSize(&mut self.raw, placeholder_id, size)
        };
        crate::result::check(res)
    }

    /// Reads a content id file into `out_data`.
    pub fn read_content_id_file(
        &mut self,
        out_data: &mut [u8],
        content_id: &sys::NcmContentId,
        offset: i64,
    ) -> crate::Result<()> {
        // readable, and the content storage is open.
        let res = unsafe {
            sys::ncmContentStorageReadContentIdFile(
                &mut self.raw,
                out_data.as_mut_ptr().cast(),
                out_data.len(),
                content_id,
                offset,
            )
        };
        crate::result::check(res)
    }

    /// Gets the rights id from `placeholder_id`.
    pub fn rights_id_from_placeholder_id(
        &mut self,
        placeholder_id: &sys::NcmPlaceHolderId,
        attr: sys::FsContentAttributes,
    ) -> crate::Result<sys::NcmRightsId> {
        let mut rights: sys::NcmRightsId = unsafe { mem::zeroed() };
        // the content storage is open.
        let res = unsafe {
            sys::ncmContentStorageGetRightsIdFromPlaceHolderId(
                &mut self.raw,
                &mut rights,
                placeholder_id,
                attr,
            )
        };
        crate::result::check(res)?;
        Ok(rights)
    }

    /// Gets the rights id from `content_id`.
    pub fn rights_id_from_content_id(
        &mut self,
        content_id: &sys::NcmContentId,
        attr: sys::FsContentAttributes,
    ) -> crate::Result<sys::NcmRightsId> {
        let mut rights: sys::NcmRightsId = unsafe { mem::zeroed() };
        // content storage is open.
        let res = unsafe {
            sys::ncmContentStorageGetRightsIdFromContentId(
                &mut self.raw,
                &mut rights,
                content_id,
                attr,
            )
        };
        crate::result::check(res)?;
        Ok(rights)
    }

    /// Writes content data for debug.
    pub fn write_content_for_debug(
        &mut self,
        content_id: &sys::NcmContentId,
        offset: i64,
        data: &[u8],
    ) -> crate::Result<()> {
        // length, and the content storage is open.
        let res = unsafe {
            sys::ncmContentStorageWriteContentForDebug(
                &mut self.raw,
                content_id,
                offset,
                data.as_ptr().cast(),
                data.len(),
            )
        };
        crate::result::check(res)
    }

    /// Gets the free space size.
    pub fn free_space_size(&mut self) -> crate::Result<i64> {
        let mut size: i64 = 0;
        let res = unsafe {
            sys::ncmContentStorageGetFreeSpaceSize(&mut self.raw, &mut size)
        };
        crate::result::check(res)?;
        Ok(size)
    }

    /// Gets the total space size.
    pub fn total_space_size(&mut self) -> crate::Result<i64> {
        let mut size: i64 = 0;
        let res = unsafe {
            sys::ncmContentStorageGetTotalSpaceSize(&mut self.raw, &mut size)
        };
        crate::result::check(res)?;
        Ok(size)
    }

    /// Flushes the placeholder.
    pub fn flush_placeholder(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::ncmContentStorageFlushPlaceHolder(&mut self.raw) };
        crate::result::check(res)
    }

    /// Gets the size of `placeholder_id`.
    pub fn size_from_placeholder_id(
        &mut self,
        placeholder_id: &sys::NcmPlaceHolderId,
    ) -> crate::Result<i64> {
        let mut size: i64 = 0;
        // content storage is open.
        let res = unsafe {
            sys::ncmContentStorageGetSizeFromPlaceHolderId(
                &mut self.raw,
                &mut size,
                placeholder_id,
            )
        };
        crate::result::check(res)?;
        Ok(size)
    }

    /// Repairs invalid file attributes.
    pub fn repair_invalid_file_attribute(&mut self) -> crate::Result<()> {
        let res = unsafe {
            sys::ncmContentStorageRepairInvalidFileAttribute(&mut self.raw)
        };
        crate::result::check(res)
    }

    /// Gets the rights id from `placeholder_id` with a cache content id.
    pub fn rights_id_from_placeholder_id_with_cache(
        &mut self,
        placeholder_id: &sys::NcmPlaceHolderId,
        cache_content_id: &sys::NcmContentId,
        attr: sys::FsContentAttributes,
    ) -> crate::Result<sys::NcmRightsId> {
        let mut rights: sys::NcmRightsId = unsafe { mem::zeroed() };
        // content storage is open.
        let res = unsafe {
            sys::ncmContentStorageGetRightsIdFromPlaceHolderIdWithCache(
                &mut self.raw,
                &mut rights,
                placeholder_id,
                cache_content_id,
                attr,
            )
        };
        crate::result::check(res)?;
        Ok(rights)
    }

    /// Registers a path for `content_id`.
    pub fn register_path(
        &mut self,
        content_id: &sys::NcmContentId,
        path: &CStr,
    ) -> crate::Result<()> {
        // the content storage is open.
        let res = unsafe {
            sys::ncmContentStorageRegisterPath(&mut self.raw, content_id, path.as_ptr())
        };
        crate::result::check(res)
    }

    /// Clears the registered path.
    pub fn clear_registered_path(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::ncmContentStorageClearRegisteredPath(&mut self.raw) };
        crate::result::check(res)
    }

    /// Gets the program id for `content_id`.
    pub fn program_id(
        &mut self,
        content_id: &sys::NcmContentId,
        attr: sys::FsContentAttributes,
    ) -> crate::Result<u64> {
        let mut out: u64 = 0;
        // content storage is open.
        let res = unsafe {
            sys::ncmContentStorageGetProgramId(&mut self.raw, &mut out, content_id, attr)
        };
        crate::result::check(res)?;
        Ok(out)
    }
}

impl Drop for ContentStorage<'_> {
    fn drop(&mut self) {
        unsafe {
            sys::ncmContentStorageClose(&mut self.raw);
        }
    }
}

/// A content meta database child session.
pub struct ContentMetaDatabase<'a> {
    raw: sys::NcmContentMetaDatabase,
    _guard: PhantomData<&'a Ncm>,
}

impl ContentMetaDatabase<'_> {
    /// Sets an entry for `key`.
    pub fn set(
        &mut self,
        key: &sys::NcmContentMetaKey,
        data: &[u8],
    ) -> crate::Result<()> {
        // the database is open.
        let res = unsafe {
            sys::ncmContentMetaDatabaseSet(
                &mut self.raw,
                key,
                data.as_ptr().cast(),
                data.len() as u64,
            )
        };
        crate::result::check(res)
    }

    /// Gets an entry for `key` into `out_data`.
    ///
    /// Returns the output size.
    pub fn get(
        &mut self,
        key: &sys::NcmContentMetaKey,
        out_data: &mut [u8],
    ) -> crate::Result<u64> {
        let mut out_size: u64 = 0;
        // `out_size` is writable, and the database is open.
        let res = unsafe {
            sys::ncmContentMetaDatabaseGet(
                &mut self.raw,
                key,
                &mut out_size,
                out_data.as_mut_ptr().cast(),
                out_data.len() as u64,
            )
        };
        crate::result::check(res)?;
        Ok(out_size)
    }

    /// Removes the entry for `key`.
    pub fn remove(&mut self, key: &sys::NcmContentMetaKey) -> crate::Result<()> {
        let res = unsafe { sys::ncmContentMetaDatabaseRemove(&mut self.raw, key) };
        crate::result::check(res)
    }

    /// Gets the content id by `type` for `key`.
    pub fn content_id_by_type(
        &mut self,
        key: &sys::NcmContentMetaKey,
        content_type: sys::NcmContentType,
    ) -> crate::Result<sys::NcmContentId> {
        let mut out: sys::NcmContentId = unsafe { mem::zeroed() };
        // open.
        let res = unsafe {
            sys::ncmContentMetaDatabaseGetContentIdByType(
                &mut self.raw,
                &mut out,
                key,
                content_type,
            )
        };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Lists content info entries for `key`.
    ///
    /// Returns the entries written.
    pub fn list_content_info(
        &mut self,
        out_info: &mut [sys::NcmContentInfo],
        key: &sys::NcmContentMetaKey,
        start_index: i32,
    ) -> crate::Result<usize> {
        let count = out_info.len().min(i32::MAX as usize) as sys::s32;
        let mut written: sys::s32 = 0;
        // writable, `key` is readable, and the database is open.
        let res = unsafe {
            sys::ncmContentMetaDatabaseListContentInfo(
                &mut self.raw,
                &mut written,
                out_info.as_mut_ptr(),
                count,
                key,
                start_index,
            )
        };
        crate::result::check(res)?;
        Ok(written.max(0) as usize)
    }

    /// Lists content meta keys.
    ///
    /// Returns the total and written entry counts.
    pub fn list(
        &mut self,
        out_keys: &mut [sys::NcmContentMetaKey],
        meta_type: sys::NcmContentMetaType,
        id: u64,
        id_min: u64,
        id_max: u64,
        install_type: sys::NcmContentInstallType,
    ) -> crate::Result<(usize, usize)> {
        let count = out_keys.len().min(i32::MAX as usize) as sys::s32;
        let mut total: sys::s32 = 0;
        let mut written: sys::s32 = 0;
        // are writable, and the database is open.
        let res = unsafe {
            sys::ncmContentMetaDatabaseList(
                &mut self.raw,
                &mut total,
                &mut written,
                out_keys.as_mut_ptr(),
                count,
                meta_type,
                id,
                id_min,
                id_max,
                install_type,
            )
        };
        crate::result::check(res)?;
        Ok((total.max(0) as usize, written.max(0) as usize))
    }

    /// Gets the latest content meta key for `id`.
    pub fn latest_content_meta_key(
        &mut self,
        id: u64,
    ) -> crate::Result<sys::NcmContentMetaKey> {
        let mut key: sys::NcmContentMetaKey = unsafe { mem::zeroed() };
        let res = unsafe {
            sys::ncmContentMetaDatabaseGetLatestContentMetaKey(&mut self.raw, &mut key, id)
        };
        crate::result::check(res)?;
        Ok(key)
    }

    /// Lists application content meta keys.
    ///
    /// Returns the total and written entry counts.
    pub fn list_application(
        &mut self,
        out_keys: &mut [sys::NcmApplicationContentMetaKey],
        meta_type: sys::NcmContentMetaType,
    ) -> crate::Result<(usize, usize)> {
        let count = out_keys.len().min(i32::MAX as usize) as sys::s32;
        let mut total: sys::s32 = 0;
        let mut written: sys::s32 = 0;
        // are writable, and the database is open.
        let res = unsafe {
            sys::ncmContentMetaDatabaseListApplication(
                &mut self.raw,
                &mut total,
                &mut written,
                out_keys.as_mut_ptr(),
                count,
                meta_type,
            )
        };
        crate::result::check(res)?;
        Ok((total.max(0) as usize, written.max(0) as usize))
    }

    /// Returns whether `key` exists.
    pub fn has(&mut self, key: &sys::NcmContentMetaKey) -> crate::Result<bool> {
        let mut out = false;
        // open.
        let res = unsafe { sys::ncmContentMetaDatabaseHas(&mut self.raw, &mut out, key) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns whether all `keys` exist.
    pub fn has_all(&mut self, keys: &[sys::NcmContentMetaKey]) -> crate::Result<bool> {
        let mut out = false;
        let count = keys.len().min(i32::MAX as usize) as sys::s32;
        // and the database is open.
        let res = unsafe {
            sys::ncmContentMetaDatabaseHasAll(&mut self.raw, &mut out, keys.as_ptr(), count)
        };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the size for `key`.
    pub fn size(&mut self, key: &sys::NcmContentMetaKey) -> crate::Result<u64> {
        let mut out: u64 = 0;
        // open.
        let res = unsafe {
            sys::ncmContentMetaDatabaseGetSize(&mut self.raw, &mut out, key)
        };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the required system version for `key`.
    pub fn required_system_version(
        &mut self,
        key: &sys::NcmContentMetaKey,
    ) -> crate::Result<u32> {
        let mut version: u32 = 0;
        // is open.
        let res = unsafe {
            sys::ncmContentMetaDatabaseGetRequiredSystemVersion(
                &mut self.raw,
                &mut version,
                key,
            )
        };
        crate::result::check(res)?;
        Ok(version)
    }

    /// Gets the patch content meta id for `key`.
    pub fn patch_content_meta_id(
        &mut self,
        key: &sys::NcmContentMetaKey,
    ) -> crate::Result<u64> {
        let mut id: u64 = 0;
        // open.
        let res = unsafe {
            sys::ncmContentMetaDatabaseGetPatchContentMetaId(&mut self.raw, &mut id, key)
        };
        crate::result::check(res)?;
        Ok(id)
    }

    /// Disables the database forcibly.
    pub fn disable_forcibly(&mut self) -> crate::Result<()> {
        // SAFETY: the database is open.
        let res = unsafe { sys::ncmContentMetaDatabaseDisableForcibly(&mut self.raw) };
        crate::result::check(res)
    }

    /// Returns whether `content_ids` are orphaned.
    pub fn lookup_orphan_content(
        &mut self,
        content_ids: &[sys::NcmContentId],
    ) -> crate::Result<bool> {
        let mut out = false;
        let count = content_ids.len().min(i32::MAX as usize) as sys::s32;
        // entries, and the database is open.
        let res = unsafe {
            sys::ncmContentMetaDatabaseLookupOrphanContent(
                &mut self.raw,
                &mut out,
                content_ids.as_ptr(),
                count,
            )
        };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Commits the database.
    pub fn commit(&mut self) -> crate::Result<()> {
        // SAFETY: the database is open.
        let res = unsafe { sys::ncmContentMetaDatabaseCommit(&mut self.raw) };
        crate::result::check(res)
    }

    /// Returns whether `key` has `content_id`.
    pub fn has_content(
        &mut self,
        key: &sys::NcmContentMetaKey,
        content_id: &sys::NcmContentId,
    ) -> crate::Result<bool> {
        let mut out = false;
        // database is open.
        let res = unsafe {
            sys::ncmContentMetaDatabaseHasContent(
                &mut self.raw,
                &mut out,
                key,
                content_id,
            )
        };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Lists content meta info for `key` into `out_meta_info`.
    ///
    /// Returns the entries written.
    pub fn list_content_meta_info(
        &mut self,
        out_meta_info: &mut [u8],
        key: &sys::NcmContentMetaKey,
        start_index: i32,
    ) -> crate::Result<usize> {
        let count = out_meta_info.len().min(i32::MAX as usize) as sys::s32;
        let mut written: sys::s32 = 0;
        // writable, `key` is readable, and the database is open.
        let res = unsafe {
            sys::ncmContentMetaDatabaseListContentMetaInfo(
                &mut self.raw,
                &mut written,
                out_meta_info.as_mut_ptr().cast(),
                count,
                key,
                start_index,
            )
        };
        crate::result::check(res)?;
        Ok(written.max(0) as usize)
    }

    /// Gets the attributes for `key`.
    pub fn attributes(&mut self, key: &sys::NcmContentMetaKey) -> crate::Result<u8> {
        let mut out: u8 = 0;
        // open.
        let res = unsafe {
            sys::ncmContentMetaDatabaseGetAttributes(&mut self.raw, key, &mut out)
        };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the required application version for `key`.
    pub fn required_application_version(
        &mut self,
        key: &sys::NcmContentMetaKey,
    ) -> crate::Result<u32> {
        let mut version: u32 = 0;
        // is open.
        let res = unsafe {
            sys::ncmContentMetaDatabaseGetRequiredApplicationVersion(
                &mut self.raw,
                &mut version,
                key,
            )
        };
        crate::result::check(res)?;
        Ok(version)
    }

    /// Gets the content id by `content_type` and `id_offset` for `key`.
    pub fn content_id_by_type_and_id_offset(
        &mut self,
        key: &sys::NcmContentMetaKey,
        content_type: sys::NcmContentType,
        id_offset: u8,
    ) -> crate::Result<sys::NcmContentId> {
        let mut out: sys::NcmContentId = unsafe { mem::zeroed() };
        // open.
        let res = unsafe {
            sys::ncmContentMetaDatabaseGetContentIdByTypeAndIdOffset(
                &mut self.raw,
                &mut out,
                key,
                content_type,
                id_offset,
            )
        };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the platform for `key`.
    pub fn platform(&mut self, key: &sys::NcmContentMetaKey) -> crate::Result<u8> {
        let mut out: u8 = 0;
        // open.
        let res = unsafe {
            sys::ncmContentMetaDatabaseGetPlatform(&mut self.raw, &mut out, key)
        };
        crate::result::check(res)?;
        Ok(out)
    }
}

impl Drop for ContentMetaDatabase<'_> {
    fn drop(&mut self) {
        unsafe {
            sys::ncmContentMetaDatabaseClose(&mut self.raw);
        }
    }
}
pub fn ncm_get_service_session() -> *mut sys::Service {
    unsafe { sys::ncmGetServiceSession() }
}
