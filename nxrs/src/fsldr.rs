//! Program code file systems (`fsp-ldr`).
//!
//! [`FsLdr`] is for system modules that load programs.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::fsldr::FsLdr;
//!
//! let service = FsLdr::open()?.expect("fsldr is already open");
//! # drop(service);
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::fs::{FS_MAX_PATH, FileSystem};
use crate::guard::Guard;
use core::ffi::CStr;
use core::mem;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

/// An exclusive guard for the `fsldr` service.
pub struct FsLdr {
    _private: (),
}

impl FsLdr {
    /// Opens the service.
    ///
    /// Returns `None` when another [`FsLdr`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only guard.
        let res = unsafe { sys::fsldrInitialize() };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Opens the code of a program, and returns its signature data with it.
    ///
    /// # Panics
    ///
    /// Panics if `path` is longer than `FS_MAX_PATH` with its terminator.
    pub fn open_code_file_system(
        &self,
        program_id: u64,
        storage_id: sys::NcmStorageId,
        path: &CStr,
        attributes: sys::FsContentAttributes,
    ) -> crate::Result<(sys::FsCodeInfo, FileSystem)> {
        assert!(path.to_bytes().len() < FS_MAX_PATH, "path is too long");
        // SAFETY: zero is a valid value for both plain structs.
        let (mut info, mut raw) = unsafe { (mem::zeroed(), mem::zeroed()) };
        // SAFETY: the outputs are writable and `path` is NUL-terminated.
        crate::result::check(unsafe {
            sys::fsldrOpenCodeFileSystem(
                &mut info,
                program_id,
                storage_id,
                path.as_ptr(),
                attributes,
                &mut raw,
            )
        })?;
        Ok((info, FileSystem::from_raw(raw)))
    }

    /// Returns whether the program of a process comes from an archive.
    pub fn is_archived_program(&self, process_id: u64) -> crate::Result<bool> {
        let mut out = false;
        // SAFETY: `out` is writable and the service is open.
        crate::result::check(unsafe { sys::fsldrIsArchivedProgram(process_id, &mut out) })?;
        Ok(out)
    }
}

impl Drop for FsLdr {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open service.
        unsafe { sys::fsldrExit() };
        OPEN.release();
    }
}
