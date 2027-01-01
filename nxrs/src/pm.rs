//! Process management service wrappers from `switch/services/pm.h`.
//!
//! The `pm:dmnt`, `pm:info`, `pm:shell`, and `pm:bm` sessions are wrapped as
//! exclusive guards. Each guard initializes its service on creation and exits
//! it in `Drop`.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::pm::PmDmnt;
//!
//! if let Some(pm) = PmDmnt::open()? {
//!     let pid = pm.application_process_id()?;
//! #   let _ = pid;
//! }
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use core::mem;
use nxrs_sys as sys;

static PMDMNT_OPEN: Guard = Guard::new();
static PMINFO_OPEN: Guard = Guard::new();
static PMSHELL_OPEN: Guard = Guard::new();
static PMBM_OPEN: Guard = Guard::new();

/// An exclusive guard for the `pm:dmnt` session.
pub struct PmDmnt {
    _private: (),
}

impl PmDmnt {
    /// Initializes `pm:dmnt` and returns a guard.
    ///
    /// Returns `None` when another [`PmDmnt`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !PMDMNT_OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only `pm:dmnt` guard.
        let res = unsafe { sys::pmdmntInitialize() };
        if let Err(err) = crate::result::check(res) {
            PMDMNT_OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Returns JIT debug process ids into `out`.
    ///
    /// Calls `pmdmntGetJitDebugProcessIdList`. Returns the number of
    /// entries written, at most `out.len()`.
    pub fn jit_debug_process_id_list(&self, out: &mut [u64]) -> crate::Result<usize> {
        let mut count: u32 = 0;
        let res =
            unsafe { sys::pmdmntGetJitDebugProcessIdList(&mut count, out.as_mut_ptr(), out.len()) };
        crate::result::check(res)?;
        Ok((count as usize).min(out.len()))
    }

    /// Starts the process with id `pid`.
    pub fn start_process(&self, pid: u64) -> crate::Result<()> {
        let res = unsafe { sys::pmdmntStartProcess(pid) };
        crate::result::check(res)
    }

    /// Returns the process id for `program_id`.
    pub fn process_id(&self, program_id: u64) -> crate::Result<u64> {
        let mut pid: u64 = 0;
        let res = unsafe { sys::pmdmntGetProcessId(&mut pid, program_id) };
        crate::result::check(res)?;
        Ok(pid)
    }

    /// Returns the application process id.
    pub fn application_process_id(&self) -> crate::Result<u64> {
        let mut pid: u64 = 0;
        let res = unsafe { sys::pmdmntGetApplicationProcessId(&mut pid) };
        crate::result::check(res)?;
        Ok(pid)
    }

    /// Clears the hook selected by `which`.
    pub fn clear_hook(&self, which: u32) -> crate::Result<()> {
        let res = unsafe { sys::pmdmntClearHook(which) };
        crate::result::check(res)
    }

    /// Returns the program id for process `pid`.
    pub fn program_id(&self, pid: u64) -> crate::Result<u64> {
        let mut program_id: u64 = 0;
        let res = unsafe { sys::pmdmntGetProgramId(&mut program_id, pid) };
        crate::result::check(res)?;
        Ok(program_id)
    }
}

impl Drop for PmDmnt {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `pm:dmnt` session.
        unsafe {
            sys::pmdmntExit();
        }
        PMDMNT_OPEN.release();
    }
}

/// An exclusive guard for the `pm:info` session.
pub struct PmInfo {
    _private: (),
}

