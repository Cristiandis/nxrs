//! Mii applet launchers from `switch/applets/mii_la.h`.
//!
//! These functions launch the Mii editor applets. The edit functions return
//! copies of Mii data and do not change the Mii database.

use core::mem;
use nxrs_sys as sys;

/// Launches the Mii editor for `special_key_code`.
pub fn show_mii_edit(special_key_code: sys::MiiSpecialKeyCode) -> crate::Result<()> {
    let res = unsafe { sys::miiLaShowMiiEdit(special_key_code) };
    crate::result::check(res)
}

/// Creates a Mii with the applet and returns it without saving.
pub fn create_mii(special_key_code: sys::MiiSpecialKeyCode) -> crate::Result<sys::MiiCharInfo> {
    let mut out: sys::MiiCharInfo = unsafe { mem::zeroed() };
    let res = unsafe { sys::miiLaCreateMii(special_key_code, &mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Edits `input` with the applet and returns the edited Mii without saving.
pub fn edit_mii(
    special_key_code: sys::MiiSpecialKeyCode,
    input: &sys::MiiCharInfo,
) -> crate::Result<sys::MiiCharInfo> {
    let mut out: sys::MiiCharInfo = unsafe { mem::zeroed() };
    let res = unsafe { sys::miiLaEditMii(special_key_code, input, &mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// Appends a Mii from the database and returns its index.
pub fn append_mii(special_key_code: sys::MiiSpecialKeyCode) -> crate::Result<i32> {
    let mut index: sys::s32 = 0;
    let res = unsafe { sys::miiLaAppendMii(special_key_code, &mut index) };
    crate::result::check(res)?;
    Ok(index)
}

/// Appends Mii images for the given UUIDs and returns the image index.
///
/// # Panics
///
/// Panics if `valid_uuid_array` has more than `i32::MAX` entries.
pub fn append_mii_image(
    special_key_code: sys::MiiSpecialKeyCode,
    valid_uuid_array: &[sys::Uuid],
) -> crate::Result<i32> {
    assert!(
        valid_uuid_array.len() <= i32::MAX as usize,
        "too many UUIDs"
    );
    let count = valid_uuid_array.len() as i32;
    let mut index: sys::s32 = 0;
    let res = unsafe {
        sys::miiLaAppendMiiImage(
            special_key_code,
            valid_uuid_array.as_ptr(),
            count,
            &mut index,
        )
    };
    crate::result::check(res)?;
    Ok(index)
}

/// Updates Mii images for the given UUIDs and returns the image index.
///
/// # Panics
///
/// Panics if `valid_uuid_array` has more than `i32::MAX` entries.
pub fn update_mii_image(
    special_key_code: sys::MiiSpecialKeyCode,
    valid_uuid_array: &[sys::Uuid],
    used_uuid: sys::Uuid,
) -> crate::Result<i32> {
    assert!(
        valid_uuid_array.len() <= i32::MAX as usize,
        "too many UUIDs"
    );
    let count = valid_uuid_array.len() as i32;
    let mut index: sys::s32 = 0;
    let res = unsafe {
        sys::miiLaUpdateMiiImage(
            special_key_code,
            valid_uuid_array.as_ptr(),
            count,
            used_uuid,
            &mut index,
        )
    };
    crate::result::check(res)?;
    Ok(index)
}
