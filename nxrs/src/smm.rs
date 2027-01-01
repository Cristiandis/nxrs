//! Service manager manager wrappers from `switch/services/smm.h`.
//!
//! [`SmManager`], [`SmManagerCmif`], and [`SmManagerTipc`] are exclusive
//! guards for the manager services.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::smm::SmManager;
//!
//! let smm = SmManager::open()?.expect("sm manager already open");
//! # let _ = smm;
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();
static CMIF_OPEN: Guard = Guard::new();
static TIPC_OPEN: Guard = Guard::new();

/// An exclusive guard for the default service manager manager service.
pub struct SmManager {
    _private: (),
}

impl SmManager {
    /// Initializes the service manager manager service.
    ///
    /// Returns `None` when another [`SmManager`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only default manager guard.
        let res = unsafe { sys::smManagerInitialize() };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Registers a process with its SAC data.
    pub fn register_process(
        &self,
        pid: u64,
        acid_sac: &[u8],
        aci0_sac: &[u8],
    ) -> crate::Result<()> {
        // SAFETY: both slices are readable for their lengths and the guard
        // is open.
        let res = unsafe {
            sys::smManagerRegisterProcess(
                pid,
                acid_sac.as_ptr().cast(),
                acid_sac.len(),
                aci0_sac.as_ptr().cast(),
                aci0_sac.len(),
            )
        };
        crate::result::check(res)
    }

    /// Unregisters a process.
    pub fn unregister_process(&self, pid: u64) -> crate::Result<()> {
        let res = unsafe { sys::smManagerUnregisterProcess(pid) };
        crate::result::check(res)
    }
}

impl Drop for SmManager {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open manager service.
        unsafe {
            sys::smManagerExit();
        }
        OPEN.release();
    }
}

/// An exclusive guard for the CMIF service manager manager service.
pub struct SmManagerCmif {
    _private: (),
}

impl SmManagerCmif {
    /// Initializes the CMIF service manager manager service.
    ///
    /// Returns `None` when another [`SmManagerCmif`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !CMIF_OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only CMIF manager guard.
        let res = unsafe { sys::smManagerCmifInitialize() };
        if let Err(err) = crate::result::check(res) {
            CMIF_OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Registers a process with its SAC data.
    pub fn register_process(
        &self,
        pid: u64,
        acid_sac: &[u8],
        aci0_sac: &[u8],
    ) -> crate::Result<()> {
        // SAFETY: both slices are readable for their lengths and the guard
        // is open.
        let res = unsafe {
            sys::smManagerCmifRegisterProcess(
                pid,
                acid_sac.as_ptr().cast(),
                acid_sac.len(),
                aci0_sac.as_ptr().cast(),
                aci0_sac.len(),
            )
        };
        crate::result::check(res)
    }

    /// Unregisters a process.
    pub fn unregister_process(&self, pid: u64) -> crate::Result<()> {
        let res = unsafe { sys::smManagerCmifUnregisterProcess(pid) };
        crate::result::check(res)
    }
}

impl Drop for SmManagerCmif {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open CMIF manager service.
        unsafe {
            sys::smManagerCmifExit();
        }
        CMIF_OPEN.release();
    }
}

/// An exclusive guard for the TIPC service manager manager service.
pub struct SmManagerTipc {
    _private: (),
}

impl SmManagerTipc {
    /// Initializes the TIPC service manager manager service.
    ///
    /// Returns `None` when another [`SmManagerTipc`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !TIPC_OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only TIPC manager guard.
        let res = unsafe { sys::smManagerTipcInitialize() };
        if let Err(err) = crate::result::check(res) {
            TIPC_OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Registers a process with its SAC data.
    pub fn register_process(
        &self,
        pid: u64,
        acid_sac: &[u8],
        aci0_sac: &[u8],
    ) -> crate::Result<()> {
        // SAFETY: both slices are readable for their lengths and the guard
        // is open.
        let res = unsafe {
            sys::smManagerTipcRegisterProcess(
                pid,
                acid_sac.as_ptr().cast(),
                acid_sac.len(),
                aci0_sac.as_ptr().cast(),
                aci0_sac.len(),
            )
        };
        crate::result::check(res)
    }

    /// Unregisters a process.
    pub fn unregister_process(&self, pid: u64) -> crate::Result<()> {
        let res = unsafe { sys::smManagerTipcUnregisterProcess(pid) };
        crate::result::check(res)
    }
}

impl Drop for SmManagerTipc {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open TIPC manager service.
        unsafe {
            sys::smManagerTipcExit();
        }
        TIPC_OPEN.release();
    }
}

/// Gets the Service object for the actual sm:m service session (requires \<12.0.0 and
/// non-Atmosphere).
///
/// Calls `smManagerCmifGetServiceSession`.
pub fn sm_manager_cmif_get_service_session() -> *mut sys::Service {
    unsafe { sys::smManagerCmifGetServiceSession() }
}

/// Gets the TipcService object for the actual sm:m service session (requires 12.0.0+ or
/// Atmosphere).
///
/// Calls `smManagerTipcGetServiceSession`.
pub fn sm_manager_tipc_get_service_session() -> *mut sys::TipcService {
    unsafe { sys::smManagerTipcGetServiceSession() }
}