impl PmInfo {
    /// Initializes `pm:info` and returns a guard.
    ///
    /// Returns `None` when another [`PmInfo`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !PMINFO_OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only `pm:info` guard.
        let res = unsafe { sys::pminfoInitialize() };
        if let Err(err) = crate::result::check(res) {
            PMINFO_OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Returns the program id for process `pid`.
    pub fn program_id(&self, pid: u64) -> crate::Result<u64> {
        let mut program_id: u64 = 0;
        let res = unsafe { sys::pminfoGetProgramId(&mut program_id, pid) };
        crate::result::check(res)?;
        Ok(program_id)
    }

    /// Returns the current applet resource limit values.
    pub fn applet_current_resource_limit_values(
        &self,
    ) -> crate::Result<sys::PmResourceLimitValues> {
        let mut out: sys::PmResourceLimitValues = unsafe { mem::zeroed() };
        let res = unsafe { sys::pminfoGetAppletCurrentResourceLimitValues(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns the peak applet resource limit values.
    pub fn applet_peak_resource_limit_values(&self) -> crate::Result<sys::PmResourceLimitValues> {
        let mut out: sys::PmResourceLimitValues = unsafe { mem::zeroed() };
        let res = unsafe { sys::pminfoGetAppletPeakResourceLimitValues(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }
}

impl Drop for PmInfo {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `pm:info` session.
        unsafe {
            sys::pminfoExit();
        }
        PMINFO_OPEN.release();
    }
}

/// An exclusive guard for the `pm:shell` session.
pub struct PmShell {
    _private: (),
}

impl PmShell {
    /// Initializes `pm:shell` and returns a guard.
    ///
    /// Returns `None` when another [`PmShell`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !PMSHELL_OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only `pm:shell` guard.
        let res = unsafe { sys::pmshellInitialize() };
        if let Err(err) = crate::result::check(res) {
            PMSHELL_OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Terminates process `process_id`.
    pub fn terminate_process(&self, process_id: u64) -> crate::Result<()> {
        let res = unsafe { sys::pmshellTerminateProcess(process_id) };
        crate::result::check(res)
    }

    /// Terminates the program `program_id`.
    pub fn terminate_program(&self, program_id: u64) -> crate::Result<()> {
        let res = unsafe { sys::pmshellTerminateProgram(program_id) };
        crate::result::check(res)
    }

    /// Returns the next process event info.
    pub fn process_event_info(&self) -> crate::Result<sys::PmProcessEventInfo> {
        let mut out: sys::PmProcessEventInfo = unsafe { mem::zeroed() };
        let res = unsafe { sys::pmshellGetProcessEventInfo(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Cleans up the process with id `pid`.
    pub fn cleanup_process(&self, pid: u64) -> crate::Result<()> {
        let res = unsafe { sys::pmshellCleanupProcess(pid) };
        crate::result::check(res)
    }

    /// Clears the JIT debug occurred flag for `pid`.
    pub fn clear_jit_debug_occurred(&self, pid: u64) -> crate::Result<()> {
        let res = unsafe { sys::pmshellClearJitDebugOccured(pid) };
        crate::result::check(res)
    }

    /// Notifies that the boot has finished.
    pub fn notify_boot_finished(&self) -> crate::Result<()> {
        let res = unsafe { sys::pmshellNotifyBootFinished() };
        crate::result::check(res)
    }

    /// Returns the application process id for the shell.
    pub fn application_process_id_for_shell(&self) -> crate::Result<u64> {
        let mut pid: u64 = 0;
        let res = unsafe { sys::pmshellGetApplicationProcessIdForShell(&mut pid) };
        crate::result::check(res)?;
        Ok(pid)
    }

    /// Boosts the system memory resource limit by `boost_size`.
    pub fn boost_system_memory_resource_limit(&self, boost_size: u64) -> crate::Result<()> {
        let res = unsafe { sys::pmshellBoostSystemMemoryResourceLimit(boost_size) };
        crate::result::check(res)
    }

    /// Boosts the application thread resource limit.
    pub fn boost_application_thread_resource_limit(&self) -> crate::Result<()> {
        let res = unsafe { sys::pmshellBoostApplicationThreadResourceLimit() };
        crate::result::check(res)
    }

    /// Boosts the system thread resource limit.
    pub fn boost_system_thread_resource_limit(&self) -> crate::Result<()> {
        let res = unsafe { sys::pmshellBoostSystemThreadResourceLimit() };
        crate::result::check(res)
    }

    /// Returns the process id for `program_id`.
    pub fn process_id(&self, program_id: u64) -> crate::Result<u64> {
        let mut pid: u64 = 0;
        let res = unsafe { sys::pmshellGetProcessId(&mut pid, program_id) };
        crate::result::check(res)?;
        Ok(pid)
    }
}

impl Drop for PmShell {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `pm:shell` session.
        unsafe {
            sys::pmshellExit();
        }
        PMSHELL_OPEN.release();
    }
}

/// An exclusive guard for the `pm:bm` session.
pub struct PmBm {
    _private: (),
}

impl PmBm {
    /// Initializes `pm:bm` and returns a guard.
    ///
    /// Returns `None` when another [`PmBm`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !PMBM_OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only `pm:bm` guard.
        let res = unsafe { sys::pmbmInitialize() };
        if let Err(err) = crate::result::check(res) {
            PMBM_OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Returns the boot mode.
    pub fn boot_mode(&self) -> crate::Result<sys::PmBootMode> {
        let mut mode: sys::PmBootMode = 0;
        let res = unsafe { sys::pmbmGetBootMode(&mut mode) };
        crate::result::check(res)?;
        Ok(mode)
    }

    /// Sets maintenance boot mode.
    pub fn set_maintenance_boot(&self) -> crate::Result<()> {
        let res = unsafe { sys::pmbmSetMaintenanceBoot() };
        crate::result::check(res)
    }
}

impl Drop for PmBm {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `pm:bm` session.
        unsafe {
            sys::pmbmExit();
        }
        PMBM_OPEN.release();
    }
}

impl PmDmnt {
    /// Returns the raw `pm:dmnt` service session.
    pub fn service_session() -> *mut sys::Service {
        unsafe { sys::pmdmntGetServiceSession() }
    }
}

impl PmInfo {
    /// Returns the raw `pm:info` service session.
    pub fn service_session() -> *mut sys::Service {
        unsafe { sys::pminfoGetServiceSession() }
    }
}

impl PmShell {
    /// Returns the raw `pm:shell` service session.
    pub fn service_session() -> *mut sys::Service {
        unsafe { sys::pmshellGetServiceSession() }
    }

    /// Launches a program at `location`.
    pub fn launch_program(
        &self,
        launch_flags: u32,
        location: &sys::NcmProgramLocation,
    ) -> crate::Result<u64> {
        let mut pid: u64 = 0;
        let res = unsafe { sys::pmshellLaunchProgram(launch_flags, location, &mut pid) };
        crate::result::check(res)?;
        Ok(pid)
    }
}

impl PmBm {
    /// Returns the raw `pm:bm` service session.
    pub fn service_session(&self) -> *mut sys::Service {
        unsafe { sys::pmbmGetServiceSession() }
    }
}

impl PmDmnt {
    /// Returns an event that is signaled when the next application process is created.
    ///
    /// Calls `pmdmntHookToCreateApplicationProcess`.
    pub fn hook_to_create_application_process(&self) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::pmdmntHookToCreateApplicationProcess(&mut out) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out) })
    }

    /// Returns an event that is signaled when the process with this program ID is created.
    ///
    /// Calls `pmdmntHookToCreateProcess`.
    pub fn hook_to_create_process(
        &self,
        program_id: sys::u64_,
    ) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::pmdmntHookToCreateProcess(&mut out, program_id) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out) })
    }
}

impl PmShell {
    /// Gets the process event handle.
    ///
    /// Calls `pmshellGetProcessEventHandle`.
    pub fn process_event_handle(&self) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::pmshellGetProcessEventHandle(&mut out) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out) })
    }
}
