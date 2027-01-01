//! Error handling for libnx result codes.
//!
//! Most libnx functions that can fail return a `Result`, which is a `u32`.
//! A value of `0` means success. Any other value is an error code built from
//! three fields:
//!
//! - The module id, bits 0 to 8.
//! - The description, bits 9 to 21.
//! - The remaining bits, which hold additional error information.
//!
//! The safe wrappers convert these codes into [`Result`] and [`Error`].
//! You can also convert a code yourself with [`check`] when you call a raw
//! function from `nxrs-sys`.
//!
//! # Examples
//!
//! ```
//! use nxrs::result::{check, Error};
//!
//! assert!(check(0).is_ok());
//!
//! let err = check(0x0000_F801).unwrap_err();
//! assert_eq!(err.raw(), 0x0000_F801);
//! assert_eq!(err.module(), 0x001);
//! assert_eq!(err.description(), 0x07C);
//! assert_eq!(Error::from_raw(0), None);
//! ```

use core::fmt;

/// A libnx error result code.
///
/// This type wraps the non-zero `Result` value returned by libnx. It is
/// created by [`check`], [`Error::from_raw`], or by any safe wrapper that
/// reports a libnx failure.
///
/// # Examples
///
/// ```
/// use nxrs::Error;
///
/// let err = Error::from_raw(0x0000_F801).unwrap();
/// assert_eq!(err.module(), 1);
/// assert_eq!(err.description(), 0x07C);
/// ```
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Error(u32);

impl Error {
    /// libnx's error for something that is already in use.
    pub(crate) const ALREADY_INITIALIZED: Self =
        Self(345 | (nxrs_sys::LibnxError_AlreadyInitialized as u32) << 9);

    /// libnx's error for a program that may not create executable memory.
    #[cfg(feature = "alloc")]
    pub(crate) const JIT_UNAVAILABLE: Self =
        Self(345 | (nxrs_sys::LibnxError_JitUnavailable as u32) << 9);

    /// libnx's error for running out of memory.
    #[cfg(feature = "alloc")]
    pub(crate) const OUT_OF_MEMORY: Self =
        Self(345 | (nxrs_sys::LibnxError_OutOfMemory as u32) << 9);

    /// Returns the result code for a kernel error description.
    pub(crate) const fn kernel(description: u32) -> u32 {
        1 | description << 9
    }

    /// Creates an error from a raw libnx result code.
    ///
    /// Returns `None` when `code` is `0`, because `0` means success.
    ///
    /// # Examples
    ///
    /// ```
    /// use nxrs::Error;
    ///
    /// assert!(Error::from_raw(0).is_none());
    /// assert_eq!(Error::from_raw(1).unwrap().raw(), 1);
    /// ```
    pub const fn from_raw(code: u32) -> Option<Self> {
        if code == 0 { None } else { Some(Error(code)) }
    }

    /// Returns the raw libnx result code.
    ///
    /// # Examples
    ///
    /// ```
    /// use nxrs::Error;
    ///
    /// assert_eq!(Error::from_raw(0x1234).unwrap().raw(), 0x1234);
    /// ```
    pub const fn raw(self) -> u32 {
        self.0
    }

    /// Returns the module id from bits 0 to 8 of the code.
    ///
    /// Module id `1` is the kernel, `345` is libnx, and `346` to `349` are
    /// the homebrew loader and the NVIDIA and binder libraries.
    ///
    /// # Examples
    ///
    /// ```
    /// use nxrs::Error;
    ///
    /// assert_eq!(Error::from_raw(0x0000_F801).unwrap().module(), 1);
    /// ```
    pub const fn module(self) -> u32 {
        self.0 & 0x1FF
    }

    /// Returns the description from bits 9 to 21 of the code.
    ///
    /// The meaning depends on the module. For example, module `1` uses kernel
    /// error numbers and module `345` uses libnx error numbers.
    ///
    /// # Examples
    ///
    /// ```
    /// use nxrs::Error;
    ///
    /// assert_eq!(Error::from_raw(0x0000_F801).unwrap().description(), 0x07C);
    /// ```
    pub const fn description(self) -> u32 {
        (self.0 >> 9) & 0x1FFF
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "libnx error {:#010x} (module {}, description {})",
            self.0,
            self.module(),
            self.description()
        )
    }
}

impl core::error::Error for Error {}

/// Result type used by the safe `nxrs` wrappers.
///
/// `Ok(T)` holds the value on success. `Err(Error)` holds a libnx failure.
/// The error type is [`Error`], which keeps the raw libnx result code.
///
/// # Examples
///
/// ```
/// use nxrs::result::{Result, check};
///
/// fn do_work(code: u32) -> Result<u32> {
///     check(code)?;
///     Ok(42)
/// }
///
/// assert_eq!(do_work(0).unwrap(), 42);
/// assert!(do_work(1).is_err());
/// ```
pub type Result<T> = core::result::Result<T, Error>;

/// Converts a raw libnx result code into a Rust [`Result`].
///
/// Returns `Ok(())` when `code` is `0`. Returns `Err(Error)` with the same
/// raw code for any other value. Use this when you call a raw function from
/// `nxrs-sys` directly and want to use the safe error type.
///
/// # Examples
///
/// ```
/// use nxrs::result::check;
///
/// assert!(check(0).is_ok());
/// assert_eq!(check(0x0000_F801).unwrap_err().raw(), 0x0000_F801);
/// ```
pub fn check(code: u32) -> Result<()> {
    match Error::from_raw(code) {
        None => Ok(()),
        Some(err) => Err(err),
    }
}
