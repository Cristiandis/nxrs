//! Account service wrappers from `switch/services/acc.h`.
//!
//! [`Account`] is an exclusive guard for the selected `acc:*` service.
//! [`Profile`] wraps an account profile child session and closes it in `Drop`.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::account::{Account, ServiceType};
//!
//! let account = Account::open(ServiceType::SYSTEM)?.expect("account open");
//! let count = account.user_count()?;
//! # let _ = count;
//! # Ok::<(), nxrs::Error>(())
//! ```

use core::marker::PhantomData;
use core::mem;
use crate::guard::Guard;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

/// The account service type passed to [`Account::open`].
pub struct ServiceType;

impl ServiceType {
    /// The application service (`acc:u0`).
    pub const APPLICATION: sys::AccountServiceType =
        sys::AccountServiceType_AccountServiceType_Application;
    /// The system service (`acc:u1`).
    pub const SYSTEM: sys::AccountServiceType =
        sys::AccountServiceType_AccountServiceType_System;
    /// The administrator service (`acc:su`).
    pub const ADMINISTRATOR: sys::AccountServiceType =
        sys::AccountServiceType_AccountServiceType_Administrator;
}

/// Returns whether `uid` is valid and non-zero.
pub fn account_uid_is_valid(uid: &sys::AccountUid) -> bool {
    // SAFETY: `uid` is a valid libnx struct.
    unsafe { sys::nxrs_inline_accountUidIsValid(uid) }
}

/// An exclusive guard for the selected `acc:*` service.
pub struct Account {
    _private: (),
}

impl Account {
    /// Initializes the account service of type `service_type`.
    ///
    /// Returns `None` when another [`Account`] guard is already alive.
    pub fn open(service_type: sys::AccountServiceType) -> crate::Result<Option<Self>> {
        if !OPEN.acquire()
        {
            return Ok(None);
        }
        // SAFETY: this process holds the only account guard.
        let res = unsafe { sys::accountInitialize(service_type) };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Gets the total number of user profiles.
    pub fn user_count(&self) -> crate::Result<i32> {
        let mut count: sys::s32 = 0;
        let res = unsafe { sys::accountGetUserCount(&mut count) };
        crate::result::check(res)?;
        Ok(count)
    }

    /// Lists all user ids into `uids`.
    ///
    /// Returns the total number of user ids found.
    pub fn list_all_users(&self, uids: &mut [sys::AccountUid]) -> crate::Result<usize> {
        let max = uids.len().min(8).min(sys::s32::MAX as usize) as sys::s32;
        let mut total: sys::s32 = 0;
        // writable.
        let res = unsafe {
            sys::accountListAllUsers(uids.as_mut_ptr(), max, &mut total)
        };
        crate::result::check(res)?;
        Ok(total.max(0) as usize)
    }

    /// Gets the user id of the last opened user.
    pub fn last_opened_user(&self) -> crate::Result<sys::AccountUid> {
        let mut uid: sys::AccountUid = unsafe { mem::zeroed() };
        let res = unsafe { sys::accountGetLastOpenedUser(&mut uid) };
        crate::result::check(res)?;
        Ok(uid)
    }

    /// Opens a profile for `uid`.
    pub fn get_profile(&self, uid: sys::AccountUid) -> crate::Result<Profile<'_>> {
        let mut raw: sys::AccountProfile = unsafe { mem::zeroed() };
        let res = unsafe { sys::accountGetProfile(&mut raw, uid) };
        crate::result::check(res)?;
        Ok(Profile {
            raw,
            _guard: PhantomData,
        })
    }

    /// Returns whether user registration requests are permitted.
    pub fn is_user_registration_request_permitted(&self) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::accountIsUserRegistrationRequestPermitted(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Tries to select a user without interaction.
    pub fn try_select_user_without_interaction(
        &self,
        is_network_service_account_required: bool,
    ) -> crate::Result<sys::AccountUid> {
        let mut uid: sys::AccountUid = unsafe { mem::zeroed() };
        let res = unsafe {
            sys::accountTrySelectUserWithoutInteraction(
                &mut uid,
                is_network_service_account_required,
            )
        };
        crate::result::check(res)?;
        Ok(uid)
    }

    /// Gets the preselected user id, if any.
    pub fn get_preselected_user(&self) -> crate::Result<sys::AccountUid> {
        let mut uid: sys::AccountUid = unsafe { mem::zeroed() };
        let res = unsafe { sys::accountGetPreselectedUser(&mut uid) };
        crate::result::check(res)?;
        Ok(uid)
    }
}

impl Drop for Account {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open account service.
        unsafe {
            sys::accountExit();
        }
        OPEN.release();
    }
}

/// An account profile child session.
pub struct Profile<'a> {
    raw: sys::AccountProfile,
    _guard: PhantomData<&'a Account>,
}

impl Profile<'_> {
    /// Gets the user data and profile base for this profile.
    pub fn get(&mut self) -> crate::Result<(sys::AccountUserData, sys::AccountProfileBase)> {
        // structs.
        let mut userdata: sys::AccountUserData = unsafe { mem::zeroed() };
        let mut profilebase: sys::AccountProfileBase = unsafe { mem::zeroed() };
        let res = unsafe {
            sys::accountProfileGet(&mut self.raw, &mut userdata, &mut profilebase)
        };
        crate::result::check(res)?;
        Ok((userdata, profilebase))
    }

    /// Gets the icon image size in bytes.
    pub fn image_size(&mut self) -> crate::Result<u32> {
        let mut size: u32 = 0;
        let res = unsafe { sys::accountProfileGetImageSize(&mut self.raw, &mut size) };
        crate::result::check(res)?;
        Ok(size)
    }

    /// Loads the profile icon image into `buf`.
    ///
    /// Returns the image size.
    pub fn load_image(&mut self, buf: &mut [u8]) -> crate::Result<u32> {
        let mut size: u32 = 0;
        // the profile is open.
        let res = unsafe {
            sys::accountProfileLoadImage(
                &mut self.raw,
                buf.as_mut_ptr().cast(),
                buf.len(),
                &mut size,
            )
        };
        crate::result::check(res)?;
        Ok(size)
    }
}

impl Drop for Profile<'_> {
    fn drop(&mut self) {
        // SAFETY: this profile session was opened by the account service and
        // is owned here.
        unsafe {
            sys::accountProfileClose(&mut self.raw);
        }
    }
}
