//! File system device helpers from `switch/runtime/devices/fs_dev.h`.
//!
//! These functions mount and unmount devices in libnx's global `fsdev` table
//! and run file operations on mounted paths. Mount and unmount calls change
//! global state, so do not unmount a device that other code is using.

use core::ffi::CStr;
use nxrs_sys as sys;

/// Mounts a BCAT save data archive as `name`.
pub fn mount_bcat_save_data(name: &CStr, application_id: u64) -> crate::Result<()> {
    let res = unsafe { sys::fsdevMountBcatSaveData(name.as_ptr(), application_id) };
    crate::result::check(res)
}

/// Mounts a cache storage archive as `name`.
pub fn mount_cache_storage(
    name: &CStr,
    application_id: u64,
    save_data_index: u16,
) -> crate::Result<()> {
    // values.
    let res = unsafe {
        sys::fsdevMountCacheStorage(name.as_ptr(), application_id, save_data_index)
    };
    crate::result::check(res)
}

/// Mounts device save data as `name`.
pub fn mount_device_save_data(name: &CStr, application_id: u64) -> crate::Result<()> {
    let res = unsafe { sys::fsdevMountDeviceSaveData(name.as_ptr(), application_id) };
    crate::result::check(res)
}

/// Mounts save data for `uid` as `name`.
pub fn mount_save_data(
    name: &CStr,
    application_id: u64,
    uid: sys::AccountUid,
) -> crate::Result<()> {
    // values.
    let res = unsafe { sys::fsdevMountSaveData(name.as_ptr(), application_id, uid) };
    crate::result::check(res)
}

/// Mounts read-only save data for `uid` as `name`.
pub fn mount_save_data_read_only(
    name: &CStr,
    application_id: u64,
    uid: sys::AccountUid,
) -> crate::Result<()> {
    // values.
    let res = unsafe { sys::fsdevMountSaveDataReadOnly(name.as_ptr(), application_id, uid) };
    crate::result::check(res)
}

/// Mounts system BCAT save data as `name`.
pub fn mount_system_bcat_save_data(name: &CStr, system_save_data_id: u64) -> crate::Result<()> {
    let res = unsafe { sys::fsdevMountSystemBcatSaveData(name.as_ptr(), system_save_data_id) };
    crate::result::check(res)
}

/// Mounts system save data as `name`.
pub fn mount_system_save_data(
    name: &CStr,
    save_data_space_id: sys::FsSaveDataSpaceId,
    system_save_data_id: u64,
    uid: sys::AccountUid,
) -> crate::Result<()> {
    // values.
    let res = unsafe {
        sys::fsdevMountSystemSaveData(
            name.as_ptr(),
            save_data_space_id,
            system_save_data_id,
            uid,
        )
    };
    crate::result::check(res)
}

/// Mounts temporary storage as `name`.
pub fn mount_temporary_storage(name: &CStr) -> crate::Result<()> {
    let res = unsafe { sys::fsdevMountTemporaryStorage(name.as_ptr()) };
    crate::result::check(res)
}

/// Mounts the SD card as `sdmc`.
///
/// Calls `fsdevMountSdmc`. It fails when `sdmc` is already mounted.
pub fn mount_sdmc() -> crate::Result<()> {
    let res = unsafe { sys::fsdevMountSdmc() };
    crate::result::check(res)
}

/// Unmounts the device `name` and returns the libnx result value.
///
/// Calls `fsdevUnmountDevice`. A value of `0` means success.
pub fn unmount_device(name: &CStr) -> i32 {
    unsafe { sys::fsdevUnmountDevice(name.as_ptr()) }
}

/// Unmounts all `fsdev` devices except `sdmc`.
pub fn unmount_all() -> crate::Result<()> {
    let res = unsafe { sys::fsdevUnmountAll() };
    crate::result::check(res)
}

/// Commits pending writes on the device `name`.
pub fn commit_device(name: &CStr) -> crate::Result<()> {
    let res = unsafe { sys::fsdevCommitDevice(name.as_ptr()) };
    crate::result::check(res)
}

/// Creates a file at `path` with `size` bytes and `flags`.
///
/// Calls `fsdevCreateFile`. `flags` are passed to the file system.
pub fn create_file(path: &CStr, size: usize, flags: u32) -> crate::Result<()> {
    // values.
    let res = unsafe { sys::fsdevCreateFile(path.as_ptr(), size, flags) };
    crate::result::check(res)
}

/// Deletes the directory at `path` and its contents.
pub fn delete_directory_recursively(path: &CStr) -> crate::Result<()> {
    let res = unsafe { sys::fsdevDeleteDirectoryRecursively(path.as_ptr()) };
    crate::result::check(res)
}

/// Sets the concatenation file attribute on `path`.
pub fn set_concatenation_file_attribute(path: &CStr) -> crate::Result<()> {
    let res = unsafe { sys::fsdevSetConcatenationFileAttribute(path.as_ptr()) };
    crate::result::check(res)
}

/// Returns `true` when `name` is a valid signed system partition on the SD
/// card.
pub fn is_valid_signed_system_partition_on_sd_card(name: &CStr) -> crate::Result<bool> {
    let mut out = false;
    let res = unsafe {
        sys::fsdevIsValidSignedSystemPartitionOnSdCard(name.as_ptr(), &mut out)
    };
    crate::result::check(res)?;
    Ok(out)
}

/// Translates a device path to a FS path in `outpath`.
///
/// Calls `fsdevTranslatePath` with a null device pointer, so it does
/// not return the filesystem handle. Returns the raw libnx return value.
/// `outpath` must be at least `FS_MAX_PATH` bytes.
///
/// # Panics
///
/// Panics if `outpath` is smaller than 0x301 bytes.
pub fn translate_path(path: &CStr, outpath: &mut [u8]) -> core::ffi::c_int {
    assert!(outpath.len() >= 0x301, "outpath buffer too small");
    // `outpath` is writable for at least FS_MAX_PATH bytes.
    unsafe {
        sys::fsdevTranslatePath(path.as_ptr(), core::ptr::null_mut(), outpath.as_mut_ptr().cast())
    }
}

/// Returns the last `fsdev` result code.
pub fn last_result() -> crate::Result<()> {
    let res = unsafe { sys::fsdevGetLastResult() };
    crate::result::check(res)
}
