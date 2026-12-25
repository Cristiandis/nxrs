//! Shader wrapper.

use crate::memory::{MemBlock, MemBlockFlags, MemBlockInner};
use alloc::rc::Rc;
use core::mem;
use deko3d_sys as sys;

/// A compiled deko3d shader.
///
/// The shader keeps its code memory block alive.
pub struct Shader {
    raw: sys::DkShader,
    _mem: Rc<MemBlockInner>,
}

impl Shader {
    /// Initializes a shader from compiled code in `code_mem`.
    ///
    /// Calls `dkShaderMakerDefaults` and `dkShaderInitialize`.
    ///
    /// # Panics
    ///
    /// Panics if `code_mem` does not have [`MemBlockFlags::CODE`], if
    /// `code_offset` is not aligned to `DK_SHADER_CODE_ALIGNMENT` (0x100), or
    /// if the code would fall into the unusable tail of the block.
    pub fn new(code_mem: &MemBlock, code_offset: u32) -> Self {
        assert!(
            code_mem.flags().union(MemBlockFlags::CODE) == code_mem.flags(),
            "shader code must be stored in a memory block with MemBlockFlags::CODE"
        );
        assert_eq!(
            code_offset % sys::DK_SHADER_CODE_ALIGNMENT,
            0,
            "shader code offset must be aligned to 0x100 bytes"
        );
        let end = code_offset
            .checked_add(sys::DK_SHADER_CODE_UNUSABLE_SIZE)
            .expect("shader code offset overflow");
        assert!(
            end <= code_mem.size(),
            "shader code must leave room for the unusable tail of the memory block"
        );
        let mut maker: sys::DkShaderMaker = unsafe { mem::zeroed() };
        unsafe {
            sys::deko3d_inline_dkShaderMakerDefaults(&mut maker, code_mem.raw(), code_offset)
        };
        let mut raw: sys::DkShader = unsafe { mem::zeroed() };
        unsafe { sys::dkShaderInitialize(&mut raw, &maker) };
        Self {
            raw,
            _mem: code_mem.keepalive(),
        }
    }

    /// Returns whether the shader is valid.
    ///
    /// Calls `dkShaderIsValid`.
    pub fn is_valid(&self) -> bool {
        // SAFETY: this value owns the shader data.
        unsafe { sys::dkShaderIsValid(&self.raw) }
    }

    /// Returns the shader stage.
    ///
    /// Calls `dkShaderGetStage`.
    pub fn stage(&self) -> sys::DkStage {
        // SAFETY: this value owns the shader data.
        unsafe { sys::dkShaderGetStage(&self.raw) }
    }

    pub(crate) fn raw(&self) -> &sys::DkShader {
        &self.raw
    }
}
