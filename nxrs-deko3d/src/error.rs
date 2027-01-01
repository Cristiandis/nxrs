//! Error type for deko3d wrappers.

use deko3d_sys as sys;

/// Errors reported by deko3d.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// A generic failure.
    Fail,
    /// A wait operation timed out.
    Timeout,
    /// The operation ran out of memory.
    OutOfMemory,
    /// The operation is not implemented.
    NotImplemented,
    /// A size or alignment requirement was not met.
    MisalignedSize,
    /// A data alignment requirement was not met.
    MisalignedData,
    /// An input value or buffer was not valid.
    BadInput,
    /// A flag value was not valid.
    BadFlags,
    /// An object was in the wrong state for the operation.
    BadState,
    /// deko3d returned a result code that this crate does not know.
    Unknown(u32),
    /// A deko3d object could not be created.
    CreationFailed,
    /// The shader code is damaged, cut off, or not a DKSH file.
    InvalidShader,
    /// Something else is drawing to the screen.
    WindowInUse,
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let message = match self {
            Error::Fail => "deko3d operation failed",
            Error::Timeout => "deko3d operation timed out",
            Error::OutOfMemory => "deko3d ran out of memory",
            Error::NotImplemented => "deko3d operation is not implemented",
            Error::MisalignedSize => "deko3d size or alignment is not valid",
            Error::MisalignedData => "deko3d data alignment is not valid",
            Error::BadInput => "deko3d input is not valid",
            Error::BadFlags => "deko3d flags are not valid",
            Error::BadState => "deko3d object is in the wrong state",
            Error::Unknown(_) => "deko3d returned an unknown result",
            Error::CreationFailed => "deko3d object creation failed",
            Error::InvalidShader => "the shader is not a valid DKSH file",
            Error::WindowInUse => "something else is drawing to the screen",
        };
        f.write_str(message)
    }
}

impl core::error::Error for Error {}

impl From<sys::DkResult> for Error {
    fn from(result: sys::DkResult) -> Self {
        match result {
            sys::DkResult_DkResult_Success => Error::Fail,
            sys::DkResult_DkResult_Fail => Error::Fail,
            sys::DkResult_DkResult_Timeout => Error::Timeout,
            sys::DkResult_DkResult_OutOfMemory => Error::OutOfMemory,
            sys::DkResult_DkResult_NotImplemented => Error::NotImplemented,
            sys::DkResult_DkResult_MisalignedSize => Error::MisalignedSize,
            sys::DkResult_DkResult_MisalignedData => Error::MisalignedData,
            sys::DkResult_DkResult_BadInput => Error::BadInput,
            sys::DkResult_DkResult_BadFlags => Error::BadFlags,
            sys::DkResult_DkResult_BadState => Error::BadState,
            other => Error::Unknown(other),
        }
    }
}

/// A deko3d result type.
pub type Result<T> = core::result::Result<T, Error>;

pub(crate) fn check(result: sys::DkResult) -> Result<()> {
    if result == sys::DkResult_DkResult_Success {
        Ok(())
    } else {
        Err(Error::from(result))
    }
}
