//! AVM service wrappers from `switch/services/avm.h`.
//!
//! [`Avm`] is an exclusive guard for the global `avm` service.
//! [`VersionListImporter`] wraps an importer session and closes it in `Drop`.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::avm::Avm;
//!
//! let avm = Avm::open()?.expect("avm already open");
//! let version = avm.get_launch_required_version(0x0100000000000000)?;
//! # let _ = version;
//! # Ok::<(), nxrs::Error>(())
//! ```

use core::marker::PhantomData;
use core::mem;
use crate::guard::Guard;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

/// An exclusive guard for the global `avm` service.
pub struct Avm {
    _private: (),
}

impl Avm {
    /// Initializes the `avm` service.
    ///
    /// Returns `None` when another [`Avm`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !OPEN.acquire()
        {
            return Ok(None);
        }
        // SAFETY: this process holds the only `avm` guard.
        let res = unsafe { sys::avmInitialize() };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Gets the highest available version for `id_1` and `id_2`.
    pub fn get_highest_available_version(&self, id_1: u64, id_2: u64) -> crate::Result<u32> {
        let mut version: u32 = 0;
        let res = unsafe {
            sys::avmGetHighestAvailableVersion(id_1, id_2, &mut version)
        };
        crate::result::check(res)?;
        Ok(version)
    }

    /// Gets the highest required version for `id_1` and `id_2`.
    pub fn get_highest_required_version(&self, id_1: u64, id_2: u64) -> crate::Result<u32> {
        let mut version: u32 = 0;
        let res = unsafe {
            sys::avmGetHighestRequiredVersion(id_1, id_2, &mut version)
        };
        crate::result::check(res)?;
        Ok(version)
    }

    /// Gets the version list entry for `application_id`.
    pub fn get_version_list_entry(
        &self,
        application_id: u64,
    ) -> crate::Result<sys::AvmVersionListEntry> {
        let mut entry: sys::AvmVersionListEntry = unsafe { mem::zeroed() };
        let res = unsafe { sys::avmGetVersionListEntry(application_id, &mut entry) };
        crate::result::check(res)?;
        Ok(entry)
    }

    /// Opens a version list importer session.
    pub fn get_version_list_importer(&self) -> crate::Result<VersionListImporter<'_>> {
        let mut raw: sys::AvmVersionListImporter = unsafe { mem::zeroed() };
        let res = unsafe { sys::avmGetVersionListImporter(&mut raw) };
        crate::result::check(res)?;
        Ok(VersionListImporter {
            raw,
            _guard: PhantomData,
        })
    }

    /// Gets the launch required version for `application_id`.
    pub fn get_launch_required_version(&self, application_id: u64) -> crate::Result<u32> {
        let mut version: u32 = 0;
        let res = unsafe {
            sys::avmGetLaunchRequiredVersion(application_id, &mut version)
        };
        crate::result::check(res)?;
        Ok(version)
    }

    /// Upgrades the launch required version for `application_id`.
    pub fn upgrade_launch_required_version(
        &self,
        application_id: u64,
        version: u32,
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::avmUpgradeLaunchRequiredVersion(application_id, version)
        };
        crate::result::check(res)
    }

    /// Pushes the launch version for `application_id`.
    pub fn push_launch_version(&self, application_id: u64, version: u32) -> crate::Result<()> {
        let res = unsafe { sys::avmPushLaunchVersion(application_id, version) };
        crate::result::check(res)
    }

    /// Lists version entries into `buffer`.
    ///
    /// Returns the output count.
    pub fn list_version_list(
        &self,
        buffer: &mut [sys::AvmVersionListEntry],
    ) -> crate::Result<u32> {
        let mut out: u32 = 0;
        // and the `avm` guard is open.
        let res = unsafe {
            sys::avmListVersionList(buffer.as_mut_ptr(), buffer.len(), &mut out)
        };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Lists required version entries into `buffer`.
    ///
    /// Returns the output count.
    pub fn list_required_version(
        &self,
        buffer: &mut [sys::AvmRequiredVersionEntry],
    ) -> crate::Result<u32> {
        let mut out: u32 = 0;
        // and the `avm` guard is open.
        let res = unsafe {
            sys::avmListRequiredVersion(buffer.as_mut_ptr(), buffer.len(), &mut out)
        };
        crate::result::check(res)?;
        Ok(out)
    }
}

impl Drop for Avm {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `avm` service.
        unsafe {
            sys::avmExit();
        }
        OPEN.release();
    }
}

/// A version list importer child session.
pub struct VersionListImporter<'a> {
    raw: sys::AvmVersionListImporter,
    _guard: PhantomData<&'a Avm>,
}

impl VersionListImporter<'_> {
    /// Sets the importer timestamp.
    pub fn set_timestamp(&mut self, timestamp: u64) -> crate::Result<()> {
        // SAFETY: the importer session is open and the argument is plain
        // data.
        let res = unsafe { sys::avmVersionListImporterSetTimestamp(&mut self.raw, timestamp) };
        crate::result::check(res)
    }

    /// Sets the importer version list entries.
    pub fn set_data(&mut self, entries: &[sys::AvmVersionListEntry]) -> crate::Result<()> {
        let count = entries.len().min(u32::MAX as usize) as u32;
        // session is open.
        let res = unsafe {
            sys::avmVersionListImporterSetData(&mut self.raw, entries.as_ptr(), count)
        };
        crate::result::check(res)
    }

    /// Flushes the importer.
    pub fn flush(&mut self) -> crate::Result<()> {
        // SAFETY: the importer session is open.
        let res = unsafe { sys::avmVersionListImporterFlush(&mut self.raw) };
        crate::result::check(res)
    }
}

impl Drop for VersionListImporter<'_> {
    fn drop(&mut self) {
        // SAFETY: this importer session was opened by `avm` and is owned
        // here.
        unsafe {
            sys::avmVersionListImporterClose(&mut self.raw);
        }
    }
}
pub fn avm_get_service_session() -> *mut sys::Service {
    unsafe { sys::avmGetServiceSession() }
}
