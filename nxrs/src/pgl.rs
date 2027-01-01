//! Program launcher service wrappers from `switch/services/pgl.h`.
//!
//! [`Pgl`] is an exclusive guard for the global `pgl` service. The event
//! observer session closes in `Drop`.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::pgl::Pgl;
//!
//! let pgl = Pgl::open()?.expect("pgl already open");
//! let pid = pgl.application_process_id()?;
//! # let _ = pid;
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use core::ffi::CStr;
use core::marker::PhantomData;
use core::mem;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

/// An exclusive guard for the global `pgl` service.
pub struct Pgl {
    _private: (),
}

impl Pgl {
    /// Initializes the `pgl` service.
    ///
    /// Returns `None` when another [`Pgl`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only `pgl` guard.
        let res = unsafe { sys::pglInitialize() };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Launches a program from a program location.
    ///
    /// Returns the output process id.
    pub fn launch_program(
        &self,
        loc: &sys::NcmProgramLocation,
        pm_launch_flags: u32,
        pgl_launch_flags: u8,
    ) -> crate::Result<u64> {
        let mut out: u64 = 0;
        let res =
            unsafe { sys::pglLaunchProgram(&mut out, loc, pm_launch_flags, pgl_launch_flags) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Terminates a process.
    pub fn terminate_process(&self, pid: u64) -> crate::Result<()> {
        let res = unsafe { sys::pglTerminateProcess(pid) };
        crate::result::check(res)
    }

    /// Launches a program from a host content path.
    ///
    /// Returns the output process id.
    pub fn launch_program_from_host(
        &self,
        content_path: &CStr,
        pm_launch_flags: u32,
    ) -> crate::Result<u64> {
        let mut out: u64 = 0;
        let res = unsafe {
            sys::pglLaunchProgramFromHost(&mut out, content_path.as_ptr(), pm_launch_flags)
        };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets host content meta info.
    pub fn host_content_meta_info(
        &self,
        content_path: &CStr,
    ) -> crate::Result<sys::PglContentMetaInfo> {
        let mut out: sys::PglContentMetaInfo = unsafe { mem::zeroed() };
        let res = unsafe { sys::pglGetHostContentMetaInfo(&mut out, content_path.as_ptr()) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the application process id.
    pub fn application_process_id(&self) -> crate::Result<u64> {
        let mut out: u64 = 0;
        let res = unsafe { sys::pglGetApplicationProcessId(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Boosts the system memory resource limit.
    pub fn boost_system_memory_resource_limit(&self, size: u64) -> crate::Result<()> {
        let res = unsafe { sys::pglBoostSystemMemoryResourceLimit(size) };
        crate::result::check(res)
    }

    /// Returns whether a process is tracked.
    pub fn is_process_tracked(&self, pid: u64) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::pglIsProcessTracked(&mut out, pid) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Enables or disables the application crash report.
    pub fn enable_application_crash_report(&self, en: bool) -> crate::Result<()> {
        let res = unsafe { sys::pglEnableApplicationCrashReport(en) };
        crate::result::check(res)
    }

    /// Returns whether the application crash report is enabled.
    pub fn is_application_crash_report_enabled(&self) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::pglIsApplicationCrashReportEnabled(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Enables or disables the application all thread dump on crash.
    pub fn enable_application_all_thread_dump_on_crash(&self, en: bool) -> crate::Result<()> {
        let res = unsafe { sys::pglEnableApplicationAllThreadDumpOnCrash(en) };
        crate::result::check(res)
    }

    /// Triggers the application snapshot dumper.
    pub fn trigger_application_snapshot_dumper(
        &self,
        dump_type: sys::PglSnapShotDumpType,
        arg: &CStr,
    ) -> crate::Result<()> {
        let res = unsafe { sys::pglTriggerApplicationSnapShotDumper(dump_type, arg.as_ptr()) };
        crate::result::check(res)
    }

    /// Gets an event observer session.
    pub fn event_observer(&self) -> crate::Result<EventObserver<'_>> {
        let mut raw: sys::PglEventObserver = unsafe { mem::zeroed() };
        let res = unsafe { sys::pglGetEventObserver(&mut raw) };
        crate::result::check(res)?;
        Ok(EventObserver {
            raw,
            _guard: PhantomData,
        })
    }
}

impl Drop for Pgl {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `pgl` service.
        unsafe {
            sys::pglExit();
        }
        OPEN.release();
    }
}

/// An event observer session.
pub struct EventObserver<'a> {
    raw: sys::PglEventObserver,
    _guard: PhantomData<&'a Pgl>,
}

impl EventObserver<'_> {
    /// Gets the process event info.
    pub fn process_event_info(&mut self) -> crate::Result<sys::PmProcessEventInfo> {
        let mut out: sys::PmProcessEventInfo = unsafe { mem::zeroed() };
        let res = unsafe { sys::pglEventObserverGetProcessEventInfo(&mut self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }
}

impl Drop for EventObserver<'_> {
    fn drop(&mut self) {
        // SAFETY: this value owns the observer session.
        unsafe {
            sys::pglEventObserverClose(&mut self.raw);
        }
    }
}

impl Pgl {
    /// Gets the Service object for the actual pgl service session. Requires \< 12.0.0.
    ///
    /// Calls `pglGetServiceSessionCmif`.
    pub fn service_session_cmif(&self) -> *mut sys::Service {
        unsafe { sys::pglGetServiceSessionCmif() }
    }

    /// Gets the TipcService object for the actual pgl service session. Requires 12.0.0+.
    ///
    /// Calls `pglGetServiceSessionTipc`.
    pub fn service_session_tipc(&self) -> *mut sys::TipcService {
        unsafe { sys::pglGetServiceSessionTipc() }
    }
}

impl EventObserver<'_> {
    /// Returns an event that is signaled when a process event is available.
    ///
    /// Calls `pglEventObserverGetProcessEvent`.
    pub fn process_event(&mut self) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::pglEventObserverGetProcessEvent(&mut self.raw, &mut out) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out) })
    }
}
