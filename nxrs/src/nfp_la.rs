//! Amiibo settings applet launchers from `switch/applets/nfp_la.h`.
//!
//! These functions run the Amiibo settings applet flows. The input structs
//! are read during the call and the outputs are returned by value.

use core::mem;
use nxrs_sys as sys;

/// Runs the Amiibo formatter applet.
///
/// Calls `nfpLaStartFormatter`. Returns the output tag info and device
/// handle.
pub fn start_formatter(
    in_param: &sys::NfpLaAmiiboSettingsStartParam,
) -> crate::Result<(sys::NfpTagInfo, sys::NfcDeviceHandle)> {
    let mut tag_info: sys::NfpTagInfo = unsafe { mem::zeroed() };
    let mut handle: sys::NfcDeviceHandle = unsafe { mem::zeroed() };
    let res = unsafe { sys::nfpLaStartFormatter(in_param, &mut tag_info, &mut handle) };
    crate::result::check(res)?;
    Ok((tag_info, handle))
}

/// Runs the Amiibo game data eraser applet.
///
/// Calls `nfpLaStartGameDataEraser`. Returns the output tag info and
/// device handle.
pub fn start_game_data_eraser(
    in_param: &sys::NfpLaAmiiboSettingsStartParam,
    in_tag_info: &sys::NfpTagInfo,
) -> crate::Result<(sys::NfpTagInfo, sys::NfcDeviceHandle)> {
    let mut tag_info: sys::NfpTagInfo = unsafe { mem::zeroed() };
    let mut handle: sys::NfcDeviceHandle = unsafe { mem::zeroed() };
    let res =
        unsafe { sys::nfpLaStartGameDataEraser(in_param, in_tag_info, &mut tag_info, &mut handle) };
    crate::result::check(res)?;
    Ok((tag_info, handle))
}

/// Runs the Amiibo nickname and owner settings applet.
///
/// Calls `nfpLaStartNicknameAndOwnerSettings`. Returns the output tag
/// info, device handle, registration flag, and registration info.
pub fn start_nickname_and_owner_settings(
    in_param: &sys::NfpLaAmiiboSettingsStartParam,
    in_tag_info: &sys::NfpTagInfo,
    in_reg_info: &sys::NfpRegisterInfo,
) -> crate::Result<(
    sys::NfpTagInfo,
    sys::NfcDeviceHandle,
    bool,
    sys::NfpRegisterInfo,
)> {
    let mut tag_info: sys::NfpTagInfo = unsafe { mem::zeroed() };
    let mut handle: sys::NfcDeviceHandle = unsafe { mem::zeroed() };
    let mut flag = false;
    let mut reg_info: sys::NfpRegisterInfo = unsafe { mem::zeroed() };
    // SAFETY: the inputs are readable and all outputs are writable.
    let res = unsafe {
        sys::nfpLaStartNicknameAndOwnerSettings(
            in_param,
            in_tag_info,
            in_reg_info,
            &mut tag_info,
            &mut handle,
            &mut flag,
            &mut reg_info,
        )
    };
    crate::result::check(res)?;
    Ok((tag_info, handle, flag, reg_info))
}

/// Runs the Amiibo restorer applet.
///
/// Calls `nfpLaStartRestorer`. Returns the output tag info and device
/// handle.
pub fn start_restorer(
    in_param: &sys::NfpLaAmiiboSettingsStartParam,
    in_tag_info: &sys::NfpTagInfo,
) -> crate::Result<(sys::NfpTagInfo, sys::NfcDeviceHandle)> {
    let mut tag_info: sys::NfpTagInfo = unsafe { mem::zeroed() };
    let mut handle: sys::NfcDeviceHandle = unsafe { mem::zeroed() };
    let res = unsafe { sys::nfpLaStartRestorer(in_param, in_tag_info, &mut tag_info, &mut handle) };
    crate::result::check(res)?;
    Ok((tag_info, handle))
}
