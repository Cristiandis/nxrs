//! GPU memory block wrapper.

use crate::device::{Device, DeviceInner};
use crate::error::{check, Error, Result};
use crate::flags::define_flags;
use alloc::rc::Rc;
use core::mem;
use deko3d_sys as sys;

define_flags! {
    /// Flags for [`MemBlock::new`].
    pub struct MemBlockFlags {
        /// CPU accesses are not allowed.
        CPU_NONE = sys::DkMemAccess_None << sys::DkMemBlockFlags_CpuAccessShift;
        /// CPU accesses bypass the cache.
        CPU_UNCACHED = sys::DkMemAccess_Uncached << sys::DkMemBlockFlags_CpuAccessShift;
        /// CPU accesses use the cache.
        CPU_CACHED = sys::DkMemAccess_Cached << sys::DkMemBlockFlags_CpuAccessShift;
        /// GPU accesses bypass the cache.
        GPU_UNCACHED = sys::DkMemAccess_Uncached << sys::DkMemBlockFlags_GpuAccessShift;
        /// GPU accesses use the cache.
        GPU_CACHED = sys::DkMemAccess_Cached << sys::DkMemBlockFlags_GpuAccessShift;
        /// The block holds shader code.
        CODE = sys::DkMemBlockFlags_Code;
        /// The block holds an image.
        IMAGE = sys::DkMemBlockFlags_Image;
        /// The block is zero filled at creation.
        ZERO_FILL_INIT = sys::DkMemBlockFlags_ZeroFillInit;
    }
}

pub(crate) struct MemBlockInner {
    raw: sys::DkMemBlock,
    size: u32,
    flags: MemBlockFlags,
    _device: Rc<DeviceInner>,
}

impl Drop for MemBlockInner {
    fn drop(&mut self) {
        // SAFETY: this value owns the memory block handle; `_device` is dropped
        // after this method returns.
        unsafe { sys::dkMemBlockDestroy(self.raw) };
    }
}

/// A block of GPU accessible memory.
///
/// The block is kept alive while an image, shader, variable, or command
/// buffer still refers to it.
pub struct MemBlock {
    inner: Rc<MemBlockInner>,
}

impl MemBlock {
    /// Creates a memory block.
    ///
    /// Calls `dkMemBlockMakerDefaults` and `dkMemBlockCreate`.
    pub fn new(device: &Device, size: u32, flags: MemBlockFlags) -> Result<Self> {
        let mut maker: sys::DkMemBlockMaker = unsafe { mem::zeroed() };
        unsafe { sys::deko3d_inline_dkMemBlockMakerDefaults(&mut maker, device.raw(), size) };
        maker.flags = flags.bits();
        // SAFETY: `maker` is valid for the call.
        let raw = unsafe { sys::dkMemBlockCreate(&maker) };
        if raw.is_null() {
            return Err(Error::CreationFailed);
        }
        Ok(Self {
            inner: Rc::new(MemBlockInner {
                raw,
                size,
                flags,
                _device: device.keepalive(),
            }),
        })
    }

    /// Returns the block size in bytes.
    pub fn size(&self) -> u32 {
        self.inner.size
    }

    /// Returns the GPU address of the block.
    pub fn gpu_addr(&self) -> u64 {
        unsafe { sys::dkMemBlockGetGpuAddr(self.inner.raw) }
    }

    /// Returns the CPU mapping of the block, or `None` when it has no CPU
    /// mapping.
    pub fn cpu_slice(&mut self) -> Option<&mut [u8]> {
        let ptr = unsafe { sys::dkMemBlockGetCpuAddr(self.inner.raw) }.cast::<u8>();
        if ptr.is_null() || self.inner.size == 0 {
            return None;
        }
        // SAFETY: libnx mapped `size` bytes for CPU access while the block is
        // alive, and the mutable borrow of `self` keeps the block alive.
        Some(unsafe { core::slice::from_raw_parts_mut(ptr, self.inner.size as usize) })
    }

    /// Flushes the CPU cache for a range of the block.
    ///
    /// Calls `dkMemBlockFlushCpuCache`.
    ///
    /// # Panics
    ///
    /// Panics if the range is outside the block.
    pub fn flush_cpu_cache(&mut self, offset: u32, size: u32) -> Result<()> {
        let end = offset
            .checked_add(size)
            .expect("memory range overflow");
        assert!(end <= self.inner.size, "memory range is outside the block");
        // bounds.
        check(unsafe { sys::dkMemBlockFlushCpuCache(self.inner.raw, offset, size) })
    }

    pub(crate) fn raw(&self) -> sys::DkMemBlock {
        self.inner.raw
    }

    pub(crate) fn flags(&self) -> MemBlockFlags {
        self.inner.flags
    }

    pub(crate) fn keepalive(&self) -> Rc<MemBlockInner> {
        Rc::clone(&self.inner)
    }
}
