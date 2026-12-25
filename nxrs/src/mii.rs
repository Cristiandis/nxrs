//! Mii service wrappers from `switch/services/mii.h` and `miiimg.h`.
//!
//! [`Mii`] is an exclusive guard for the selected `mii` service, and
//! [`Miiimg`] is an exclusive guard for the `miiimg` service.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::mii::{Mii, ServiceType};
//!
//! let mii = Mii::open(ServiceType::SYSTEM)?.expect("mii already open");
//! let db = mii.open_database(nxrs_sys::MiiSpecialKeyCode_MiiSpecialKeyCode_Normal)?;
//! let count = db.count(nxrs_sys::MiiSourceFlag_MiiSourceFlag_All)?;
//! # let _ = count;
//! # Ok::<(), nxrs::Error>(())
//! ```

use core::marker::PhantomData;
use core::mem;
use crate::guard::Guard;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();
static IMG_OPEN: Guard = Guard::new();

/// The Mii service type passed to [`Mii::open`].
pub struct ServiceType;

impl ServiceType {
    /// The system service (`mii:e`).
    pub const SYSTEM: sys::MiiServiceType = sys::MiiServiceType_MiiServiceType_System;
    /// The user service (`mii:u`).
    pub const USER: sys::MiiServiceType = sys::MiiServiceType_MiiServiceType_User;
}

/// An exclusive guard for the selected `mii` service.
pub struct Mii {
    _private: (),
}

impl Mii {
    /// Initializes the Mii service of type `service_type`.
    ///
    /// Returns `None` when another [`Mii`] guard is already alive.
    pub fn open(service_type: sys::MiiServiceType) -> crate::Result<Option<Self>> {
        if !OPEN.acquire()
        {
            return Ok(None);
        }
        // SAFETY: this process holds the only `mii` guard.
        let res = unsafe { sys::miiInitialize(service_type) };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Opens a Mii database.
    pub fn open_database(
        &self,
        key_code: sys::MiiSpecialKeyCode,
    ) -> crate::Result<Database<'_>> {
        let mut raw: sys::MiiDatabase = unsafe { mem::zeroed() };
        let res = unsafe { sys::miiOpenDatabase(&mut raw, key_code) };
        crate::result::check(res)?;
        Ok(Database {
            raw,
            _guard: PhantomData,
        })
    }
}

impl Drop for Mii {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `mii` service.
        unsafe {
            sys::miiExit();
        }
        OPEN.release();
    }
}

/// A Mii database child session.
pub struct Database<'a> {
    raw: sys::MiiDatabase,
    _guard: PhantomData<&'a Mii>,
}

impl Database<'_> {
    /// Returns whether the database is updated for `flag`.
    pub fn is_updated(&mut self, flag: sys::MiiSourceFlag) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::miiDatabaseIsUpdated(&mut self.raw, &mut out, flag) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns whether the database is full.
    pub fn is_full(&mut self) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::miiDatabaseIsFull(&mut self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the Mii count for `flag`.
    pub fn count(&mut self, flag: sys::MiiSourceFlag) -> crate::Result<i32> {
        let mut count: sys::s32 = 0;
        let res = unsafe { sys::miiDatabaseGetCount(&mut self.raw, &mut count, flag) };
        crate::result::check(res)?;
        Ok(count)
    }

    /// Gets Mii character info entries for `flag` into `infos`.
    ///
    /// Returns the total number of output entries.
    pub fn get(
        &mut self,
        flag: sys::MiiSourceFlag,
        infos: &mut [sys::MiiCharInfo],
    ) -> crate::Result<usize> {
        let count = infos.len().min(i32::MAX as usize) as sys::s32;
        let mut total: sys::s32 = 0;
        // writable, and the database is open.
        let res = unsafe {
            sys::miiDatabaseGet1(
                &mut self.raw,
                flag,
                infos.as_mut_ptr(),
                count,
                &mut total,
            )
        };
        crate::result::check(res)?;
        Ok(total.max(0) as usize)
    }

    /// Builds a random Mii character info.
    pub fn build_random(
        &mut self,
        age: sys::MiiAge,
        gender: sys::MiiGender,
        face_color: sys::MiiFaceColor,
    ) -> crate::Result<sys::MiiCharInfo> {
        let mut info: sys::MiiCharInfo = unsafe { mem::zeroed() };
        let res = unsafe {
            sys::miiDatabaseBuildRandom(
                &mut self.raw,
                age,
                gender,
                face_color,
                &mut info,
            )
        };
        crate::result::check(res)?;
        Ok(info)
    }
}

impl Drop for Database<'_> {
    fn drop(&mut self) {
        // SAFETY: this database session was opened by `mii` and is owned
        // here.
        unsafe {
            sys::miiDatabaseClose(&mut self.raw);
        }
    }
}

/// An exclusive guard for the global `miiimg` service.
pub struct Miiimg {
    _private: (),
}

impl Miiimg {
    /// Initializes the `miiimg` service.
    ///
    /// Returns `None` when another [`Miiimg`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !IMG_OPEN.acquire()
        {
            return Ok(None);
        }
        // SAFETY: this process holds the only `miiimg` guard.
        let res = unsafe { sys::miiimgInitialize() };
        if let Err(err) = crate::result::check(res) {
            IMG_OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Reloads the image database.
    pub fn reload(&self) -> crate::Result<()> {
        let res = unsafe { sys::miiimgReload() };
        crate::result::check(res)
    }

    /// Gets the number of Mii images.
    pub fn count(&self) -> crate::Result<i32> {
        let mut count: sys::s32 = 0;
        let res = unsafe { sys::miiimgGetCount(&mut count) };
        crate::result::check(res)?;
        Ok(count)
    }

    /// Returns whether the image database is empty.
    pub fn is_empty(&self) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::miiimgIsEmpty(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns whether the image database is full.
    pub fn is_full(&self) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::miiimgIsFull(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the image attribute at `index`.
    pub fn get_attribute(&self, index: i32) -> crate::Result<sys::MiiimgImageAttribute> {
        let mut attr: sys::MiiimgImageAttribute = unsafe { mem::zeroed() };
        let res = unsafe { sys::miiimgGetAttribute(index, &mut attr) };
        crate::result::check(res)?;
        Ok(attr)
    }

    /// Loads the image data for `id` into `out_image`.
    pub fn load_image(
        &self,
        id: sys::MiiimgImageId,
        out_image: &mut [u8],
    ) -> crate::Result<()> {
        // guard is open.
        let res = unsafe {
            sys::miiimgLoadImage(id, out_image.as_mut_ptr().cast(), out_image.len())
        };
        crate::result::check(res)
    }
}

impl Drop for Miiimg {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `miiimg` service.
        unsafe {
            sys::miiimgExit();
        }
        IMG_OPEN.release();
    }
}
pub fn mii_get_service_session() -> *mut sys::Service {
    unsafe { sys::miiGetServiceSession() }
}
