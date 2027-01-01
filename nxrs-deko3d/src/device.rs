//! Device, fence, and variable wrappers.

use crate::enums::VarOp;
use crate::error::{Error, Result, check};
use crate::flags::define_flags;
use crate::memory::{MemBlock, MemBlockInner};
use alloc::rc::Rc;
use core::cell::{RefCell, UnsafeCell};
use core::ffi::{CStr, c_char, c_void};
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

/// Receives deko3d errors and warnings. See [`Device::with_debug`].
pub type DebugFn = fn(context: &CStr, error: Option<Error>, message: &CStr);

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
        // SAFETY: `maker` is writable.
        unsafe { sys::deko3d_inline_dkDeviceMakerDefaults(&mut maker) };
        maker.flags = flags.bits();
        // SAFETY: the maker only holds deko3d's defaults.
        unsafe { Self::from_maker(&maker) }
    }

    /// Creates a device that reports errors and warnings to `report`.
    ///
    /// `report` gets the name of the deko3d function, the error, and a
    /// message. The error is `None` for warnings. Without this, deko3d ends
    /// the program when it finds an error.
    pub fn with_debug(flags: DeviceFlags, report: DebugFn) -> Result<Self> {
        unsafe extern "C" fn run(
            user_data: *mut c_void,
            context: *const c_char,
            result: sys::DkResult,
            message: *const c_char,
        ) {
            // SAFETY: `user_data` is the function pointer stored below.
            let report = unsafe { mem::transmute::<*mut c_void, DebugFn>(user_data) };
            let text = |ptr: *const c_char| {
                if ptr.is_null() {
                    c""
                } else {
                    // SAFETY: deko3d passes NUL-terminated strings.
                    unsafe { CStr::from_ptr(ptr) }
                }
            };
            report(text(context), check(result).err(), text(message));
        }
        let mut maker: sys::DkDeviceMaker = unsafe { mem::zeroed() };
        // SAFETY: `maker` is writable.
        unsafe { sys::deko3d_inline_dkDeviceMakerDefaults(&mut maker) };
        maker.flags = flags.bits();
        maker.userData = report as *mut c_void;
        maker.cbDebug = Some(run);
        // SAFETY: `run` matches the callback type and its user data never
        // becomes invalid.
        unsafe { Self::from_maker(&maker) }
    }

    /// Creates a device from a raw maker, for example to set custom memory
    /// callbacks.
    ///
    /// # Safety
    ///
    /// The callbacks in `maker` must follow the deko3d documentation, and
    /// `userData` must stay valid until every object of the device is dropped.
    pub unsafe fn from_maker(maker: &sys::DkDeviceMaker) -> Result<Self> {
        // SAFETY: `maker` is valid for the call.
        let raw = unsafe { sys::dkDeviceCreate(maker) };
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
    // A signaled `DkFence` points into memory that the device owns.
    device: RefCell<Option<Rc<DeviceInner>>>,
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
                device: RefCell::new(None),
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

    /// Returns the pointer to pass to a call that signals this fence.
    pub(crate) fn signal_ptr(&self, device: &Rc<DeviceInner>) -> *mut sys::DkFence {
        *self.inner.device.borrow_mut() = Some(Rc::clone(device));
        self.raw_ptr()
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
    mem: Rc<MemBlockInner>,
}

impl Drop for Variable {
    fn drop(&mut self) {
        self.mem.variables.set(self.mem.variables.get() - 1);
    }
}

impl Variable {
    /// Initializes a variable at `offset` in `mem`.
    ///
    /// Calls `dkVariableInitialize`.
    ///
    /// # Panics
    ///
    /// Panics if `offset` is not a multiple of 4, if the 4 bytes of the
    /// variable do not fit in `mem`, or if the CPU cannot access `mem`.
    pub fn new(mem: &MemBlock, offset: u32) -> Self {
        assert!(offset % 4 == 0, "variable offset must be a multiple of 4");
        assert!(
            offset.checked_add(4).is_some_and(|end| end <= mem.size()),
            "variable is outside the memory block"
        );
        let inner = mem.keepalive();
        assert!(
            !inner.cpu_addr().is_null(),
            "a variable needs memory that the CPU can access"
        );
        inner.variables.set(inner.variables.get() + 1);
        let mut raw: sys::DkVariable = unsafe { mem::zeroed() };
        // SAFETY: `mem` is kept alive by this value and the offset is in
        // bounds.
        unsafe { sys::dkVariableInitialize(&mut raw, mem.raw(), offset) };
        Self { raw, mem: inner }
    }

    /// Reads the variable value.
    pub fn read(&self) -> u32 {
        unsafe { sys::dkVariableRead(&self.raw) }
    }

    /// Signals the variable from the CPU.
    pub fn signal(&self, op: VarOp, value: u32) {
        // SAFETY: the variable is inside a live block that the CPU can access.
        unsafe { sys::dkVariableSignal(&self.raw, op.raw(), value) };
    }

    pub(crate) fn raw(&self) -> &sys::DkVariable {
        &self.raw
    }

    pub(crate) fn keepalive(&self) -> &Rc<MemBlockInner> {
        &self.mem
    }
}
