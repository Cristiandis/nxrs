//! Loader service wrappers from `switch/services/ldr.h`.
//!
//! [`LdrShell`], [`LdrDmnt`], and [`LdrPm`] are exclusive guards for
//! `ldr:shell`, `ldr:dmnt`, and `ldr:pm`.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::ldr::LdrPm;
//!
//! let ldr = LdrPm::open()?.expect("ldr:pm already open");
//! # let _ = ldr;
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use core::mem;
use nxrs_sys as sys;

static SHELL_OPEN: Guard = Guard::new();
static DMNT_OPEN: Guard = Guard::new();
static PM_OPEN: Guard = Guard::new();

/// An exclusive guard for the global `ldr:shell` service.
pub struct LdrShell {
    _private: (),
}

impl LdrShell {
    /// Initializes the `ldr:shell` service.
    ///
    /// Returns `None` when another [`LdrShell`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !SHELL_OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only `ldr:shell` guard.
        let res = unsafe { sys::ldrShellInitialize() };
        if let Err(err) = crate::result::check(res) {
            SHELL_OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Sets program arguments.
    pub fn set_program_arguments(&self, program_id: u64, args: &[u8]) -> crate::Result<()> {
        let res = unsafe {
            sys::ldrShellSetProgramArguments(program_id, args.as_ptr().cast(), args.len())
        };
        crate::result::check(res)
    }

    /// Flushes the program arguments.
    pub fn flush_arguments(&self) -> crate::Result<()> {
        let res = unsafe { sys::ldrShellFlushArguments() };
        crate::result::check(res)
    }
}

impl Drop for LdrShell {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `ldr:shell` service.
        unsafe {
            sys::ldrShellExit();
        }
        SHELL_OPEN.release();
    }
}

/// An exclusive guard for the global `ldr:dmnt` service.
pub struct LdrDmnt {
    _private: (),
}

impl LdrDmnt {
    /// Initializes the `ldr:dmnt` service.
    ///
    /// Returns `None` when another [`LdrDmnt`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !DMNT_OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only `ldr:dmnt` guard.
        let res = unsafe { sys::ldrDmntInitialize() };
        if let Err(err) = crate::result::check(res) {
            DMNT_OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Sets program arguments.
    pub fn set_program_arguments(&self, program_id: u64, args: &[u8]) -> crate::Result<()> {
        let res = unsafe {
            sys::ldrDmntSetProgramArguments(program_id, args.as_ptr().cast(), args.len())
        };
        crate::result::check(res)
    }

    /// Flushes the program arguments.
    pub fn flush_arguments(&self) -> crate::Result<()> {
        let res = unsafe { sys::ldrDmntFlushArguments() };
        crate::result::check(res)
    }

    /// Gets process module info into `out_module_infos`.
    ///
    /// Returns the number of output entries.
    pub fn process_module_info(
        &self,
        pid: u64,
        out_module_infos: &mut [sys::LoaderModuleInfo],
    ) -> crate::Result<usize> {
        let mut num_out: sys::s32 = 0;
        let res = unsafe {
            sys::ldrDmntGetProcessModuleInfo(
                pid,
                out_module_infos.as_mut_ptr(),
                out_module_infos.len(),
                &mut num_out,
            )
        };
        crate::result::check(res)?;
        Ok(num_out.max(0) as usize)
    }
}

impl Drop for LdrDmnt {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `ldr:dmnt` service.
        unsafe {
            sys::ldrDmntExit();
        }
        DMNT_OPEN.release();
    }
}

/// An exclusive guard for the global `ldr:pm` service.
pub struct LdrPm {
    _private: (),
}

impl LdrPm {
    /// Initializes the `ldr:pm` service.
    ///
    /// Returns `None` when another [`LdrPm`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !PM_OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only `ldr:pm` guard.
        let res = unsafe { sys::ldrPmInitialize() };
        if let Err(err) = crate::result::check(res) {
            PM_OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Creates a process.
    ///
    /// Returns the output process handle.
    pub fn create_process(
        &self,
        pin_id: u64,
        flags: u32,
        reslimit_h: sys::Handle,
        attrs: &sys::LoaderProgramAttributes,
    ) -> crate::Result<sys::Handle> {
        let mut out: sys::Handle = 0;
        let res = unsafe { sys::ldrPmCreateProcess(pin_id, flags, reslimit_h, attrs, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets program info.
    pub fn program_info(
        &self,
        loc: &sys::NcmProgramLocation,
        attrs: &sys::LoaderProgramAttributes,
    ) -> crate::Result<sys::LoaderProgramInfo> {
        let mut out: sys::LoaderProgramInfo = unsafe { mem::zeroed() };
        let res = unsafe { sys::ldrPmGetProgramInfo(loc, attrs, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets V1 program info.
    pub fn program_info_v1(
        &self,
        loc: &sys::NcmProgramLocation,
    ) -> crate::Result<sys::LoaderProgramInfoV1> {
        let mut out: sys::LoaderProgramInfoV1 = unsafe { mem::zeroed() };
        let res = unsafe { sys::ldrPmGetProgramInfoV1(loc, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Pins a program and returns the pin id.
    pub fn pin_program(&self, loc: &sys::NcmProgramLocation) -> crate::Result<u64> {
        let mut out: u64 = 0;
        let res = unsafe { sys::ldrPmPinProgram(loc, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Unpins a program.
    pub fn unpin_program(&self, pin_id: u64) -> crate::Result<()> {
        let res = unsafe { sys::ldrPmUnpinProgram(pin_id) };
        crate::result::check(res)
    }

    /// Enables or disables program verification.
    pub fn set_enabled_program_verification(&self, enabled: bool) -> crate::Result<()> {
        let res = unsafe { sys::ldrPmSetEnabledProgramVerification(enabled) };
        crate::result::check(res)
    }
}

impl Drop for LdrPm {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `ldr:pm` service.
        unsafe {
            sys::ldrPmExit();
        }
        PM_OPEN.release();
    }
}

/// Gets the Service object for the actual ldr:dmnt service session.
///
/// Calls `ldrDmntGetServiceSession`.
pub fn ldr_dmnt_get_service_session() -> *mut sys::Service {
    unsafe { sys::ldrDmntGetServiceSession() }
}

/// Gets the Service object for the actual ldr:pm service session.
///
/// Calls `ldrPmGetServiceSession`.
pub fn ldr_pm_get_service_session() -> *mut sys::Service {
    unsafe { sys::ldrPmGetServiceSession() }
}

/// Gets the Service object for the actual ldr:shel service session.
///
/// Calls `ldrShellGetServiceSession`.
pub fn ldr_shell_get_service_session() -> *mut sys::Service {
    unsafe { sys::ldrShellGetServiceSession() }
}
