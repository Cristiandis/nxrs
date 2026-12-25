//! RomFS device helpers from `switch/runtime/devices/romfs_dev.h`.
//!
//! These functions mount and unmount RomFS images in libnx's global `fsdev`
//! table. Mount calls take a device mount name; keep the same name for
//! [`unmount`] or [`exit`].

use core::ffi::CStr;
use nxrs_sys as sys;

/// Initializes and mounts the current application's RomFS.
///
/// Calls libnx's `romfsInit`. Use
/// [`exit`] when you are done.
pub fn init() -> crate::Result<()> {
    let res = unsafe { sys::nxrs_inline_romfsInit() };
    crate::result::check(res)
}

/// Unmounts all RomFS devices mounted by [`init`].
///
/// Calls libnx's `romfsExit`.
pub fn exit() -> crate::Result<()> {
    let res = unsafe { sys::nxrs_inline_romfsExit() };
    crate::result::check(res)
}

/// Mounts the application's own RomFS as `name`.
pub fn mount_self(name: &CStr) -> crate::Result<()> {
    let res = unsafe { sys::romfsMountSelf(name.as_ptr()) };
    crate::result::check(res)
}

/// Mounts RomFS from the current process host program as `name`.
pub fn mount_from_current_process(name: &CStr) -> crate::Result<()> {
    let res = unsafe { sys::romfsMountFromCurrentProcess(name.as_ptr()) };
    crate::result::check(res)
}

/// Mounts a RomFS image from a path on a mounted `fsdev` device.
///
/// Calls `romfsMountFromFsdev`. `path` is the image path, `offset` is
/// the image offset in bytes, and `name` is the device name for the mount.
pub fn mount_from_fsdev(path: &CStr, offset: u64, name: &CStr) -> crate::Result<()> {
    let res = unsafe { sys::romfsMountFromFsdev(path.as_ptr(), offset, name.as_ptr()) };
    crate::result::check(res)
}

/// Mounts the RomFS of a running program as `name`.
///
/// Calls `romfsMountDataStorageFromProgram`. The NPDM needs the
/// permission for `program_id`.
pub fn mount_data_storage_from_program(program_id: u64, name: &CStr) -> crate::Result<()> {
    let res = unsafe { sys::romfsMountDataStorageFromProgram(program_id, name.as_ptr()) };
    crate::result::check(res)
}

/// Mounts RomFS data from a data archive as `name`.
pub fn mount_from_data_archive(
    data_id: u64,
    storage_id: sys::NcmStorageId,
    name: &CStr,
) -> crate::Result<()> {
    // values.
    let res = unsafe {
        sys::romfsMountFromDataArchive(data_id, storage_id, name.as_ptr())
    };
    crate::result::check(res)
}

/// Unmounts the RomFS device `name`.
pub fn unmount(name: &CStr) -> crate::Result<()> {
    let res = unsafe { sys::romfsUnmount(name.as_ptr()) };
    crate::result::check(res)
}
