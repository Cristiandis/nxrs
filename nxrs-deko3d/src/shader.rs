//! Shader wrapper.

use crate::enums::Stage;
use crate::error::{Error, Result};
use crate::memory::{MemBlock, MemBlockFlags, MemBlockInner};
use alloc::rc::Rc;
use core::mem;
use deko3d_sys as sys;

/// A compiled deko3d shader.
///
/// The shader keeps its code memory block alive.
pub struct Shader {
    raw: sys::DkShader,
    mem: Rc<MemBlockInner>,
}

impl Shader {
    /// Initializes a shader from compiled code in `code_mem`.
    ///
    /// Calls `dkShaderMakerDefaults` and `dkShaderInitialize`.
    ///
    /// The code is a DKSH file as written by `uam`. Copy it into `code_mem`
    /// at `code_offset` first. The sizes in its header are checked, but the
    /// GPU code itself is not.
    ///
    /// # Errors
    ///
    /// - [`Error::BadFlags`] if `code_mem` lacks [`MemBlockFlags::CODE`] or
    ///   CPU access.
    /// - [`Error::MisalignedData`] if `code_offset` is not a multiple of
    ///   0x100.
    /// - [`Error::InvalidShader`] if the code is not a valid DKSH file, or
    ///   does not fit in front of the last 0x400 bytes of the block, which
    ///   the GPU cannot use.
    pub fn new(code_mem: &MemBlock, code_offset: u32) -> Result<Self> {
        if code_mem.flags().bits() & MemBlockFlags::CODE.bits() == 0 {
            return Err(Error::BadFlags);
        }
        if code_offset % sys::DK_SHADER_CODE_ALIGNMENT != 0 {
            return Err(Error::MisalignedData);
        }
        let inner = code_mem.keepalive();
        if inner.cpu_addr().is_null() {
            return Err(Error::BadFlags);
        }
        check_header(
            |offset| {
                let end = code_offset.checked_add(offset)?.checked_add(4)?;
                if end > code_mem.size() {
                    return None;
                }
                // SAFETY: the 4 bytes are inside the CPU mapping of the block.
                let bytes = unsafe {
                    inner
                        .cpu_addr()
                        .add(end as usize - 4)
                        .cast::<[u8; 4]>()
                        .read_volatile()
                };
                Some(u32::from_le_bytes(bytes))
            },
            (code_mem.size() - sys::DK_SHADER_CODE_UNUSABLE_SIZE).saturating_sub(code_offset),
        )
        .ok_or(Error::InvalidShader)?;
        let mut maker: sys::DkShaderMaker = unsafe { mem::zeroed() };
        unsafe {
            sys::deko3d_inline_dkShaderMakerDefaults(&mut maker, code_mem.raw(), code_offset)
        };
        let mut raw: sys::DkShader = unsafe { mem::zeroed() };
        unsafe { sys::dkShaderInitialize(&mut raw, &maker) };
        Ok(Self { raw, mem: inner })
    }

    /// Returns whether the shader is valid.
    ///
    /// Calls `dkShaderIsValid`.
    pub fn is_valid(&self) -> bool {
        // SAFETY: this value owns the shader data.
        unsafe { sys::dkShaderIsValid(&self.raw) }
    }

    /// Returns the shader stage, or `None` if deko3d does not know it.
    ///
    /// Calls `dkShaderGetStage`.
    pub fn stage(&self) -> Option<Stage> {
        // SAFETY: this value owns the shader data.
        Stage::from_raw(unsafe { sys::dkShaderGetStage(&self.raw) })
    }

    pub(crate) fn keepalive(&self) -> &Rc<MemBlockInner> {
        &self.mem
    }

    pub(crate) fn raw(&self) -> &sys::DkShader {
        &self.raw
    }
}

/// Checks the parts of a DKSH header that deko3d trusts.
///
/// `word` reads a `u32` at a byte offset and `room` is the largest size the
/// whole file may have.
fn check_header(word: impl Fn(u32) -> Option<u32>, room: u32) -> Option<()> {
    const MAGIC: u32 = u32::from_le_bytes(*b"DKSH");
    const HEADER_SIZE: u32 = 24;
    const PROGRAM_SIZE: u32 = 64;
    let header_size = word(4)?;
    let control_size = word(8)?;
    let code_size = word(12)?;
    let programs = word(16)?;
    let program_count = word(20)?;
    let valid = word(0)? == MAGIC
        && header_size >= HEADER_SIZE
        && header_size <= control_size
        && control_size.checked_add(code_size)? <= room
        && programs % 4 == 0
        && program_count >= 1
        && programs.checked_add(program_count.checked_mul(PROGRAM_SIZE)?)? <= control_size;
    valid.then_some(())
}

#[cfg(test)]
mod tests {
    use super::check_header;

    fn header(edit: impl Fn(&mut [u32; 6])) -> Option<()> {
        // Header, control, code size, program table offset and count.
        let mut words = [u32::from_le_bytes(*b"DKSH"), 24, 0x100, 0x200, 64, 1];
        edit(&mut words);
        check_header(|offset| words.get(offset as usize / 4).copied(), 0x1000)
    }

    #[test]
    fn accepts_a_valid_header() {
        assert!(header(|_| {}).is_some());
    }

    #[test]
    fn rejects_bad_headers() {
        assert!(header(|w| w[0] = 0).is_none(), "magic");
        assert!(
            header(|w| w[3] = 0x1000).is_none(),
            "code outside the block"
        );
        assert!(header(|w| w[3] = u32::MAX).is_none(), "size overflow");
        assert!(header(|w| w[4] = 0x100).is_none(), "program table outside");
        assert!(header(|w| w[4] = u32::MAX - 3).is_none(), "table overflow");
        assert!(header(|w| w[5] = 0).is_none(), "no programs");
    }
}
