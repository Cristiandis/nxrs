//! Filesystem service wrappers.
//!
//! This module wraps the part of `switch/services/fs.h` that applications use
//! to open a filesystem and read or write files. libnx initializes the
//! filesystem service during startup, so these types do not initialize or
//! close the global service.
//!
//! [`FileSystem`] owns a libnx `FsFileSystem` and closes it in `Drop`.
//! [`File`] owns a libnx `FsFile` and closes it in `Drop`. Paths are C strings
//! (`&CStr`) because libnx expects null-terminated paths.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::fs::{FileSystem, OpenMode};
//!
//! let mut fs = FileSystem::open_sd_card()?;
//! let mut file = fs.open_file(c"switch/test.txt", OpenMode::WRITE | OpenMode::READ)?;
//! file.write(0, b"hello")?;
//! let mut buf = [0u8; 5];
//! let read = file.read(0, &mut buf)?;
//! assert_eq!(&buf[..read], b"hello");
//! # Ok::<(), nxrs::Error>(())
//! ```

use core::mem;
use core::ops::BitOr;
use nxrs_sys as sys;

/// Maximum path length that libnx accepts, including the terminating null.
pub const FS_MAX_PATH: usize = sys::FS_MAX_PATH as usize;

/// Access mode for opening a file.
///
/// The bits match `FsOpenMode` from libnx. Combine modes with `|`.
///
/// # Examples
///
/// ```rust
/// use nxrs::fs::OpenMode;
///
/// let mode = OpenMode::READ | OpenMode::WRITE;
/// assert!(mode.contains(OpenMode::READ));
/// ```
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct OpenMode(u32);

impl OpenMode {
    /// No access mode bits.
    pub const NONE: Self = Self(0);
    /// Open for reading.
    pub const READ: Self = Self(sys::FsOpenMode_FsOpenMode_Read);
    /// Open for writing.
    pub const WRITE: Self = Self(sys::FsOpenMode_FsOpenMode_Write);
    /// Open for appending.
    pub const APPEND: Self = Self(sys::FsOpenMode_FsOpenMode_Append);

    /// Returns the raw libnx `FsOpenMode` bits.
    pub const fn bits(self) -> u32 {
        self.0
    }

    /// Returns the union of two modes.
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    /// Returns `true` when every bit in `other` is set in `self`.
    pub const fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}

impl BitOr for OpenMode {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        self.union(rhs)
    }
}

/// A libnx filesystem handle.
///
/// The handle is closed with `fsFsClose` in `Drop`.
///
/// # Examples
///
/// ```rust,ignore
/// use nxrs::fs::FileSystem;
///
/// let mut fs = FileSystem::open_sd_card()?;
/// # Ok::<(), nxrs::Error>(())
/// ```
pub struct FileSystem {
    raw: sys::FsFileSystem,
}

impl FileSystem {
    /// Takes ownership of an open file system.
    pub(crate) fn from_raw(raw: sys::FsFileSystem) -> Self {
        Self { raw }
    }

    /// Opens the SD card filesystem (`sdmc:`).
    pub fn open_sd_card() -> crate::Result<Self> {
        let mut raw: sys::FsFileSystem = unsafe { mem::zeroed() };
        let res = unsafe { sys::fsOpenSdCardFileSystem(&mut raw) };
        crate::result::check(res)?;
        Ok(Self { raw })
    }

    /// Opens a filesystem from a content path and filesystem type.
    ///
    /// # Panics
    ///
    /// Panics if `path` is longer than libnx's path limit (`FS_MAX_PATH`
    /// bytes including the null terminator).
    pub fn open(fs_type: sys::FsFileSystemType, path: &core::ffi::CStr) -> crate::Result<Self> {
        assert!(
            path.to_bytes().len() < FS_MAX_PATH,
            "path is longer than libnx FsFileSystem path limit"
        );
        let mut raw: sys::FsFileSystem = unsafe { mem::zeroed() };
        let res = unsafe { sys::fsOpenFileSystem(&mut raw, fs_type, path.as_ptr()) };
        crate::result::check(res)?;
        Ok(Self { raw })
    }

    /// Opens a file on this filesystem.
    ///
    /// Calls `fsFsOpenFile`. The returned [`File`] closes the file in
    /// `Drop`.
    ///
    /// # Panics
    ///
    /// Panics if `path` is longer than libnx's path limit (`FS_MAX_PATH`
    /// bytes including the null terminator).
    pub fn open_file(&mut self, path: &core::ffi::CStr, mode: OpenMode) -> crate::Result<File> {
        assert!(
            path.to_bytes().len() < FS_MAX_PATH,
            "path is longer than libnx FsFileSystem path limit"
        );
        let mut raw: sys::FsFile = unsafe { mem::zeroed() };
        let res = unsafe { sys::fsFsOpenFile(&mut self.raw, path.as_ptr(), mode.bits(), &mut raw) };
        crate::result::check(res)?;
        Ok(File { raw })
    }

    /// Opens a directory on this filesystem.
    ///
    /// Calls `fsFsOpenDirectory`. The returned [`Dir`] closes the
    /// directory in `Drop`.
    ///
    /// # Panics
    ///
    /// Panics if `path` is longer than libnx's path limit (`FS_MAX_PATH`
    /// bytes including the null terminator).
    pub fn open_directory(&mut self, path: &core::ffi::CStr, mode: OpenMode) -> crate::Result<Dir> {
        assert!(
            path.to_bytes().len() < FS_MAX_PATH,
            "path is longer than libnx FsFileSystem path limit"
        );
        let mut raw: sys::FsDir = unsafe { mem::zeroed() };
        let res =
            unsafe { sys::fsFsOpenDirectory(&mut self.raw, path.as_ptr(), mode.bits(), &mut raw) };
        crate::result::check(res)?;
        Ok(Dir { raw })
    }

    /// Returns the raw libnx handle for advanced use.
    ///
    /// The handle stays owned by this value. Do not close it.
    pub fn as_raw_mut(&mut self) -> &mut sys::FsFileSystem {
        &mut self.raw
    }
}

impl FileSystem {
    /// Mounts this filesystem as device `name`.
    ///
    /// Calls `fsdevMountDevice`. `fsdev` closes the filesystem handle on
    /// unmount or on failure, so this consumes the value.
    ///
    /// # Panics
    ///
    /// Panics if `name` is longer than 31 bytes.
    pub fn mount(self, name: &core::ffi::CStr) -> crate::Result<()> {
        assert!(
            name.to_bytes().len() <= 31,
            "device name is longer than 31 bytes"
        );
        let this = mem::ManuallyDrop::new(self);
        let raw = this.raw;
        // SAFETY: `raw` is an open filesystem handle and its ownership moves
        // to fsdev; `this` does not close it again. `name` is a valid C
        // string.
        let ret = unsafe { sys::fsdevMountDevice(name.as_ptr(), raw) };
        if ret < 0 {
            let res = unsafe { sys::fsdevGetLastResult() };
            crate::result::check(res)?;
            return Err(crate::Error::from_raw(1).unwrap());
        }
        Ok(())
    }
}

impl Drop for FileSystem {
    /// Closes the filesystem handle with `fsFsClose`.
    fn drop(&mut self) {
        unsafe {
            sys::fsFsClose(&mut self.raw);
        }
    }
}

/// An open file on a [`FileSystem`].
///
/// The file is closed with `fsFileClose` in `Drop`.
///
/// # Examples
///
/// ```rust,ignore
/// use nxrs::fs::{FileSystem, OpenMode};
///
/// let mut fs = FileSystem::open_sd_card()?;
/// let mut file = fs.open_file(c"switch/test.bin", OpenMode::READ)?;
/// let mut data = [0u8; 16];
/// let n = file.read(0, &mut data)?;
/// # let _ = n;
/// # Ok::<(), nxrs::Error>(())
/// ```
pub struct File {
    raw: sys::FsFile,
}

