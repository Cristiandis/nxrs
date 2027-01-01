//! GPU memory block wrapper.

use crate::device::{Device, DeviceInner};
use crate::error::{Error, Result, check};
use crate::flags::define_flags;
use alloc::rc::Rc;
use core::cell::Cell;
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
    /// How many [`Variable`](crate::Variable)s live in this block.
    pub(crate) variables: Cell<u32>,
}

impl MemBlockInner {
    pub(crate) fn cpu_addr(&self) -> *mut u8 {
        // SAFETY: this value owns the block.
        unsafe { sys::dkMemBlockGetCpuAddr(self.raw) }.cast()
    }

    fn gpu_addr(&self) -> u64 {
        // SAFETY: this value owns the block.
        unsafe { sys::dkMemBlockGetGpuAddr(self.raw) }
    }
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
    /// `size` must be a multiple of 4096. Blocks that the CPU can read start
    /// filled with zeros.
    ///
    /// Calls `dkMemBlockMakerDefaults` and `dkMemBlockCreate`.
    pub fn new(device: &Device, size: u32, flags: MemBlockFlags) -> Result<Self> {
        Self::create(device, size, flags, core::ptr::null_mut())
    }

    /// Creates a memory block that uses `storage` instead of allocating.
    ///
    /// The address and length of `storage` must be multiples of 4096, as
    /// `nxrs::pages` provides.
    pub fn with_storage(
        device: &Device,
        storage: &'static mut [u8],
        flags: MemBlockFlags,
    ) -> Result<Self> {
        let align = sys::DK_MEMBLOCK_ALIGNMENT as usize;
        if storage.as_ptr() as usize % align != 0 {
            return Err(Error::MisalignedData);
        }
        let size = u32::try_from(storage.len()).map_err(|_| Error::BadInput)?;
        Self::create(device, size, flags, storage.as_mut_ptr())
    }

    fn create(
        device: &Device,
        size: u32,
        mut flags: MemBlockFlags,
        storage: *mut u8,
    ) -> Result<Self> {
        if size == 0 || size % sys::DK_MEMBLOCK_ALIGNMENT != 0 {
            return Err(Error::MisalignedSize);
        }
        if flags.bits() & sys::DkMemBlockFlags_CpuAccessMask != 0 {
            // `cpu_slice` must never expose uninitialized memory.
            flags |= MemBlockFlags::ZERO_FILL_INIT;
        }
        let mut maker: sys::DkMemBlockMaker = unsafe { mem::zeroed() };
        unsafe { sys::deko3d_inline_dkMemBlockMakerDefaults(&mut maker, device.raw(), size) };
        maker.flags = flags.bits();
        maker.storage = storage.cast();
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
                variables: Cell::new(0),
            }),
        })
    }

    /// Returns the block size in bytes.
    pub fn size(&self) -> u32 {
        self.inner.size
    }

    /// Returns the GPU address of the block.
    pub fn gpu_addr(&self) -> u64 {
        self.inner.gpu_addr()
    }

    /// Returns part of the block for use in GPU commands.
    ///
    /// # Panics
    ///
    /// Panics if the range is outside the block.
    pub fn slice(&self, offset: u32, size: u32) -> BufferSlice {
        let end = offset.checked_add(size).expect("memory range overflow");
        assert!(end <= self.inner.size, "memory range is outside the block");
        BufferSlice {
            mem: self.keepalive(),
            addr: self.gpu_addr() + u64::from(offset),
            size,
        }
    }

    /// Returns the whole block for use in GPU commands.
    pub fn as_slice(&self) -> BufferSlice {
        self.slice(0, self.inner.size)
    }

    /// Returns the bytes of the block.
    ///
    /// Returns `None` when the CPU cannot access the block, or while a
    /// [`Variable`](crate::Variable) lives in it.
    ///
    /// The GPU does not take part in Rust's borrow rules. Use a
    /// [`Fence`](crate::Fence) to make sure that it is not writing to the
    /// bytes you read, or reading the bytes you write. Otherwise the values
    /// can be old or mixed.
    pub fn cpu_slice(&mut self) -> Option<&mut [u8]> {
        let ptr = self.inner.cpu_addr();
        if ptr.is_null() || self.inner.variables.get() > 0 {
            return None;
        }
        // SAFETY: deko3d mapped `size` bytes, which `create` zero-filled. The
        // borrow of `self` keeps them alive, and no `Variable` can be made
        // while it lasts.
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
        let end = offset.checked_add(size).expect("memory range overflow");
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

/// Part of a [`MemBlock`] that GPU commands can use.
///
/// It keeps the block alive. Create one with [`MemBlock::slice`].
#[derive(Clone)]
pub struct BufferSlice {
    mem: Rc<MemBlockInner>,
    addr: u64,
    size: u32,
}

impl BufferSlice {
    /// Returns the GPU address of the first byte.
    pub fn gpu_addr(&self) -> u64 {
        self.addr
    }

    /// Returns the size in bytes.
    pub fn size(&self) -> u32 {
        self.size
    }

    /// Returns part of this slice.
    ///
    /// # Panics
    ///
    /// Panics if the range is outside this slice.
    pub fn slice(&self, offset: u32, size: u32) -> Self {
        let end = offset.checked_add(size).expect("memory range overflow");
        assert!(end <= self.size, "memory range is outside the slice");
        Self {
            mem: Rc::clone(&self.mem),
            addr: self.addr + u64::from(offset),
            size,
        }
    }

    pub(crate) fn keepalive(&self) -> &Rc<MemBlockInner> {
        &self.mem
    }

    pub(crate) fn extents(&self) -> sys::DkBufExtents {
        sys::DkBufExtents {
            addr: self.addr,
            size: self.size,
        }
    }

    /// Checks the address and size before a command uses this slice.
    #[track_caller]
    pub(crate) fn require(&self, align: u32, min_size: u32) {
        assert!(
            self.addr % u64::from(align) == 0,
            "the buffer must be aligned to {align} bytes"
        );
        assert!(
            self.size >= min_size,
            "the buffer needs at least {min_size} bytes"
        );
    }
}
