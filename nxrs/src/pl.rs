//! Shared font service wrappers from `switch/services/pl.h`.
//!
//! [`Pl`] keeps the `pl` service open and [`SharedFont`] borrows the mapping
//! until the service closes.

use core::marker::PhantomData;
use crate::guard::Guard;
use nxrs_sys as sys;

static PL_OPEN: Guard = Guard::new();

/// A shared font available from the `pl` service.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SharedFontType {
    /// The standard system font.
    Standard,
    /// Simplified Chinese font.
    ChineseSimplified,
    /// Extended simplified Chinese font.
    ExtendedChineseSimplified,
    /// Traditional Chinese font.
    ChineseTraditional,
    /// Korean font.
    Korean,
    /// Nintendo extended font.
    NintendoExtended,
}

impl SharedFontType {
    fn raw(self) -> sys::PlSharedFontType {
        match self {
            Self::Standard => sys::PlSharedFontType_PlSharedFontType_Standard,
            Self::ChineseSimplified => sys::PlSharedFontType_PlSharedFontType_ChineseSimplified,
            Self::ExtendedChineseSimplified => {
                sys::PlSharedFontType_PlSharedFontType_ExtChineseSimplified
            }
            Self::ChineseTraditional => sys::PlSharedFontType_PlSharedFontType_ChineseTraditional,
            Self::Korean => sys::PlSharedFontType_PlSharedFontType_KO,
            Self::NintendoExtended => sys::PlSharedFontType_PlSharedFontType_NintendoExt,
        }
    }
}

/// An exclusive guard for the `pl` service.
pub struct Pl {
    _private: (),
}

impl Pl {
    /// Opens the user `pl` service.
    ///
    /// Returns `None` when another [`Pl`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !PL_OPEN.acquire()
        {
            return Ok(None);
        }
        // SAFETY: this process holds the only `pl` guard.
        let res = unsafe { sys::plInitialize(sys::PlServiceType_PlServiceType_User) };
        if let Err(err) = crate::result::check(res) {
            PL_OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Returns a shared font mapping.
    ///
    /// The mapping stays valid while the returned [`SharedFont`] exists.
    pub fn shared_font(&self, font_type: SharedFontType) -> crate::Result<SharedFont<'_>> {
        let mut data: sys::PlFontData = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::plGetSharedFontByType(&mut data, font_type.raw()) };
        crate::result::check(res)?;
        let bytes = if data.address.is_null() || data.size == 0 {
            &[]
        } else {
            // SAFETY: libnx returns a mapped font region of `data.size` bytes
            // that stays valid until the service closes. `SharedFont` borrows
            // this guard so the service cannot close first.
            unsafe { core::slice::from_raw_parts(data.address.cast::<u8>(), data.size as usize) }
        };
        Ok(SharedFont {
            data: bytes,
            _service: PhantomData,
        })
    }
}

impl Drop for Pl {
    fn drop(&mut self) {
        // SAFETY: this value owns the `pl` service guard.
        unsafe { sys::plExit() };
        PL_OPEN.release();
    }
}

/// A shared font mapping borrowed from an open [`Pl`] service.
pub struct SharedFont<'a> {
    data: &'a [u8],
    _service: PhantomData<&'a Pl>,
}

impl SharedFont<'_> {
    /// Returns the font file bytes.
    pub fn data(&self) -> &[u8] {
        self.data
    }
}