impl File {
    /// Reads bytes at `offset` into `buf`.
    ///
    /// Calls `fsFileRead` and returns the number of bytes read. `offset`
    /// is passed to libnx unchanged; negative offsets fail with a libnx error.
    pub fn read(&mut self, offset: i64, buf: &mut [u8]) -> crate::Result<usize> {
        let mut bytes_read: u64 = 0;
        let res = unsafe {
            sys::fsFileRead(
                &mut self.raw,
                offset as sys::s64,
                buf.as_mut_ptr().cast(),
                buf.len() as u64,
                0,
                &mut bytes_read,
            )
        };
        crate::result::check(res)?;
        Ok(bytes_read as usize)
    }

    /// Writes `data` at `offset`.
    pub fn write(&mut self, offset: i64, data: &[u8]) -> crate::Result<()> {
        let res = unsafe {
            sys::fsFileWrite(
                &mut self.raw,
                offset as sys::s64,
                data.as_ptr().cast(),
                data.len() as u64,
                0,
            )
        };
        crate::result::check(res)
    }

    /// Flushes cached writes to the filesystem.
    pub fn flush(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::fsFileFlush(&mut self.raw) };
        crate::result::check(res)
    }

    /// Returns the file size in bytes.
    pub fn size(&mut self) -> crate::Result<i64> {
        let mut size: sys::s64 = 0;
        let res = unsafe { sys::fsFileGetSize(&mut self.raw, &mut size) };
        crate::result::check(res)?;
        Ok(size as i64)
    }

    /// Sets the file size in bytes.
    pub fn set_size(&mut self, size: i64) -> crate::Result<()> {
        let res = unsafe { sys::fsFileSetSize(&mut self.raw, size as sys::s64) };
        crate::result::check(res)
    }

    /// Returns the raw libnx handle for advanced use.
    ///
    /// The handle stays owned by this value. Do not close it.
    pub fn as_raw_mut(&mut self) -> &mut sys::FsFile {
        &mut self.raw
    }
}

impl File {
    /// Mounts a RomFS image from this open file.
    ///
    /// Calls `romfsMountFromFile`. The file is consumed and libnx uses
    /// its handle for the mounted device. Do not unmount the device while
    /// other code uses it.
    pub fn mount_romfs(self, offset: u64, name: &core::ffi::CStr) -> crate::Result<()> {
        let this = mem::ManuallyDrop::new(self);
        let raw = this.raw;
        // SAFETY: `raw` is an open file handle and its ownership moves to
        // libnx; `this` does not close it again. `name` is a valid C string.
        let res = unsafe { sys::romfsMountFromFile(raw, offset, name.as_ptr()) };
        crate::result::check(res)
    }
}

impl Drop for File {
    /// Closes the file handle with `fsFileClose`.
    fn drop(&mut self) {
        unsafe {
            sys::fsFileClose(&mut self.raw);
        }
    }
}

/// One directory entry read from a [`Dir`].
///
/// The value owns a libnx `FsDirectoryEntry` and is valid when all bytes are
/// zero, so [`Default`] can create a buffer for [`Dir::read`].
#[repr(transparent)]
#[derive(Copy, Clone)]
pub struct DirEntry {
    raw: sys::FsDirectoryEntry,
}

impl Default for DirEntry {
    fn default() -> Self {
        Self {
            raw: unsafe { mem::zeroed() },
        }
    }
}

impl DirEntry {
    /// Returns the entry name bytes without the terminating null byte.
    pub fn name(&self) -> &[u8] {
        let bytes = &self.raw.name;
        let mut len = 0usize;
        while len < bytes.len() && bytes[len] != 0 {
            len += 1;
        }
        // SAFETY: `len` is a valid index inside the name array and only
        // counts bytes, never including the terminating null.
        unsafe { core::slice::from_raw_parts(bytes.as_ptr().cast::<u8>(), len) }
    }

    /// Returns `true` when the entry is a directory.
    pub fn is_dir(&self) -> bool {
        self.raw.type_ == sys::FsDirEntryType_FsDirEntryType_Dir as sys::s8
    }

    /// Returns `true` when the entry is a file.
    pub fn is_file(&self) -> bool {
        self.raw.type_ == sys::FsDirEntryType_FsDirEntryType_File as sys::s8
    }

    /// Returns the file size in bytes.
    pub fn file_size(&self) -> i64 {
        self.raw.file_size as i64
    }
}

/// An open directory on a [`FileSystem`].
///
/// The directory is closed with `fsDirClose` in `Drop`.
///
/// # Examples
///
/// ```rust,ignore
/// use nxrs::fs::{DirEntry, FileSystem, OpenMode};
///
/// let mut fs = FileSystem::open_sd_card()?;
/// let mut dir = fs.open_directory(c"switch", OpenMode::READ)?;
/// let mut entries = [DirEntry::default(); 16];
/// let n = dir.read(&mut entries)?;
/// # let _ = n;
/// # Ok::<(), nxrs::Error>(())
/// ```
pub struct Dir {
    raw: sys::FsDir,
}

impl Dir {
    /// Reads up to `entries.len()` entries into `entries`.
    ///
    /// Calls `fsDirRead` and returns the number of entries written. A
    /// return of `0` means the end of the directory was reached.
    pub fn read(&mut self, entries: &mut [DirEntry]) -> crate::Result<usize> {
        let mut total_entries: sys::s64 = 0;
        let res = unsafe {
            sys::fsDirRead(
                &mut self.raw,
                &mut total_entries,
                entries.len(),
                entries.as_mut_ptr().cast(),
            )
        };
        crate::result::check(res)?;
        Ok(total_entries as usize)
    }

    /// Returns the number of entries in this directory.
    pub fn entry_count(&mut self) -> crate::Result<i64> {
        let mut count: sys::s64 = 0;
        let res = unsafe { sys::fsDirGetEntryCount(&mut self.raw, &mut count) };
        crate::result::check(res)?;
        Ok(count as i64)
    }
}

impl Drop for Dir {
    /// Closes the directory handle with `fsDirClose`.
    fn drop(&mut self) {
        unsafe {
            sys::fsDirClose(&mut self.raw);
        }
    }
}

/// A raw storage handle on a libnx filesystem object.
///
/// The storage is closed with `fsStorageClose` in `Drop`.
pub struct Storage {
    raw: sys::FsStorage,
}

impl Storage {
    /// Opens the data storage of the current process.
    pub fn open_data_by_current_process() -> crate::Result<Self> {
        let mut raw: sys::FsStorage = unsafe { mem::zeroed() };
        let res = unsafe { sys::fsOpenDataStorageByCurrentProcess(&mut raw) };
        crate::result::check(res)?;
        Ok(Self { raw })
    }

    /// Opens the patch data storage of the current process.
    pub fn open_patch_data_by_current_process() -> crate::Result<Self> {
        let mut raw: sys::FsStorage = unsafe { mem::zeroed() };
        let res = unsafe { sys::fsOpenPatchDataStorageByCurrentProcess(&mut raw) };
        crate::result::check(res)?;
        Ok(Self { raw })
    }

    /// Opens the data storage of the program with id `program_id`.
    pub fn open_data_by_program_id(program_id: u64) -> crate::Result<Self> {
        let mut raw: sys::FsStorage = unsafe { mem::zeroed() };
        let res = unsafe { sys::fsOpenDataStorageByProgramId(&mut raw, program_id) };
        crate::result::check(res)?;
        Ok(Self { raw })
    }

    /// Reads bytes at `offset` into `buf`.
    pub fn read(&mut self, offset: i64, buf: &mut [u8]) -> crate::Result<()> {
        let res = unsafe {
            sys::fsStorageRead(
                &mut self.raw,
                offset as sys::s64,
                buf.as_mut_ptr().cast(),
                buf.len() as u64,
            )
        };
        crate::result::check(res)
    }

