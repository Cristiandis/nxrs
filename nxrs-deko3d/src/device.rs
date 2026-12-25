//! Device, fence, and variable wrappers.

use crate::error::{check, Error, Result};
use crate::flags::define_flags;
use crate::memory::{MemBlock, MemBlockInner};
use alloc::rc::Rc;
use core::cell::UnsafeCell;
use core::mem;
use deko3d_sys as sys;

define_flags! {
    /// Flags for [`Device::with_flags`].
    pub struct DeviceFlags {
        /// Depth range is 0.0 to 1.0 (the default).
        DEPTH_ZERO_TO_ONE = sys::DkDeviceFlags_DepthZeroToOne;
        /// Depth range is -1.0 to 1.0.
        DEPTH_MINUS_ONE_TO_ONE = sys::DkDeviceFlags_DepthMinusOneToOne;
        /// Origin is the upper left corner (the default).
        ORIGIN_UPPER_LEFT = sys::DkDeviceFlags_OriginUpperLeft;
        /// Origin is the lower left corner.
        ORIGIN_LOWER_LEFT = sys::DkDeviceFlags_OriginLowerLeft;
    }
}

pub(crate) struct DeviceInner {
    raw: sys::DkDevice,
}

impl Drop for DeviceInner {
    fn drop(&mut self) {
        // SAFETY: this value owns the device handle and all child objects keep
        // it alive until their own destruction.
        unsafe { sys::dkDeviceDestroy(self.raw) };
    }
}

/// The root deko3d device object.
///
/// Child objects keep the device alive after this handle is dropped.
pub struct Device {
    inner: Rc<DeviceInner>,
}

impl Device {
    /// Creates a device with the default flags.
    ///
    /// Calls `dkDeviceMakerDefaults` and `dkDeviceCreate`.
    pub fn new() -> Result<Self> {
        Self::with_flags(DeviceFlags::DEPTH_ZERO_TO_ONE | DeviceFlags::ORIGIN_UPPER_LEFT)
    }

    /// Creates a device with the given flags.
    ///
    /// Calls `dkDeviceMakerDefaults` and `dkDeviceCreate`.
    pub fn with_flags(flags: DeviceFlags) -> Result<Self> {
        let mut maker: sys::DkDeviceMaker = unsafe { mem::zeroed() };
        unsafe { sys::deko3d_inline_dkDeviceMakerDefaults(&mut maker) };
        maker.flags = flags.bits();
        // SAFETY: `maker` is valid for the call.
        let raw = unsafe { sys::dkDeviceCreate(&maker) };
        if raw.is_null() {
            return Err(Error::CreationFailed);
        }
        Ok(Self {
            inner: Rc::new(DeviceInner { raw }),
        })
    }

    /// Returns the current GPU timestamp.
    ///
    /// Calls `dkDeviceGetCurrentTimestamp`.
    pub fn current_timestamp(&self) -> u64 {
        unsafe { sys::dkDeviceGetCurrentTimestamp(self.raw()) }
    }

    /// Returns the current GPU timestamp in nanoseconds.
    ///
    /// Calls `dkDeviceGetCurrentTimestampInNs`.
    pub fn current_timestamp_ns(&self) -> u64 {
        unsafe { sys::dkDeviceGetCurrentTimestampInNs(self.raw()) }
    }

    /// Converts a GPU timestamp to nanoseconds.
    pub fn timestamp_to_ns(timestamp: u64) -> u64 {
        unsafe { sys::deko3d_inline_dkTimestampToNs(timestamp) }
    }

    /// Converts nanoseconds to a GPU timestamp.
    pub fn ns_to_timestamp(ns: u64) -> u64 {
        unsafe { sys::deko3d_inline_dkNsToTimestamp(ns) }
    }

    pub(crate) fn raw(&self) -> sys::DkDevice {
        self.inner.raw
    }

    pub(crate) fn keepalive(&self) -> Rc<DeviceInner> {
        Rc::clone(&self.inner)
    }
}

struct FenceInner {
    raw: UnsafeCell<sys::DkFence>,
}

/// A GPU synchronization fence.
///
/// deko3d stores the address of a `DkFence` in command buffer control
/// commands. This type keeps the `DkFence` at a stable heap address. Clones
/// share the same `DkFence`, so command buffers can keep it alive after the
/// caller drops its handle.
pub struct Fence {
    inner: Rc<FenceInner>,
}

impl Fence {
    /// Creates a zero initialized fence.
    pub fn new() -> Self {
        let raw = unsafe { mem::zeroed() };
        Self {
            inner: Rc::new(FenceInner {
                raw: UnsafeCell::new(raw),
            }),
        }
    }

    /// Waits for the fence to be signaled.
    ///
    /// `timeout_ns` is a timeout in nanoseconds, or -1 to wait forever.
    /// Calls `dkFenceWait`.
    pub fn wait(&self, timeout_ns: i64) -> Result<()> {
        // SAFETY: the `DkFence` is at a stable heap address and lives while
        // this handle exists.
        check(unsafe { sys::dkFenceWait(self.raw_ptr(), timeout_ns) })
    }

    pub(crate) fn raw_ptr(&self) -> *mut sys::DkFence {
        self.inner.raw.get()
    }
}

impl Clone for Fence {
    fn clone(&self) -> Self {
        Self {
            inner: Rc::clone(&self.inner),
        }
    }
}

impl Default for Fence {
    fn default() -> Self {
        Self::new()
    }
}

/// A GPU synchronization variable stored in a memory block.
pub struct Variable {
    raw: sys::DkVariable,
    _mem: Rc<MemBlockInner>,
}

impl Variable {
    /// Initializes a variable at `offset` in `mem`.
    ///
    /// Calls `dkVariableInitialize`.
    ///
    /// # Panics
    ///
    /// Panics if `offset` is outside `mem`.
    pub fn new(mem: &MemBlock, offset: u32) -> Self {
        assert!(
            (offset as u64) < mem.size() as u64,
            "variable offset is outside the memory block"
        );
        let mut raw: sys::DkVariable = unsafe { mem::zeroed() };
        // SAFETY: `mem` is kept alive by this value and the offset is in
        // bounds.
        unsafe { sys::dkVariableInitialize(&mut raw, mem.raw(), offset) };
        Self {
            raw,
            _mem: mem.keepalive(),
        }
    }

    /// Reads the variable value.
    pub fn read(&self) -> u32 {
        unsafe { sys::dkVariableRead(&self.raw) }
    }

    /// Signals the variable from the CPU.
    pub fn signal(&self, op: sys::DkVarOp, value: u32) {
        unsafe { sys::dkVariableSignal(&self.raw, op, value) };
    }

    pub(crate) fn raw(&self) -> &sys::DkVariable {
        &self.raw
    }
}
