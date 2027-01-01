//! Loader read only service wrappers from `switch/services/ro.h`.
//!
//! [`LdrRo`], [`Ro1`], and [`RoDmnt`] are exclusive guards for the
//! `ldr:ro`, `ro:1`, and `ro:dmnt` services.
//!
//! The load methods take raw addresses and sizes from the caller. They do
//! not check that an address is mapped.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::ro::Ro1;
//!
//! let ro = Ro1::open()?.expect("ro:1 already open");
//! # let _ = ro;
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use nxrs_sys as sys;

static LDR_RO_OPEN: Guard = Guard::new();
static RO1_OPEN: Guard = Guard::new();
static RO_DMNT_OPEN: Guard = Guard::new();

/// An exclusive guard for the global `ldr:ro` service.
pub struct LdrRo {
    _private: (),
}

impl LdrRo {
    /// Initializes the `ldr:ro` service.
    ///
    /// Returns `None` when another [`LdrRo`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !LDR_RO_OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only `ldr:ro` guard.
        let res = unsafe { sys::ldrRoInitialize() };
        if let Err(err) = crate::result::check(res) {
            LDR_RO_OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Loads an NRO at the given raw addresses.
    ///
    /// Returns the output address.
    pub fn load_nro(
        &self,
        nro_address: u64,
        nro_size: u64,
        bss_address: u64,
        bss_size: u64,
    ) -> crate::Result<u64> {
        let mut out: u64 = 0;
        let res =
            unsafe { sys::ldrRoLoadNro(&mut out, nro_address, nro_size, bss_address, bss_size) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Unloads an NRO at the given raw address.
    pub fn unload_nro(&self, nro_address: u64) -> crate::Result<()> {
        let res = unsafe { sys::ldrRoUnloadNro(nro_address) };
        crate::result::check(res)
    }

    /// Loads an NRR at the given raw address.
    pub fn load_nrr(&self, nrr_address: u64, nrr_size: u64) -> crate::Result<()> {
        let res = unsafe { sys::ldrRoLoadNrr(nrr_address, nrr_size) };
        crate::result::check(res)
    }

    /// Unloads an NRR at the given raw address.
    pub fn unload_nrr(&self, nrr_address: u64) -> crate::Result<()> {
        let res = unsafe { sys::ldrRoUnloadNrr(nrr_address) };
        crate::result::check(res)
    }

    /// Loads an NRR with the extended command.
    pub fn load_nrr_ex(&self, nrr_address: u64, nrr_size: u64) -> crate::Result<()> {
        let res = unsafe { sys::ldrRoLoadNrrEx(nrr_address, nrr_size) };
        crate::result::check(res)
    }
}

impl Drop for LdrRo {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `ldr:ro` service.
        unsafe {
            sys::ldrRoExit();
        }
        LDR_RO_OPEN.release();
    }
}

/// An exclusive guard for the global `ro:1` service.
pub struct Ro1 {
    _private: (),
}

impl Ro1 {
    /// Initializes the `ro:1` service.
    ///
    /// Returns `None` when another [`Ro1`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !RO1_OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only `ro:1` guard.
        let res = unsafe { sys::ro1Initialize() };
        if let Err(err) = crate::result::check(res) {
            RO1_OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Loads an NRO at the given raw addresses.
    ///
    /// Returns the output address.
    pub fn load_nro(
        &self,
        nro_address: u64,
        nro_size: u64,
        bss_address: u64,
        bss_size: u64,
    ) -> crate::Result<u64> {
        let mut out: u64 = 0;
        let res =
            unsafe { sys::ro1LoadNro(&mut out, nro_address, nro_size, bss_address, bss_size) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Unloads an NRO at the given raw address.
    pub fn unload_nro(&self, nro_address: u64) -> crate::Result<()> {
        let res = unsafe { sys::ro1UnloadNro(nro_address) };
        crate::result::check(res)
    }

    /// Loads an NRR at the given raw address.
    pub fn load_nrr(&self, nrr_address: u64, nrr_size: u64) -> crate::Result<()> {
        let res = unsafe { sys::ro1LoadNrr(nrr_address, nrr_size) };
        crate::result::check(res)
    }

    /// Unloads an NRR at the given raw address.
    pub fn unload_nrr(&self, nrr_address: u64) -> crate::Result<()> {
        let res = unsafe { sys::ro1UnloadNrr(nrr_address) };
        crate::result::check(res)
    }

    /// Loads an NRR with the extended command.
    pub fn load_nrr_ex(&self, nrr_address: u64, nrr_size: u64) -> crate::Result<()> {
        let res = unsafe { sys::ro1LoadNrrEx(nrr_address, nrr_size) };
        crate::result::check(res)
    }
}

impl Drop for Ro1 {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `ro:1` service.
        unsafe {
            sys::ro1Exit();
        }
        RO1_OPEN.release();
    }
}

/// An exclusive guard for the global `ro:dmnt` service.
pub struct RoDmnt {
    _private: (),
}

impl RoDmnt {
    /// Initializes the `ro:dmnt` service.
    ///
    /// Returns `None` when another [`RoDmnt`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !RO_DMNT_OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only `ro:dmnt` guard.
        let res = unsafe { sys::roDmntInitialize() };
        if let Err(err) = crate::result::check(res) {
            RO_DMNT_OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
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
            sys::roDmntGetProcessModuleInfo(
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

impl Drop for RoDmnt {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `ro:dmnt` service.
        unsafe {
            sys::roDmntExit();
        }
        RO_DMNT_OPEN.release();
    }
}

/// Gets the Service object for the actual ldr:ro service session.
///
/// Calls `ldrRoGetServiceSession`.
pub fn ldr_ro_get_service_session() -> *mut sys::Service {
    unsafe { sys::ldrRoGetServiceSession() }
}

/// Gets the Service object for the actual ro:dmnt service session.
///
/// Calls `roDmntGetServiceSession`.
pub fn ro_dmnt_get_service_session() -> *mut sys::Service {
    unsafe { sys::roDmntGetServiceSession() }
}

impl Ro1 {
    /// Gets the Service object for the actual ro:1 service session.
    ///
    /// Calls `ro1GetServiceSession`.
    pub fn service_session(&self) -> *mut sys::Service {
        unsafe { sys::ro1GetServiceSession() }
    }
}
