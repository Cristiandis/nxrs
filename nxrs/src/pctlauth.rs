//! Parental control applet launchers from `switch/applets/pctlauth.h`.
//!
//! These functions launch the parental control passcode applet.

use nxrs_sys as sys;

/// Launches the applet to change the parental control passcode.
pub fn change_passcode() -> crate::Result<()> {
    let res = unsafe { sys::pctlauthChangePasscode() };
    crate::result::check(res)
}

/// Launches the applet to register a new parental control passcode.
pub fn register_passcode() -> crate::Result<()> {
    let res = unsafe { sys::pctlauthRegisterPasscode() };
    crate::result::check(res)
}

/// Launches the parental control passcode applet.
pub fn show(flag: bool) -> crate::Result<()> {
    let res = unsafe { sys::pctlauthShow(flag) };
    crate::result::check(res)
}

/// Launches the parental control passcode applet with three raw arguments.
pub fn show_ex(arg0: u8, arg1: u8, arg2: u8) -> crate::Result<()> {
    let res = unsafe { sys::pctlauthShowEx(arg0, arg1, arg2) };
    crate::result::check(res)
}

/// Launches the passcode applet for the parental control configuration.
pub fn show_for_configuration() -> crate::Result<()> {
    let res = unsafe { sys::pctlauthShowForConfiguration() };
    crate::result::check(res)
}
