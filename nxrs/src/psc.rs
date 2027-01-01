//! PSC service wrappers from `switch/services/psc.h`.
//!
//! [`Pscm`] is an exclusive guard for the global `psc:m` service.
//! [`PmModule`] wraps a power management module session and closes it in
//! `Drop`.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::psc::Pscm;
//!
//! let psc = Pscm::open()?.expect("psc already open");
//! let mut module = psc.get_pm_module(nxrs_sys::PscPmModuleId_PscPmModuleId_Audio, &[], true)?;
//! let _ = module;
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use core::marker::PhantomData;
use core::mem;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

/// An exclusive guard for the global `psc:m` service.
pub struct Pscm {
    _private: (),
}

impl Pscm {
    /// Initializes the `psc:m` service.
    ///
    /// Returns `None` when another [`Pscm`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only `psc:m` guard.
        let res = unsafe { sys::pscmInitialize() };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Opens a power management module session.
    pub fn get_pm_module(
        &self,
        module_id: sys::PscPmModuleId,
        dependencies: &[u32],
        autoclear: bool,
    ) -> crate::Result<PmModule<'_>> {
        let mut raw: sys::PscPmModule = unsafe { mem::zeroed() };
        let res = unsafe {
            sys::pscmGetPmModule(
                &mut raw,
                module_id,
                dependencies.as_ptr(),
                dependencies.len(),
                autoclear,
            )
        };
        crate::result::check(res)?;
        Ok(PmModule {
            raw,
            _guard: PhantomData,
        })
    }
}

impl Drop for Pscm {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `psc:m` service.
        unsafe {
            sys::pscmExit();
        }
        OPEN.release();
    }
}

/// A power management module session.
pub struct PmModule<'a> {
    raw: sys::PscPmModule,
    _guard: PhantomData<&'a Pscm>,
}

impl PmModule<'_> {
    /// Gets the pending request state and flags.
    pub fn get_request(&mut self) -> crate::Result<(sys::PscPmState, u32)> {
        let mut state: sys::PscPmState = unsafe { mem::zeroed() };
        let mut flags: u32 = 0;
        let res = unsafe { sys::pscPmModuleGetRequest(&mut self.raw, &mut state, &mut flags) };
        crate::result::check(res)?;
        Ok((state, flags))
    }

    /// Acknowledges `state`.
    pub fn acknowledge(&mut self, state: sys::PscPmState) -> crate::Result<()> {
        let res = unsafe { sys::pscPmModuleAcknowledge(&mut self.raw, state) };
        crate::result::check(res)
    }

    /// Finalizes the module.
    pub fn finalize(&mut self) -> crate::Result<()> {
        // SAFETY: the module session is open.
        let res = unsafe { sys::pscPmModuleFinalize(&mut self.raw) };
        crate::result::check(res)
    }
}

impl Drop for PmModule<'_> {
    fn drop(&mut self) {
        // SAFETY: this module session was opened by `psc:m` and is owned
        // here.
        unsafe {
            sys::pscPmModuleClose(&mut self.raw);
        }
    }
}

impl Pscm {
    /// Gets the Service object for the actual psc:m service session.
    ///
    /// Calls `pscmGetServiceSession`.
    pub fn service_session(&self) -> *mut sys::Service {
        unsafe { sys::pscmGetServiceSession() }
    }
}
