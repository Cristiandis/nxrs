//! Error library applet wrappers from `switch/applets/error.h`.
//!
//! These wrappers build the libnx error applet arguments and launch the
//! error applet. The applet can write an error report to the system log, so
//! use it with care.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::error::SystemErrorConfig;
//!
//! let mut config = SystemErrorConfig::new(c"Something failed", None)?;
//! config.show()?;
//! # Ok::<(), nxrs::Error>(())
//! ```

use core::ffi::CStr;
use core::mem;
use nxrs_sys as sys;

/// An error code shown by the error applet as `XXXX-XXXX`.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct ErrorCode {
    low: u32,
    desc: u32,
}

impl ErrorCode {
    /// Creates an error code from its module portion and description.
    pub const fn new(low: u32, desc: u32) -> Self {
        Self { low, desc }
    }

    /// Creates an error code from a safe [`crate::Error`].
    ///
    /// The module portion adds 2000 to the libnx module id, matching
    /// `errorCodeCreateResult` in libnx.
    pub fn from_error(err: crate::Error) -> Self {
        Self {
            low: 2000 + err.module(),
            desc: err.description(),
        }
    }

    /// Creates an invalid error code with zero fields.
    pub const fn invalid() -> Self {
        Self { low: 0, desc: 0 }
    }

    /// Returns `true` when the module portion is non-zero.
    pub const fn is_valid(self) -> bool {
        self.low != 0
    }

    fn to_sys(self) -> sys::ErrorCode {
        sys::ErrorCode {
            low: self.low,
            desc: self.desc,
        }
    }
}

/// A configurable system error dialog.
pub struct SystemErrorConfig {
    raw: sys::ErrorSystemConfig,
}

impl SystemErrorConfig {
    /// Creates a system error dialog configuration.
    ///
    /// Calls `errorSystemCreate`. `dialog_message` and the optional
    /// `fullscreen_message` are UTF-8 C strings. The applet writes an error
    /// report to the system log when shown.
    pub fn new(
        dialog_message: &CStr,
        fullscreen_message: Option<&CStr>,
    ) -> crate::Result<Self> {
        let mut raw: sys::ErrorSystemConfig = unsafe { mem::zeroed() };
        let fullscreen = match fullscreen_message {
            Some(s) => s.as_ptr(),
            None => core::ptr::null(),
        };
        let res = unsafe {
            sys::errorSystemCreate(&mut raw, dialog_message.as_ptr(), fullscreen)
        };
        crate::result::check(res)?;
        Ok(Self { raw })
    }

    /// Sets the error code.
    pub fn set_code(&mut self, code: ErrorCode) {
        unsafe {
            sys::nxrs_inline_errorSystemSetCode(&mut self.raw, code.to_sys());
        }
    }

    /// Sets the error code from a safe [`crate::Error`].
    pub fn set_error(&mut self, err: crate::Error) {
        unsafe {
            sys::nxrs_inline_errorSystemSetResult(&mut self.raw, err.raw());
        }
    }

    /// Sets the language code.
    pub fn set_language_code(&mut self, code: u64) {
        unsafe {
            sys::nxrs_inline_errorSystemSetLanguageCode(&mut self.raw, code);
        }
    }

    /// Sets or clears the optional error context.
    pub fn set_context(&mut self, context: Option<&sys::ErrorContext>) {
        let ptr = match context {
            Some(c) => c as *const sys::ErrorContext,
            None => core::ptr::null(),
        };
        // SAFETY: `self.raw` is initialized and `ptr` is null or a valid
        // context.
        unsafe {
            sys::errorSystemSetContext(&mut self.raw, ptr);
        }
    }

    /// Shows the system error dialog.
    pub fn show(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::errorSystemShow(&mut self.raw) };
        crate::result::check(res)
    }
}

/// A configurable application error dialog.
pub struct ApplicationErrorConfig {
    raw: sys::ErrorApplicationConfig,
}

impl ApplicationErrorConfig {
    /// Creates an application error dialog configuration.
    ///
    /// Calls `errorApplicationCreate`. `dialog_message` and the optional
    /// `fullscreen_message` are UTF-8 C strings. The applet writes an error
    /// report to the system log when shown.
    pub fn new(
        dialog_message: &CStr,
        fullscreen_message: Option<&CStr>,
    ) -> crate::Result<Self> {
        let mut raw: sys::ErrorApplicationConfig = unsafe { mem::zeroed() };
        let fullscreen = match fullscreen_message {
            Some(s) => s.as_ptr(),
            None => core::ptr::null(),
        };
        let res = unsafe {
            sys::errorApplicationCreate(&mut raw, dialog_message.as_ptr(), fullscreen)
        };
        crate::result::check(res)?;
        Ok(Self { raw })
    }