    /// Writes `data` at `offset`.
    pub fn write(&mut self, offset: i64, data: &[u8]) -> crate::Result<()> {
        let res = unsafe {
            sys::fsStorageWrite(
                &mut self.raw,
                offset as sys::s64,
                data.as_ptr().cast(),
                data.len() as u64,
            )
        };
        crate::result::check(res)
    }

    /// Flushes cached writes to the storage.
    pub fn flush(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::fsStorageFlush(&mut self.raw) };
        crate::result::check(res)
    }

    /// Returns the storage size in bytes.
    pub fn size(&mut self) -> crate::Result<i64> {
        let mut size: sys::s64 = 0;
        let res = unsafe { sys::fsStorageGetSize(&mut self.raw, &mut size) };
        crate::result::check(res)?;
        Ok(size as i64)
    }

    /// Sets the storage size in bytes.
    pub fn set_size(&mut self, size: i64) -> crate::Result<()> {
        let res = unsafe { sys::fsStorageSetSize(&mut self.raw, size as sys::s64) };
        crate::result::check(res)
    }
}

impl Storage {
    /// Mounts a RomFS image from this open storage.
    ///
    /// Calls `romfsMountFromStorage`. The storage is consumed and libnx
    /// uses its handle for the mounted device. Do not unmount the device
    /// while other code uses it.
    pub fn mount_romfs(self, offset: u64, name: &core::ffi::CStr) -> crate::Result<()> {
        let this = mem::ManuallyDrop::new(self);
        let raw = this.raw;
        // SAFETY: `raw` is an open storage handle and its ownership moves to
        // libnx; `this` does not close it again. `name` is a valid C string.
        let res = unsafe { sys::romfsMountFromStorage(raw, offset, name.as_ptr()) };
        crate::result::check(res)
    }
}

impl Drop for Storage {
    fn drop(&mut self) {
        unsafe {
            sys::fsStorageClose(&mut self.raw);
        }
    }
}
impl FileSystem {
    /// Deletes everything in a directory but keeps the directory.
    ///
    /// Calls `fsFsCleanDirectoryRecursively`.
    pub fn clean_directory_recursively(&mut self, path: &core::ffi::CStr) -> crate::Result<()> {
        let res = unsafe { sys::fsFsCleanDirectoryRecursively(&mut self.raw, path.as_ptr()) };
        crate::result::check(res)
    }

