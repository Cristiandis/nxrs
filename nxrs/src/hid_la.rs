//! Controller applet launchers from `switch/applets/hid_la.h`.
//!
//! The `create_*_arg` functions return initialized libnx argument structs.
//! Pass them by reference to the matching `show_*` function.

use core::ffi::CStr;
use core::mem;
use nxrs_sys as sys;

/// Creates a controller support argument with the libnx defaults.
pub fn create_controller_support_arg() -> sys::HidLaControllerSupportArg {
    let mut arg: sys::HidLaControllerSupportArg = unsafe { mem::zeroed() };
    unsafe { sys::hidLaCreateControllerSupportArg(&mut arg) };
    arg
}

/// Creates a controller firmware update argument with the libnx defaults.
pub fn create_controller_firmware_update_arg() -> sys::HidLaControllerFirmwareUpdateArg {
    let mut arg: sys::HidLaControllerFirmwareUpdateArg = unsafe { mem::zeroed() };
    unsafe { sys::hidLaCreateControllerFirmwareUpdateArg(&mut arg) };
    arg
}

/// Creates a controller key remapping argument with the libnx defaults.
pub fn create_controller_key_remapping_arg() -> sys::HidLaControllerKeyRemappingArg {
    let mut arg: sys::HidLaControllerKeyRemappingArg = unsafe { mem::zeroed() };
    unsafe { sys::hidLaCreateControllerKeyRemappingArg(&mut arg) };
    arg
}

/// Sets the explain text for controller `id`.
///
///
/// # Panics
///
/// Panics if `id` is 8 or more, or if `text` is longer than `0x80` bytes
/// without its null terminator.
pub fn set_explain_text(
    arg: &mut sys::HidLaControllerSupportArg,
    text: &CStr,
    id: sys::HidNpadIdType,
) -> crate::Result<()> {
    assert!(id < 8, "controller id must be less than 8");
    assert!(text.to_bytes().len() <= 0x80, "explain text must not exceed 0x80 bytes");
    // length, and `id` is in range.
    let res = unsafe { sys::hidLaSetExplainText(arg, text.as_ptr(), id) };
    crate::result::check(res)
}

/// Launches the controller support applet and returns its result info.
pub fn show_controller_support(
    arg: &sys::HidLaControllerSupportArg,
) -> crate::Result<sys::HidLaControllerSupportResultInfo> {
    let mut info: sys::HidLaControllerSupportResultInfo = unsafe { mem::zeroed() };
    let res = unsafe { sys::hidLaShowControllerSupport(&mut info, arg) };
    crate::result::check(res)?;
    Ok(info)
}

/// Launches the system version of the controller support applet.
pub fn show_controller_support_for_system(
    arg: &sys::HidLaControllerSupportArg,
    flag: bool,
) -> crate::Result<sys::HidLaControllerSupportResultInfo> {
    let mut info: sys::HidLaControllerSupportResultInfo = unsafe { mem::zeroed() };
    let res = unsafe { sys::hidLaShowControllerSupportForSystem(&mut info, arg, flag) };
    crate::result::check(res)?;
    Ok(info)
}

/// Launches the controller strap guide applet.
pub fn show_controller_strap_guide() -> crate::Result<()> {
    let res = unsafe { sys::hidLaShowControllerStrapGuide() };
    crate::result::check(res)
}

/// Launches the controller firmware update applet.
pub fn show_controller_firmware_update(
    arg: &sys::HidLaControllerFirmwareUpdateArg,
) -> crate::Result<()> {
    let res = unsafe { sys::hidLaShowControllerFirmwareUpdate(arg) };
    crate::result::check(res)
}

/// Launches the system version of the controller firmware update applet.
pub fn show_controller_firmware_update_for_system(
    arg: &sys::HidLaControllerFirmwareUpdateArg,
    caller: sys::HidLaControllerSupportCaller,
) -> crate::Result<()> {
    let res = unsafe { sys::hidLaShowControllerFirmwareUpdateForSystem(arg, caller) };
    crate::result::check(res)
}

/// Launches the system version of the controller key remapping applet.
pub fn show_controller_key_remapping_for_system(
    arg: &sys::HidLaControllerKeyRemappingArg,
    caller: sys::HidLaControllerSupportCaller,
) -> crate::Result<()> {
    let res = unsafe { sys::hidLaShowControllerKeyRemappingForSystem(arg, caller) };
    crate::result::check(res)
}
