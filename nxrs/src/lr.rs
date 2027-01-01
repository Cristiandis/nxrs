//! Location resolver wrappers from `switch/services/lr.h`.
//!
//! [`Lr`] is an exclusive guard for the `lr` service. Location resolvers open
//! child sessions and close them in `Drop`.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::lr::Lr;
//!
//! if let Some(lr) = Lr::open()? {
//!     let resolver = lr.open_location_resolver(0)?;
//!     let mut path = [0u8; 0x100];
//!     resolver.resolve_program_path(0x0100000000000000, &mut path)?;
//! }
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use core::ffi::CStr;
use core::marker::PhantomData;
use core::mem;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

/// An exclusive guard for the global `lr` service.
pub struct Lr {
    _private: (),
}

impl Lr {
    /// Initializes the `lr` service.
    ///
    /// Returns `None` when another [`Lr`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only `lr` guard.
        let res = unsafe { sys::lrInitialize() };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Opens a location resolver for `storage`.
    pub fn open_location_resolver(
        &self,
        storage: sys::NcmStorageId,
    ) -> crate::Result<LocationResolver<'_>> {
        let mut raw: sys::LrLocationResolver = unsafe { mem::zeroed() };
        let res = unsafe { sys::lrOpenLocationResolver(storage, &mut raw) };
        crate::result::check(res)?;
        Ok(LocationResolver {
            raw,
            _guard: PhantomData,
        })
    }

    /// Opens the registered location resolver.
    pub fn open_registered_location_resolver(
        &mut self,
    ) -> crate::Result<RegisteredLocationResolver<'_>> {
        let mut raw: sys::LrRegisteredLocationResolver = unsafe { mem::zeroed() };
        let res = unsafe { sys::lrOpenRegisteredLocationResolver(&mut raw) };
        crate::result::check(res)?;
        Ok(RegisteredLocationResolver {
            raw,
            _guard: PhantomData,
        })
    }
}

impl Drop for Lr {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `lr` service.
        unsafe {
            sys::lrExit();
        }
        OPEN.release();
    }
}

/// A location resolver child session.
pub struct LocationResolver<'a> {
    raw: sys::LrLocationResolver,
    _guard: PhantomData<&'a Lr>,
}

impl LocationResolver<'_> {
    /// Resolves the program path for `tid` into `out`.
    pub fn resolve_program_path(&mut self, tid: u64, out: &mut [u8; 0x301]) -> crate::Result<()> {
        let res =
            unsafe { sys::lrLrResolveProgramPath(&mut self.raw, tid, out.as_mut_ptr().cast()) };
        crate::result::check(res)
    }

    /// Redirects the program path for `tid`.
    pub fn redirect_program_path(&mut self, tid: u64, path: &CStr) -> crate::Result<()> {
        let res = unsafe { sys::lrLrRedirectProgramPath(&mut self.raw, tid, path.as_ptr()) };
        crate::result::check(res)
    }

    /// Resolves the application control path for `tid` into `out`.
    pub fn resolve_application_control_path(
        &mut self,
        tid: u64,
        out: &mut [u8; 0x301],
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::lrLrResolveApplicationControlPath(&mut self.raw, tid, out.as_mut_ptr().cast())
        };
        crate::result::check(res)
    }

    /// Resolves the application HTML document path for `tid` into `out`.
    pub fn resolve_application_html_document_path(
        &mut self,
        tid: u64,
        out: &mut [u8; 0x301],
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::lrLrResolveApplicationHtmlDocumentPath(&mut self.raw, tid, out.as_mut_ptr().cast())
        };
        crate::result::check(res)
    }

    /// Resolves the data path for `tid` into `out`.
    pub fn resolve_data_path(&mut self, tid: u64, out: &mut [u8; 0x301]) -> crate::Result<()> {
        let res = unsafe { sys::lrLrResolveDataPath(&mut self.raw, tid, out.as_mut_ptr().cast()) };
        crate::result::check(res)
    }

    /// Redirects the application control path for `tid` and `tid2`.
    pub fn redirect_application_control_path(
        &mut self,
        tid: u64,
        tid2: u64,
        path: &CStr,
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::lrLrRedirectApplicationControlPath(&mut self.raw, tid, tid2, path.as_ptr())
        };
        crate::result::check(res)
    }

    /// Redirects the application HTML document path for `tid` and `tid2`.
    pub fn redirect_application_html_document_path(
        &mut self,
        tid: u64,
        tid2: u64,
        path: &CStr,
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::lrLrRedirectApplicationHtmlDocumentPath(&mut self.raw, tid, tid2, path.as_ptr())
        };
        crate::result::check(res)
    }

    /// Resolves the application legal information path for `tid` into `out`.
    pub fn resolve_application_legal_information_path(
        &mut self,
        tid: u64,
        out: &mut [u8; 0x301],
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::lrLrResolveApplicationLegalInformationPath(
                &mut self.raw,
                tid,
                out.as_mut_ptr().cast(),
            )
        };
        crate::result::check(res)
    }

    /// Redirects the application legal information path for `tid` and `tid2`.
    pub fn redirect_application_legal_information_path(
        &mut self,
        tid: u64,
        tid2: u64,
        path: &CStr,
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::lrLrRedirectApplicationLegalInformationPath(
                &mut self.raw,
                tid,
                tid2,
                path.as_ptr(),
            )
        };
        crate::result::check(res)
    }

    /// Refreshes the resolver.
    pub fn refresh(&mut self) -> crate::Result<()> {
        // SAFETY: the resolver session is open.
        let res = unsafe { sys::lrLrRefresh(&mut self.raw) };
        crate::result::check(res)
    }

    /// Erases the program redirection for `tid`.
    pub fn erase_program_redirection(&mut self, tid: u64) -> crate::Result<()> {
        // SAFETY: the resolver session is open.
        let res = unsafe { sys::lrLrEraseProgramRedirection(&mut self.raw, tid) };
        crate::result::check(res)
    }
}

impl Drop for LocationResolver<'_> {
    fn drop(&mut self) {
        // SAFETY: libnx opens this child session and has no close function.
        unsafe {
            sys::nxrs_inline_serviceClose(&mut self.raw.s);
        }
    }
}

/// A registered location resolver child session.
pub struct RegisteredLocationResolver<'a> {
    raw: sys::LrRegisteredLocationResolver,
    _guard: PhantomData<&'a Lr>,
}

impl RegisteredLocationResolver<'_> {
    /// Resolves the program path for `tid` into `out`.
    pub fn resolve_program_path(&mut self, tid: u64, out: &mut [u8; 0x301]) -> crate::Result<()> {
        let res =
            unsafe { sys::lrRegLrResolveProgramPath(&mut self.raw, tid, out.as_mut_ptr().cast()) };
        crate::result::check(res)
    }
}

impl Drop for RegisteredLocationResolver<'_> {
    fn drop(&mut self) {
        // SAFETY: libnx opens this child session and has no close function.
        unsafe {
            sys::nxrs_inline_serviceClose(&mut self.raw.s);
        }
    }
}

impl Lr {
    /// Gets the Service object for the actual lr service session.
    ///
    /// Calls `lrGetServiceSession`.
    pub fn service_session(&self) -> *mut sys::Service {
        unsafe { sys::lrGetServiceSession() }
    }
}