    /// Writes pending changes to the device.
    ///
    /// Calls `fsFsCommit`.
    pub fn commit(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::fsFsCommit(&mut self.raw) };
        crate::result::check(res)
    }

    /// Creates a directory.
    ///
    /// Calls `fsFsCreateDirectory`.
    pub fn create_directory(&mut self, path: &core::ffi::CStr) -> crate::Result<()> {
        let res = unsafe { sys::fsFsCreateDirectory(&mut self.raw, path.as_ptr()) };
        crate::result::check(res)
    }

    /// Creates a file.
    ///
    /// Calls `fsFsCreateFile`.
    pub fn create_file(
        &mut self,
        path: &core::ffi::CStr,
        size: sys::s64,
        option: sys::u32_,
    ) -> crate::Result<()> {
        let res = unsafe { sys::fsFsCreateFile(&mut self.raw, path.as_ptr(), size, option) };
        crate::result::check(res)
    }

    /// Deletes an empty directory.
    ///
    /// Calls `fsFsDeleteDirectory`.
    pub fn delete_directory(&mut self, path: &core::ffi::CStr) -> crate::Result<()> {
        let res = unsafe { sys::fsFsDeleteDirectory(&mut self.raw, path.as_ptr()) };
        crate::result::check(res)
    }

    /// Deletes a directory and everything in it.
    ///
    /// Calls `fsFsDeleteDirectoryRecursively`.
    pub fn delete_directory_recursively(&mut self, path: &core::ffi::CStr) -> crate::Result<()> {
        let res = unsafe { sys::fsFsDeleteDirectoryRecursively(&mut self.raw, path.as_ptr()) };
        crate::result::check(res)
    }

    /// Deletes a file.
    ///
    /// Calls `fsFsDeleteFile`.
    pub fn delete_file(&mut self, path: &core::ffi::CStr) -> crate::Result<()> {
        let res = unsafe { sys::fsFsDeleteFile(&mut self.raw, path.as_ptr()) };
        crate::result::check(res)
    }

    /// Returns whether the path is a file or a directory.
    ///
    /// Calls `fsFsGetEntryType`.
    pub fn get_entry_type(&mut self, path: &core::ffi::CStr) -> crate::Result<sys::FsDirEntryType> {
        let mut out: sys::FsDirEntryType = 0;
        let res = unsafe { sys::fsFsGetEntryType(&mut self.raw, path.as_ptr(), &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns the limits and features of the file system.
    ///
    /// Calls `fsFsGetFileSystemAttribute`.
    pub fn get_file_system_attribute(&mut self) -> crate::Result<sys::FsFileSystemAttribute> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out: sys::FsFileSystemAttribute = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::fsFsGetFileSystemAttribute(&mut self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns the timestamps of a file.
    ///
    /// Calls `fsFsGetFileTimeStampRaw`.
    pub fn get_file_time_stamp_raw(
        &mut self,
        path: &core::ffi::CStr,
    ) -> crate::Result<sys::FsTimeStampRaw> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out: sys::FsTimeStampRaw = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::fsFsGetFileTimeStampRaw(&mut self.raw, path.as_ptr(), &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns the free space at the path in bytes.
    ///
    /// Calls `fsFsGetFreeSpace`.
    pub fn get_free_space(&mut self, path: &core::ffi::CStr) -> crate::Result<i64> {
        let mut out: sys::s64 = 0;
        let res = unsafe { sys::fsFsGetFreeSpace(&mut self.raw, path.as_ptr(), &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns the total space at the path in bytes.
    ///
    /// Calls `fsFsGetTotalSpace`.
    pub fn get_total_space(&mut self, path: &core::ffi::CStr) -> crate::Result<i64> {
        let mut out: sys::s64 = 0;
        let res = unsafe { sys::fsFsGetTotalSpace(&mut self.raw, path.as_ptr(), &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Wrapper for fsFsQueryEntry with
    /// `FsFileSystemQueryId_IsValidSignedSystemPartitionOnSdCard`. Only available on 8.0.0+.
    ///
    /// Calls `fsFsIsValidSignedSystemPartitionOnSdCard`.
    pub fn is_valid_signed_system_partition_on_sd_card(&mut self) -> crate::Result<bool> {
        let mut out: bool = false;
        let res = unsafe { sys::fsFsIsValidSignedSystemPartitionOnSdCard(&mut self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }
    /// Runs a filesystem query. Calls `fsFsQueryEntry`.
    pub fn query_entry(
        &mut self,
        out: &mut [u8],
        in_: &[u8],
        path: &core::ffi::CStr,
        query_id: sys::FsFileSystemQueryId,
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::fsFsQueryEntry(
                &mut self.raw,
                out.as_mut_ptr().cast(),
                out.len(),
                in_.as_ptr().cast(),
                in_.len(),
                path.as_ptr(),
                query_id,
            )
        };
        crate::result::check(res)
    }

    /// Renames or moves a directory.
    ///
    /// Calls `fsFsRenameDirectory`.
    pub fn rename_directory(
        &mut self,
        cur_path: &core::ffi::CStr,
        new_path: &core::ffi::CStr,
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::fsFsRenameDirectory(&mut self.raw, cur_path.as_ptr(), new_path.as_ptr())
        };
        crate::result::check(res)
    }

    /// Renames or moves a file.
    ///
    /// Calls `fsFsRenameFile`.
    pub fn rename_file(
        &mut self,
        cur_path: &core::ffi::CStr,
        new_path: &core::ffi::CStr,
    ) -> crate::Result<()> {
        let res =
            unsafe { sys::fsFsRenameFile(&mut self.raw, cur_path.as_ptr(), new_path.as_ptr()) };
        crate::result::check(res)
    }

    /// Uses `fsFsQueryEntry` to set the archive bit on the specified absolute directory path.
    /// This will cause HOS to treat the directory as if it were a file containing the
    /// directory's concatenated contents.
    ///
    /// Calls `fsFsSetConcatenationFileAttribute`.
    pub fn set_concatenation_file_attribute(
        &mut self,
        path: &core::ffi::CStr,
    ) -> crate::Result<()> {
        let res = unsafe { sys::fsFsSetConcatenationFileAttribute(&mut self.raw, path.as_ptr()) };
        crate::result::check(res)
    }
}
impl File {
    /// Runs a cache or query operation on a byte range.
    ///
    /// Calls `fsFileOperateRange`.
    pub fn operate_range(
        &mut self,
        op_id: sys::FsOperationId,
        off: sys::s64,
        len: sys::s64,
    ) -> crate::Result<sys::FsRangeInfo> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out: sys::FsRangeInfo = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::fsFileOperateRange(&mut self.raw, op_id, off, len, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }
}
impl Storage {
    /// Runs a cache or query operation on a byte range.
    ///
    /// Calls `fsStorageOperateRange`.
    pub fn operate_range(
        &mut self,
        op_id: sys::FsOperationId,
        off: sys::s64,
        len: sys::s64,
    ) -> crate::Result<sys::FsRangeInfo> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out: sys::FsRangeInfo = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::fsStorageOperateRange(&mut self.raw, op_id, off, len, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }
}
/// A libnx filesystem device operator handle.
pub struct DeviceOperator {
    raw: sys::FsDeviceOperator,
}

impl Drop for DeviceOperator {
    fn drop(&mut self) {
        unsafe {
            sys::fsDeviceOperatorClose(&mut self.raw);
        }
    }
}

/// A libnx filesystem event notifier handle.
pub struct EventNotifier {
    raw: sys::FsEventNotifier,
}

impl Drop for EventNotifier {
    fn drop(&mut self) {
        unsafe {
            sys::fsEventNotifierClose(&mut self.raw);
        }
    }
}

/// A libnx save data info reader handle.
pub struct SaveDataInfoReader {
    raw: sys::FsSaveDataInfoReader,
}

impl Drop for SaveDataInfoReader {
    fn drop(&mut self) {
        unsafe {
            sys::fsSaveDataInfoReaderClose(&mut self.raw);
        }
    }
}

impl DeviceOperator {
    /// Challenges game card existence. Calls
    /// `fsDeviceOperatorChallengeCardExistence`.
    pub fn challenge_card_existence(
        &mut self,
        handle: &sys::FsGameCardHandle,
        dst: &mut [u8],
        seed: &mut [u8],
        value: &mut [u8],
    ) -> crate::Result<()> {
        // SAFETY: `self.raw` and `handle` are valid and all three slices are
        // writable for their lengths.
        let res = unsafe {
            sys::fsDeviceOperatorChallengeCardExistence(
                &mut self.raw,
                handle,
                dst.as_mut_ptr().cast(),
                dst.len(),
                seed.as_mut_ptr().cast(),
                seed.len(),
                value.as_mut_ptr().cast(),
                value.len(),
            )
        };
        crate::result::check(res)
    }
    /// Gets and clears MMC error info. Calls
    /// `fsDeviceOperatorGetAndClearMmcErrorInfo`.
    pub fn get_and_clear_mmc_error_info(
        &mut self,
        dst: &mut [u8],
    ) -> crate::Result<(sys::FsStorageErrorInfo, i64)> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out: sys::FsStorageErrorInfo = unsafe { core::mem::zeroed() };
        let mut out_log_size: sys::s64 = 0;
        // SAFETY: `self.raw`, `&mut out`, and `&mut out_log_size` are valid, `dst` is
        // writable for its length, and `size` is within `dst`.
        let res = unsafe {
            sys::fsDeviceOperatorGetAndClearMmcErrorInfo(
                &mut self.raw,
                &mut out,
                &mut out_log_size,
                dst.as_mut_ptr().cast(),
                dst.len(),
                dst.len() as sys::s64,
            )
        };
        crate::result::check(res)?;
        Ok((out, out_log_size))
    }
    /// Gets and clears SD card error info. Calls
    /// `fsDeviceOperatorGetAndClearSdCardErrorInfo`.
    pub fn get_and_clear_sd_card_error_info(
        &mut self,
        dst: &mut [u8],
    ) -> crate::Result<(sys::FsStorageErrorInfo, i64)> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out: sys::FsStorageErrorInfo = unsafe { core::mem::zeroed() };
        let mut out_log_size: sys::s64 = 0;
        // SAFETY: `self.raw`, `&mut out`, and `&mut out_log_size` are valid, `dst` is
        // writable for its length, and `size` is within `dst`.
        let res = unsafe {
            sys::fsDeviceOperatorGetAndClearSdCardErrorInfo(
                &mut self.raw,
                &mut out,
                &mut out_log_size,
                dst.as_mut_ptr().cast(),
                dst.len(),
                dst.len() as sys::s64,
            )
        };
        crate::result::check(res)?;
        Ok((out, out_log_size))
    }

    /// Gets the game card attribute.
    ///
    /// Calls `fsDeviceOperatorGetGameCardAttribute`.
    pub fn get_game_card_attribute(&mut self, handle: &sys::FsGameCardHandle) -> crate::Result<u8> {
        let mut out: sys::u8_ = 0;
        let res =
            unsafe { sys::fsDeviceOperatorGetGameCardAttribute(&mut self.raw, handle, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }
    /// Gets the game card device certificate. Calls
    /// `fsDeviceOperatorGetGameCardDeviceCertificate`.
    pub fn get_game_card_device_certificate(
        &mut self,
        handle: &sys::FsGameCardHandle,
        dst: &mut [u8],
    ) -> crate::Result<i64> {
        let mut out_size: sys::s64 = 0;
        // SAFETY: `self.raw`, `handle`, and `&mut out_size` are valid, `dst` is
        // writable for its length, and `size` is within `dst`.
        let res = unsafe {
            sys::fsDeviceOperatorGetGameCardDeviceCertificate(
                &mut self.raw,
                handle,
                dst.as_mut_ptr().cast(),
                dst.len(),
                &mut out_size,
                dst.len() as sys::s64,
            )
        };
        crate::result::check(res)?;
        Ok(out_size)
    }
    /// Gets the game card device id. Calls
    /// `fsDeviceOperatorGetGameCardDeviceId`.
    ///
    /// # Panics
    ///
    /// Panics if `size` is negative or larger than `dst.len()`.
    pub fn get_game_card_device_id(&mut self, dst: &mut [u8], size: sys::s64) -> crate::Result<()> {
        assert!(
            size >= 0 && size as usize <= dst.len(),
            "size is out of range for dst"
        );
        let res = unsafe {
            sys::fsDeviceOperatorGetGameCardDeviceId(
                &mut self.raw,
                dst.as_mut_ptr().cast(),
                dst.len(),
                size,
            )
        };
        crate::result::check(res)
    }

    /// Calls libnx's `fsDeviceOperatorGetGameCardErrorReportInfo`, which libnx does not
    /// document.
    pub fn get_game_card_error_report_info(
        &mut self,
    ) -> crate::Result<sys::FsGameCardErrorReportInfo> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out: sys::FsGameCardErrorReportInfo = unsafe { core::mem::zeroed() };
        let res =
            unsafe { sys::fsDeviceOperatorGetGameCardErrorReportInfo(&mut self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the game card handle.
    ///
    /// Calls `fsDeviceOperatorGetGameCardHandle`.
    pub fn get_game_card_handle(&mut self) -> crate::Result<sys::FsGameCardHandle> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out: sys::FsGameCardHandle = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::fsDeviceOperatorGetGameCardHandle(&mut self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }
    /// Gets the game card id set. Calls
    /// `fsDeviceOperatorGetGameCardIdSet`.
    pub fn get_game_card_id_set(&mut self, dst: &mut [u8]) -> crate::Result<()> {
        let res = unsafe {
            sys::fsDeviceOperatorGetGameCardIdSet(
                &mut self.raw,
                dst.as_mut_ptr().cast(),
                dst.len(),
                dst.len() as sys::s64,
            )
        };
        crate::result::check(res)
    }

    /// Calls libnx's `fsDeviceOperatorGetGameCardUpdatePartitionInfo`, which libnx does not
    /// document.
    pub fn get_game_card_update_partition_info(
        &mut self,
        handle: &sys::FsGameCardHandle,
    ) -> crate::Result<sys::FsGameCardUpdatePartitionInfo> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out: sys::FsGameCardUpdatePartitionInfo = unsafe { core::mem::zeroed() };
        let res = unsafe {
            sys::fsDeviceOperatorGetGameCardUpdatePartitionInfo(&mut self.raw, handle, &mut out)
        };
        crate::result::check(res)?;
        Ok(out)
    }
    /// Gets the MMC CID. Calls `fsDeviceOperatorGetMmcCid`.
    pub fn get_mmc_cid(&mut self, dst: &mut [u8]) -> crate::Result<()> {
        let res = unsafe {
            sys::fsDeviceOperatorGetMmcCid(
                &mut self.raw,
                dst.as_mut_ptr().cast(),
                dst.len(),
                dst.len() as sys::s64,
            )
        };
        crate::result::check(res)
    }
    /// Gets the MMC extended CSD. Calls `fsDeviceOperatorGetMmcExtendedCsd`.
    pub fn get_mmc_extended_csd(&mut self, dst: &mut [u8]) -> crate::Result<()> {
        let res = unsafe {
            sys::fsDeviceOperatorGetMmcExtendedCsd(
                &mut self.raw,
                dst.as_mut_ptr().cast(),
                dst.len(),
                dst.len() as sys::s64,
            )
        };
        crate::result::check(res)
    }

    /// Gets the mmc patrol count.
    ///
    /// Calls `fsDeviceOperatorGetMmcPatrolCount`.
    pub fn get_mmc_patrol_count(&mut self) -> crate::Result<u32> {
        let mut out: sys::u32_ = 0;
        let res = unsafe { sys::fsDeviceOperatorGetMmcPatrolCount(&mut self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the mmc speed mode.
    ///
    /// Calls `fsDeviceOperatorGetMmcSpeedMode`.
    pub fn get_mmc_speed_mode(&mut self) -> crate::Result<i64> {
        let mut out: sys::s64 = 0;
        let res = unsafe { sys::fsDeviceOperatorGetMmcSpeedMode(&mut self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }
    /// Gets the SD card CID. Calls `fsDeviceOperatorGetSdCardCid`.
    pub fn get_sd_card_cid(&mut self, dst: &mut [u8]) -> crate::Result<()> {
        let res = unsafe {
            sys::fsDeviceOperatorGetSdCardCid(
                &mut self.raw,
                dst.as_mut_ptr().cast(),
                dst.len(),
                dst.len() as sys::s64,
            )
        };
        crate::result::check(res)
    }

    /// Calls libnx's `fsDeviceOperatorGetSdCardProtectedAreaSize`, which libnx does not
    /// document.
    pub fn get_sd_card_protected_area_size(&mut self) -> crate::Result<i64> {
        let mut out: sys::s64 = 0;
        let res =
            unsafe { sys::fsDeviceOperatorGetSdCardProtectedAreaSize(&mut self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the sd card speed mode.
    ///
    /// Calls `fsDeviceOperatorGetSdCardSpeedMode`.
    pub fn get_sd_card_speed_mode(&mut self) -> crate::Result<i64> {
        let mut out: sys::s64 = 0;
        let res = unsafe { sys::fsDeviceOperatorGetSdCardSpeedMode(&mut self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the sd card user area size.
    ///
    /// Calls `fsDeviceOperatorGetSdCardUserAreaSize`.
    pub fn get_sd_card_user_area_size(&mut self) -> crate::Result<i64> {
        let mut out: sys::s64 = 0;
        let res = unsafe { sys::fsDeviceOperatorGetSdCardUserAreaSize(&mut self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns whether it is game card inserted.
    ///
    /// Calls `fsDeviceOperatorIsGameCardInserted`.
    pub fn is_game_card_inserted(&mut self) -> crate::Result<bool> {
        let mut out: bool = false;
        let res = unsafe { sys::fsDeviceOperatorIsGameCardInserted(&mut self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns whether it is sd card inserted.
    ///
    /// Calls `fsDeviceOperatorIsSdCardInserted`.
    pub fn is_sd_card_inserted(&mut self) -> crate::Result<bool> {
        let mut out: bool = false;
        let res = unsafe { sys::fsDeviceOperatorIsSdCardInserted(&mut self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }
}
impl EventNotifier {
    /// Returns the event of this notifier.
    ///
    /// Calls `fsEventNotifierGetEventHandle`.
    pub fn get_event_handle(&mut self, autoclear: bool) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::fsEventNotifierGetEventHandle(&mut self.raw, &mut out, autoclear) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out) })
    }
}
impl SaveDataInfoReader {
    /// Reads the next entries into `buf` and returns how many were written.
    ///
    /// A result of `0` means there are no more entries.
    pub fn read(&mut self, buf: &mut [sys::FsSaveDataInfo]) -> crate::Result<usize> {
        let mut total: sys::s64 = 0;
        // SAFETY: the count passed to libnx is the length of `buf`.
        let res = unsafe {
            sys::fsSaveDataInfoReaderRead(&mut self.raw, buf.as_mut_ptr(), buf.len(), &mut total)
        };
        crate::result::check(res)?;
        Ok(total.max(0) as usize)
    }
}

/// Deletes the save data file system.
///
/// Calls `fsDeleteSaveDataFileSystem`.
pub fn delete_save_data_file_system(application_id: sys::u64_) -> crate::Result<()> {
    let res = unsafe { sys::fsDeleteSaveDataFileSystem(application_id) };
    crate::result::check(res)
}

/// Calls libnx's `fsDeleteSaveDataFileSystemBySaveDataAttribute`, which libnx does not
/// document.
pub fn delete_save_data_file_system_by_save_data_attribute(
    save_data_space_id: sys::FsSaveDataSpaceId,
    attr: &sys::FsSaveDataAttribute,
) -> crate::Result<()> {
    let res =
        unsafe { sys::fsDeleteSaveDataFileSystemBySaveDataAttribute(save_data_space_id, attr) };
    crate::result::check(res)
}

/// Calls libnx's `fsDeleteSaveDataFileSystemBySaveDataSpaceId`, which libnx does not
/// document.
pub fn delete_save_data_file_system_by_save_data_space_id(
    save_data_space_id: sys::FsSaveDataSpaceId,
    save_id: sys::u64_,
) -> crate::Result<()> {
    let res =
        unsafe { sys::fsDeleteSaveDataFileSystemBySaveDataSpaceId(save_data_space_id, save_id) };
    crate::result::check(res)
}

/// Disables the auto save data creation.
///
/// Calls `fsDisableAutoSaveDataCreation`.
pub fn disable_auto_save_data_creation() -> crate::Result<()> {
    let res = unsafe { sys::fsDisableAutoSaveDataCreation() };
    crate::result::check(res)
}

/// Grows a save data file system.
///
/// Calls `fsExtendSaveDataFileSystem`.
pub fn extend_save_data_file_system(
    save_data_space_id: sys::FsSaveDataSpaceId,
    save_id: sys::u64_,
    data_size: sys::s64,
    journal_size: sys::s64,
) -> crate::Result<()> {
    let res = unsafe {
        sys::fsExtendSaveDataFileSystem(save_data_space_id, save_id, data_size, journal_size)
    };
    crate::result::check(res)
}

/// Gets the and clear error info.
///
/// Calls `fsGetAndClearErrorInfo`.
pub fn and_clear_error_info() -> crate::Result<sys::FsFileSystemProxyErrorInfo> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out: sys::FsFileSystemProxyErrorInfo = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::fsGetAndClearErrorInfo(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Gets the and clear memory report info.
///
/// Calls `fsGetAndClearMemoryReportInfo`.
pub fn and_clear_memory_report_info() -> crate::Result<sys::FsMemoryReportInfo> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out: sys::FsMemoryReportInfo = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::fsGetAndClearMemoryReportInfo(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Gets the content storage info index.
///
/// Calls `fsGetContentStorageInfoIndex`.
pub fn content_storage_info_index() -> crate::Result<i32> {
    let mut out: sys::s32 = 0;
    let res = unsafe { sys::fsGetContentStorageInfoIndex(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Gets the global access log mode.
///
/// Calls `fsGetGlobalAccessLogMode`.
pub fn global_access_log_mode() -> crate::Result<u32> {
    let mut out_mode: sys::u32_ = 0;
    let res = unsafe { sys::fsGetGlobalAccessLogMode(&mut out_mode) };
    crate::result::check(res)?;
    Ok(out_mode)
}

/// Gets the program id.
///
/// Calls `fsGetProgramId`.
pub fn program_id(path: &core::ffi::CStr, attr: sys::FsContentAttributes) -> crate::Result<u64> {
    let mut out: sys::u64_ = 0;
    let res = unsafe { sys::fsGetProgramId(&mut out, path.as_ptr(), attr) };
    crate::result::check(res)?;
    Ok(out)
}

/// Only available on 7.0.0+.
///
/// Calls `fsGetProgramIndexForAccessLog`.
pub fn program_index_for_access_log() -> crate::Result<(u32, u32)> {
    let mut out_program_index: sys::u32_ = 0;
    let mut out_program_count: sys::u32_ = 0;
    let res = unsafe {
        sys::fsGetProgramIndexForAccessLog(&mut out_program_index, &mut out_program_count)
    };
    crate::result::check(res)?;
    Ok((out_program_index, out_program_count))
}
/// Gets the rights id and key generation for `path`.
pub fn rights_id_and_key_generation_by_path(
    path: &core::ffi::CStr,
    attr: sys::FsContentAttributes,
) -> crate::Result<(sys::FsRightsId, sys::u8_)> {
    let mut rights_id: sys::FsRightsId = unsafe { mem::zeroed() };
    let mut key_generation = 0u8;
    let res = unsafe {
        sys::fsGetRightsIdAndKeyGenerationByPath(
            path.as_ptr(),
            attr,
            &mut key_generation,
            &mut rights_id,
        )
    };
    crate::result::check(res)?;
    Ok((rights_id, key_generation))
}
/// Gets the rights id for `path`.
pub fn rights_id_by_path(path: &core::ffi::CStr) -> crate::Result<sys::FsRightsId> {
    let mut rights_id: sys::FsRightsId = unsafe { mem::zeroed() };
    let res = unsafe { sys::fsGetRightsIdByPath(path.as_ptr(), &mut rights_id) };
    crate::result::check(res)?;
    Ok(rights_id)
}

/// Gets the Service object for the actual fsp-srv service session.
///
/// Calls `fsGetServiceSession`.
pub fn service_session() -> *mut sys::Service {
    unsafe { sys::fsGetServiceSession() }
}

/// Exit fsp-srv. Used automatically during app exit.
///
/// Calls `fsExit`.
pub fn exit() {
    // SAFETY: libnx manages the global state.
    unsafe {
        sys::fsExit();
    }
}

/// 5.0.0+ Configures the `FsPriority` of all filesystem commands issued within the current
/// thread.
///
/// Calls `fsSetPriority`.
pub fn set_priority(prio: sys::FsPriority) {
    // SAFETY: prio is passed through to libnx.
    unsafe {
        sys::fsSetPriority(prio);
    }
}

/// Initialize fsp-srv. Used automatically during app startup.
///
/// Calls `fsInitialize`.
pub fn initialize() -> crate::Result<()> {
    let res = unsafe { sys::fsInitialize() };
    crate::result::check(res)
}

/// Returns whether it is ex fat supported.
///
/// Calls `fsIsExFatSupported`.
pub fn is_ex_fat_supported() -> crate::Result<bool> {
    let mut out: bool = false;
    let res = unsafe { sys::fsIsExFatSupported(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Returns whether it is signed system partition on sd card valid.
///
/// Calls `fsIsSignedSystemPartitionOnSdCardValid`.
pub fn is_signed_system_partition_on_sd_card_valid() -> crate::Result<bool> {
    let mut out: bool = false;
    let res = unsafe { sys::fsIsSignedSystemPartitionOnSdCardValid(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}
impl FileSystem {
    /// Opens a BIS file system. Calls `fsOpenBisFileSystem`.
    pub fn bis_file_system(
        partition_id: sys::FsBisPartitionId,
        string: &core::ffi::CStr,
    ) -> crate::Result<Self> {
        let mut raw: sys::FsFileSystem = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::fsOpenBisFileSystem(&mut raw, partition_id, string.as_ptr()) };
        crate::result::check(res)?;
        Ok(Self { raw })
    }
}
impl Storage {
    /// Opens a BIS storage. Calls `fsOpenBisStorage`.
    pub fn bis_storage(partition_id: sys::FsBisPartitionId) -> crate::Result<Self> {
        let mut raw: sys::FsStorage = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::fsOpenBisStorage(&mut raw, partition_id) };
        crate::result::check(res)?;
        Ok(Self { raw })
    }
}
impl FileSystem {
    /// Opens a content storage file system. Calls `fsOpenContentStorageFileSystem`.
    pub fn content_storage_file_system(
        content_storage_id: sys::FsContentStorageId,
    ) -> crate::Result<Self> {
        let mut raw: sys::FsFileSystem = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::fsOpenContentStorageFileSystem(&mut raw, content_storage_id) };
        crate::result::check(res)?;
        Ok(Self { raw })
    }
}
impl FileSystem {
    /// Opens a custom storage file system. Calls `fsOpenCustomStorageFileSystem`.
    pub fn custom_storage_file_system(
        custom_storage_id: sys::FsCustomStorageId,
    ) -> crate::Result<Self> {
        let mut raw: sys::FsFileSystem = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::fsOpenCustomStorageFileSystem(&mut raw, custom_storage_id) };
        crate::result::check(res)?;
        Ok(Self { raw })
    }
}
impl FileSystem {
    /// Opens the data file system of the current process. Calls `fsOpenDataFileSystemByCurrentProcess`.
    pub fn data_file_system_by_current_process() -> crate::Result<Self> {
        let mut raw: sys::FsFileSystem = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::fsOpenDataFileSystemByCurrentProcess(&mut raw) };
        crate::result::check(res)?;
        Ok(Self { raw })
    }
}
impl FileSystem {
    /// Opens a data file system by program id. Calls `fsOpenDataFileSystemByProgramId`.
    pub fn data_file_system_by_program_id(program_id: sys::u64_) -> crate::Result<Self> {
        let mut raw: sys::FsFileSystem = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::fsOpenDataFileSystemByProgramId(&mut raw, program_id) };
        crate::result::check(res)?;
        Ok(Self { raw })
    }
}
impl Storage {
    /// Opens a data storage by data id. Calls `fsOpenDataStorageByDataId`.
    pub fn data_storage_by_data_id(
        data_id: sys::u64_,
        storage_id: sys::NcmStorageId,
    ) -> crate::Result<Self> {
        let mut raw: sys::FsStorage = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::fsOpenDataStorageByDataId(&mut raw, data_id, storage_id) };
        crate::result::check(res)?;
        Ok(Self { raw })
    }
}
impl DeviceOperator {
    /// Opens the game card device operator. Calls `fsOpenDeviceOperator`.
    pub fn device_operator() -> crate::Result<Self> {
        let mut raw: sys::FsDeviceOperator = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::fsOpenDeviceOperator(&mut raw) };
        crate::result::check(res)?;
        Ok(Self { raw })
    }
}
impl FileSystem {
    /// Opens a file system with a content id and attributes. Calls `fsOpenFileSystemWithId`.
    pub fn file_system_with_id(
        id: sys::u64_,
        fs_type: sys::FsFileSystemType,
        content_path: &core::ffi::CStr,
        attr: sys::FsContentAttributes,
    ) -> crate::Result<Self> {
        let mut raw: sys::FsFileSystem = unsafe { core::mem::zeroed() };
        let res = unsafe {
            sys::fsOpenFileSystemWithId(&mut raw, id, fs_type, content_path.as_ptr(), attr)
        };
        crate::result::check(res)?;
        Ok(Self { raw })
    }
}
impl FileSystem {
    /// Opens a file system from a patch and content id. Calls `fsOpenFileSystemWithPatch`.
    pub fn file_system_with_patch(
        id: sys::u64_,
        fs_type: sys::FsFileSystemType,
    ) -> crate::Result<Self> {
        let mut raw: sys::FsFileSystem = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::fsOpenFileSystemWithPatch(&mut raw, id, fs_type) };
        crate::result::check(res)?;
        Ok(Self { raw })
    }
}
impl FileSystem {
    /// Opens a game card file system. Calls `fsOpenGameCardFileSystem`.
    pub fn game_card_file_system(
        handle: &sys::FsGameCardHandle,
        partition: sys::FsGameCardPartition,
    ) -> crate::Result<Self> {
        let mut raw: sys::FsFileSystem = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::fsOpenGameCardFileSystem(&mut raw, handle, partition) };
        crate::result::check(res)?;
        Ok(Self { raw })
    }
}
impl FileSystem {
    /// Opens a host file system at `path`. Calls `fsOpenHostFileSystem`.
    pub fn host_file_system(path: &core::ffi::CStr) -> crate::Result<Self> {
        let mut raw: sys::FsFileSystem = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::fsOpenHostFileSystem(&mut raw, path.as_ptr()) };
        crate::result::check(res)?;
        Ok(Self { raw })
    }
}
impl FileSystem {
    /// Opens a host file system at `path` with `flags`. Calls `fsOpenHostFileSystemWithOption`.
    pub fn host_file_system_with_option(
        path: &core::ffi::CStr,
        flags: sys::u32_,
    ) -> crate::Result<Self> {
        let mut raw: sys::FsFileSystem = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::fsOpenHostFileSystemWithOption(&mut raw, path.as_ptr(), flags) };
        crate::result::check(res)?;
        Ok(Self { raw })
    }
}
impl FileSystem {
    /// Opens an image directory file system. Calls `fsOpenImageDirectoryFileSystem`.
    pub fn image_directory_file_system(
        image_directory_id: sys::FsImageDirectoryId,
    ) -> crate::Result<Self> {
        let mut raw: sys::FsFileSystem = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::fsOpenImageDirectoryFileSystem(&mut raw, image_directory_id) };
        crate::result::check(res)?;
        Ok(Self { raw })
    }
}
impl FileSystem {
    /// Opens a read-only save data file system. Calls `fsOpenReadOnlySaveDataFileSystem`.
    pub fn read_only_save_data_file_system(
        save_data_space_id: sys::FsSaveDataSpaceId,
        attr: &sys::FsSaveDataAttribute,
    ) -> crate::Result<Self> {
        let mut raw: sys::FsFileSystem = unsafe { core::mem::zeroed() };
        let res =
            unsafe { sys::fsOpenReadOnlySaveDataFileSystem(&mut raw, save_data_space_id, attr) };
        crate::result::check(res)?;
        Ok(Self { raw })
    }
}
impl FileSystem {
    /// Opens a save data file system. Calls `fsOpenSaveDataFileSystem`.
    pub fn save_data_file_system(
        save_data_space_id: sys::FsSaveDataSpaceId,
        attr: &sys::FsSaveDataAttribute,
    ) -> crate::Result<Self> {
        let mut raw: sys::FsFileSystem = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::fsOpenSaveDataFileSystem(&mut raw, save_data_space_id, attr) };
        crate::result::check(res)?;
        Ok(Self { raw })
    }
}
impl FileSystem {
    /// Opens a save data file system by system save data id. Calls `fsOpenSaveDataFileSystemBySystemSaveDataId`.
    pub fn save_data_file_system_by_system_save_data_id(
        save_data_space_id: sys::FsSaveDataSpaceId,
        attr: &sys::FsSaveDataAttribute,
    ) -> crate::Result<Self> {
        let mut raw: sys::FsFileSystem = unsafe { core::mem::zeroed() };
        let res = unsafe {
            sys::fsOpenSaveDataFileSystemBySystemSaveDataId(&mut raw, save_data_space_id, attr)
        };
        crate::result::check(res)?;
        Ok(Self { raw })
    }
}
impl SaveDataInfoReader {
    /// Opens a reader over save data info. Calls `fsOpenSaveDataInfoReader`.
    pub fn save_data_info_reader(
        save_data_space_id: sys::FsSaveDataSpaceId,
    ) -> crate::Result<Self> {
        let mut raw: sys::FsSaveDataInfoReader = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::fsOpenSaveDataInfoReader(&mut raw, save_data_space_id) };
        crate::result::check(res)?;
        Ok(Self { raw })
    }
}
impl SaveDataInfoReader {
    /// Opens a save data info reader with a filter. Calls `fsOpenSaveDataInfoReaderWithFilter`.
    pub fn save_data_info_reader_with_filter(
        save_data_space_id: sys::FsSaveDataSpaceId,
        save_data_filter: &sys::FsSaveDataFilter,
    ) -> crate::Result<Self> {
        let mut raw: sys::FsSaveDataInfoReader = unsafe { core::mem::zeroed() };
        let res = unsafe {
            sys::fsOpenSaveDataInfoReaderWithFilter(&mut raw, save_data_space_id, save_data_filter)
        };
        crate::result::check(res)?;
        Ok(Self { raw })
    }
}
impl EventNotifier {
    /// Opens the SD card detection event notifier. Calls `fsOpenSdCardDetectionEventNotifier`.
    pub fn sd_card_detection_event_notifier() -> crate::Result<Self> {
        let mut raw: sys::FsEventNotifier = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::fsOpenSdCardDetectionEventNotifier(&mut raw) };
        crate::result::check(res)?;
        Ok(Self { raw })
    }
}
impl FileSystem {
    /// Opens a bcat save data file system. Calls `fsOpen_BcatSaveData`.
    pub fn _bcat_save_data(application_id: sys::u64_) -> crate::Result<Self> {
        let mut raw: sys::FsFileSystem = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::fsOpen_BcatSaveData(&mut raw, application_id) };
        crate::result::check(res)?;
        Ok(Self { raw })
    }
}
impl FileSystem {
    /// Opens the cache storage file system. Calls `fsOpen_CacheStorage`.
    pub fn _cache_storage(
        application_id: sys::u64_,
        save_data_index: sys::u16_,
    ) -> crate::Result<Self> {
        let mut raw: sys::FsFileSystem = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::fsOpen_CacheStorage(&mut raw, application_id, save_data_index) };
        crate::result::check(res)?;
        Ok(Self { raw })
    }
}
impl FileSystem {
    /// Opens a device save data file system. Calls `fsOpen_DeviceSaveData`.
    pub fn _device_save_data(application_id: sys::u64_) -> crate::Result<Self> {
        let mut raw: sys::FsFileSystem = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::fsOpen_DeviceSaveData(&mut raw, application_id) };
        crate::result::check(res)?;
        Ok(Self { raw })
    }
}
impl FileSystem {
    /// Opens a save data file system for a user. Calls `fsOpen_SaveData`.
    pub fn _save_data(application_id: sys::u64_, uid: sys::AccountUid) -> crate::Result<Self> {
        let mut raw: sys::FsFileSystem = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::fsOpen_SaveData(&mut raw, application_id, uid) };
        crate::result::check(res)?;
        Ok(Self { raw })
    }
}
impl FileSystem {
    /// Opens a read-only save data file system for a user. Calls `fsOpen_SaveDataReadOnly`.
    pub fn _save_data_read_only(
        application_id: sys::u64_,
        uid: sys::AccountUid,
    ) -> crate::Result<Self> {
        let mut raw: sys::FsFileSystem = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::fsOpen_SaveDataReadOnly(&mut raw, application_id, uid) };
        crate::result::check(res)?;
        Ok(Self { raw })
    }
}
impl FileSystem {
    /// Opens a system bcat save data file system. Calls `fsOpen_SystemBcatSaveData`.
    pub fn _system_bcat_save_data(system_save_data_id: sys::u64_) -> crate::Result<Self> {
        let mut raw: sys::FsFileSystem = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::fsOpen_SystemBcatSaveData(&mut raw, system_save_data_id) };
        crate::result::check(res)?;
        Ok(Self { raw })
    }
}
impl FileSystem {
    /// Opens a system save data file system. Calls `fsOpen_SystemSaveData`.
    pub fn _system_save_data(
        save_data_space_id: sys::FsSaveDataSpaceId,
        system_save_data_id: sys::u64_,
        uid: sys::AccountUid,
    ) -> crate::Result<Self> {
        let mut raw: sys::FsFileSystem = unsafe { core::mem::zeroed() };
        let res = unsafe {
            sys::fsOpen_SystemSaveData(&mut raw, save_data_space_id, system_save_data_id, uid)
        };
        crate::result::check(res)?;
        Ok(Self { raw })
    }
}
impl FileSystem {
    /// Opens the temporary storage file system. Calls `fsOpen_TemporaryStorage`.
    pub fn _temporary_storage() -> crate::Result<Self> {
        let mut raw: sys::FsFileSystem = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::fsOpen_TemporaryStorage(&mut raw) };
        crate::result::check(res)?;
        Ok(Self { raw })
    }
}

/// Appends text to the file access log on the SD card.
///
/// Calls `fsOutputAccessLogToSdCard`.
pub fn output_access_log_to_sd_card(log: &core::ffi::CStr, size: usize) -> crate::Result<()> {
    let res = unsafe { sys::fsOutputAccessLogToSdCard(log.as_ptr(), size) };
    crate::result::check(res)
}
/// Reads save data filesystem extra data into `buf`.
pub fn read_save_data_file_system_extra_data(
    buf: &mut [u8],
    save_id: sys::u64_,
) -> crate::Result<()> {
    let res = unsafe {
        sys::fsReadSaveDataFileSystemExtraData(buf.as_mut_ptr().cast(), buf.len(), save_id)
    };
    crate::result::check(res)
}
/// Reads save data filesystem extra data by space id into `buf`.
pub fn read_save_data_file_system_extra_data_by_save_data_space_id(
    buf: &mut [u8],
    save_data_space_id: sys::FsSaveDataSpaceId,
    save_id: sys::u64_,
) -> crate::Result<()> {
    let res = unsafe {
        sys::fsReadSaveDataFileSystemExtraDataBySaveDataSpaceId(
            buf.as_mut_ptr().cast(),
            buf.len(),
            save_data_space_id,
            save_id,
        )
    };
    crate::result::check(res)
}

/// Sets the global access log mode.
///
/// Calls `fsSetGlobalAccessLogMode`.
pub fn set_global_access_log_mode(mode: sys::u32_) -> crate::Result<()> {
    let res = unsafe { sys::fsSetGlobalAccessLogMode(mode) };
    crate::result::check(res)
}
/// Writes save data filesystem extra data from `buf`.
pub fn write_save_data_file_system_extra_data(
    buf: &[u8],
    save_data_space_id: sys::FsSaveDataSpaceId,
    save_id: sys::u64_,
) -> crate::Result<()> {
    let res = unsafe {
        sys::fsWriteSaveDataFileSystemExtraData(
            buf.as_ptr().cast(),
            buf.len(),
            save_data_space_id,
            save_id,
        )
    };
    crate::result::check(res)
}

/// Creates the save data file system.
///
/// Calls `fsCreateSaveDataFileSystem`.
pub fn create_save_data_file_system(
    attr: &sys::FsSaveDataAttribute,
    creation_info: &sys::FsSaveDataCreationInfo,
    meta: &sys::FsSaveDataMetaInfo,
) -> crate::Result<()> {
    let res = unsafe { sys::fsCreateSaveDataFileSystem(attr, creation_info, meta) };
    crate::result::check(res)
}

/// Calls libnx's `fsCreateSaveDataFileSystemBySystemSaveDataId`, which libnx does not
/// document.
pub fn create_save_data_file_system_by_system_save_data_id(
    attr: &sys::FsSaveDataAttribute,
    creation_info: &sys::FsSaveDataCreationInfo,
) -> crate::Result<()> {
    let res = unsafe { sys::fsCreateSaveDataFileSystemBySystemSaveDataId(attr, creation_info) };
    crate::result::check(res)
}

/// Creates the system save data.
///
/// Calls `fsCreate_SystemSaveData`.
pub fn create_system_save_data(
    save_data_space_id: sys::FsSaveDataSpaceId,
    system_save_data_id: sys::u64_,
    size: sys::s64,
    journal_size: sys::s64,
    flags: sys::u32_,
) -> crate::Result<()> {
    let res = unsafe {
        sys::fsCreate_SystemSaveData(
            save_data_space_id,
            system_save_data_id,
            size,
            journal_size,
            flags,
        )
    };
    crate::result::check(res)
}

/// Creates the system save data with owner.
///
/// Calls `fsCreate_SystemSaveDataWithOwner`.
pub fn create_system_save_data_with_owner(
    save_data_space_id: sys::FsSaveDataSpaceId,
    system_save_data_id: sys::u64_,
    uid: sys::AccountUid,
    owner_id: sys::u64_,
    size: sys::s64,
    journal_size: sys::s64,
    flags: sys::u32_,
) -> crate::Result<()> {
    let res = unsafe {
        sys::fsCreate_SystemSaveDataWithOwner(
            save_data_space_id,
            system_save_data_id,
            uid,
            owner_id,
            size,
            journal_size,
            flags,
        )
    };
    crate::result::check(res)
}

/// Creates the temporary storage.
///
/// Calls `fsCreate_TemporaryStorage`.
pub fn create_temporary_storage(
    application_id: sys::u64_,
    owner_id: sys::u64_,
    size: sys::s64,
    flags: sys::u32_,
) -> crate::Result<()> {
    let res = unsafe { sys::fsCreate_TemporaryStorage(application_id, owner_id, size, flags) };
    crate::result::check(res)
}
