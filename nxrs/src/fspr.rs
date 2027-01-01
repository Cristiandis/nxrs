//! File system permissions of processes (`fsp-pr`).
//!
//! [`FsPr`] is for system modules that start programs.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::fspr::FsPr;
//!
//! let service = FsPr::open()?.expect("fspr is already open");
//! # drop(service);
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

/// An exclusive guard for the `fspr` service.
pub struct FsPr {
    _private: (),
}

impl FsPr {
    /// Opens the service.
    ///
    /// Returns `None` when another [`FsPr`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only guard.
        let res = unsafe { sys::fsprInitialize() };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Registers a process and its file system access rights.
    ///
    /// `access_header` and `access_control` come from the program's metadata.
    pub fn register_program(
        &self,
        process_id: u64,
        program_id: u64,
        storage_id: sys::NcmStorageId,
        access_header: &[u8],
        access_control: &[u8],
        access_control_restriction_mode: u8,
    ) -> crate::Result<()> {
        // SAFETY: each pointer is paired with the length of its slice.
        let res = unsafe {
            sys::fsprRegisterProgram(
                process_id,
                program_id,
                storage_id,
                access_header.as_ptr().cast(),
                access_header.len(),
                access_control.as_ptr().cast(),
                access_control.len(),
                access_control_restriction_mode,
            )
        };
        crate::result::check(res)
    }

    /// Removes a process.
    pub fn unregister_program(&self, process_id: u64) -> crate::Result<()> {
        // SAFETY: the service is open and the arguments are plain values.
        crate::result::check(unsafe { sys::fsprUnregisterProgram(process_id) })
    }

    /// Makes this process the one that `fsp-pr` serves.
    pub fn set_current_process(&self) -> crate::Result<()> {
        // SAFETY: the service is open and the arguments are plain values.
        crate::result::check(unsafe { sys::fsprSetCurrentProcess() })
    }

    /// Turns program signature checks on or off.
    pub fn set_program_verification_enabled(&self, enabled: bool) -> crate::Result<()> {
        // SAFETY: the service is open and the arguments are plain values.
        crate::result::check(unsafe { sys::fsprSetEnabledProgramVerification(enabled) })
    }
}

impl Drop for FsPr {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open service.
        unsafe { sys::fsprExit() };
        OPEN.release();
    }
}