    /// Sets the raw error number shown in the dialog.
    pub fn set_number(&mut self, number: u32) {
        unsafe {
            sys::nxrs_inline_errorApplicationSetNumber(&mut self.raw, number);
        }
    }

    /// Sets the language code.
    pub fn set_language_code(&mut self, code: u64) {
        unsafe {
            sys::nxrs_inline_errorApplicationSetLanguageCode(&mut self.raw, code);
        }
    }

    /// Shows the application error dialog.
    pub fn show(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::errorApplicationShow(&mut self.raw) };
        crate::result::check(res)
    }
}

/// Shows a normal error dialog for `err`.
///
/// Calls `errorResultShow`. `jump` normally is `true`. The applet writes
/// an error report to the system log.
pub fn show_error(
    err: crate::Error,
    jump: bool,
    context: Option<&sys::ErrorContext>,
) -> crate::Result<()> {
    let ptr = match context {
        Some(c) => c as *const sys::ErrorContext,
        None => core::ptr::null(),
    };
    // SAFETY: `er` is a raw libnx result code and `ptr` is null or valid.
    let res = unsafe { sys::errorResultShow(err.raw(), jump, ptr) };
    crate::result::check(res)
}

/// Shows a normal error dialog for an error code.
///
/// Calls `errorCodeShow`. The applet writes an error report to the
/// system log.
pub fn show_code(
    code: ErrorCode,
    jump: bool,
    context: Option<&sys::ErrorContext>,
) -> crate::result::Result<()> {
    let ptr = match context {
        Some(c) => c as *const sys::ErrorContext,
        None => core::ptr::null(),
    };
    let res = unsafe { sys::errorCodeShow(code.to_sys(), jump, ptr) };
    crate::result::check(res)
}

/// Builds an `ErrorResultBacktrace` from up to 32 libnx result codes.
///
///
/// # Panics
///
/// Panics if `entries` has more than 32 entries.
pub fn create_backtrace(entries: &[u32]) -> crate::Result<sys::ErrorResultBacktrace> {
    assert!(entries.len() <= 32, "backtrace can hold at most 32 entries");
    let mut out: sys::ErrorResultBacktrace = unsafe { mem::zeroed() };
    let res = unsafe {
        sys::errorResultBacktraceCreate(&mut out, entries.len() as sys::s32, entries.as_ptr())
    };
    crate::result::check(res)?;
    Ok(out)
}

/// Shows an error dialog with a result backtrace.
///
/// Calls `errorResultBacktraceShow`. The applet writes an error report
/// to the system log.
pub fn show_error_backtrace(
    err: crate::Error,
    backtrace: &sys::ErrorResultBacktrace,
) -> crate::Result<()> {
    // SAFETY: `backtrace` is valid and libnx reads it during the call.
    let res = unsafe { sys::errorResultBacktraceShow(err.raw(), backtrace) };
    crate::result::check(res)
}

/// Shows the EULA applet for `region`.
pub fn show_eula(region: sys::SetRegion) -> crate::Result<()> {
    // SAFETY: `region` is a plain enum value passed to libnx.
    let res = unsafe { sys::errorEulaShow(region) };
    crate::result::check(res)
}

/// Shows the system update EULA applet.
///
/// Calls `errorSystemUpdateEulaShow`. The EULA data address must be
/// 0x1000-byte aligned.
///
/// # Panics
///
/// Panics if `eula` is not 0x1000-byte aligned.
pub fn show_system_update_eula(
    region: sys::SetRegion,
    eula: &sys::ErrorEulaData,
) -> crate::Result<()> {
    assert!(
        (eula as *const sys::ErrorEulaData as usize) % 0x1000 == 0,
        "EULA data must be 0x1000-byte aligned"
    );
    let res = unsafe { sys::errorSystemUpdateEulaShow(region, eula) };
    crate::result::check(res)
}

/// Shows a full-screen recorded error for `code` and `timestamp`.
pub fn show_record_code(code: ErrorCode, timestamp: u64) -> crate::Result<()> {
    let res = unsafe { sys::errorCodeRecordShow(code.to_sys(), timestamp) };
    crate::result::check(res)
}

/// Shows a full-screen recorded error for `err` and `timestamp`.
///
/// This wraps `show_record_code` with [`ErrorCode::from_error`].
pub fn show_record_error(err: crate::Error, timestamp: u64) -> crate::Result<()> {
    show_record_code(ErrorCode::from_error(err), timestamp)
}

/// Shows a full-screen recorded error from a raw libnx result code.
///
/// Calls libnx's `errorResultRecordShow`.
pub fn show_result_record(err: crate::Error, timestamp: u64) -> crate::Result<()> {
    let res = unsafe { sys::nxrs_inline_errorResultRecordShow(err.raw(), timestamp) };
    crate::result::check(res)
}
