//! JIT memory wrapper from `switch/kernel/jit.h`.
//!
//! [`Jit`] owns a JIT allocation and closes it in `Drop`. Rust code is written
//! through [`Jit::as_writable`] and made executable with
//! [`Jit::as_executable`]. Calling the code needs an `unsafe` cast from the
//! returned address to a function pointer.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::jit::Jit;
//!
//! let mut jit = Jit::new(0x1000)?;
//! jit.as_writable()?[0] = 0xC0;
//! let _addr = jit.as_executable()?;
//! # Ok::<(), nxrs::Error>(())
//! ```

use core::mem;
use nxrs_sys as sys;

/// A JIT memory allocation.
pub struct Jit {
    raw: sys::Jit,
}

impl Jit {
    /// Allocates `size` zeroed bytes of JIT memory.
    pub fn new(size: usize) -> crate::Result<Self> {
        let mut raw: sys::Jit = unsafe { mem::zeroed() };
        let res = unsafe { sys::jitCreate(&mut raw, size) };
        crate::result::check(res)?;
        let mut jit = Self { raw };
        // libnx does not clear the memory, and safe code must not read bytes
        // that were never written.
        let (address, size) = jit.writable_address()?;
        // SAFETY: the memory is writable for `size` bytes.
        unsafe { address.write_bytes(0, size) };
        Ok(jit)
    }

    /// Returns the allocation size in bytes.
    pub fn size(&self) -> usize {
        self.raw.size
    }

    /// Makes the allocation writable and returns a slice over it.
    ///
    /// Calls `jitTransitionToWritable` when the memory is executable,
    /// then libnx's `jitGetRwAddr`.
    pub fn as_writable(&mut self) -> crate::Result<&mut [u8]> {
        let (address, size) = self.writable_address()?;
        // SAFETY: `new` initialized all `size` bytes, and the slice borrows
        // this value, so the memory stays writable while it is in use.
        Ok(unsafe { core::slice::from_raw_parts_mut(address, size) })
    }

    fn writable_address(&mut self) -> crate::Result<(*mut u8, usize)> {
        if self.raw.is_executable {
            let res = unsafe { sys::jitTransitionToWritable(&mut self.raw) };
            crate::result::check(res)?;
        }
        let ptr = unsafe { sys::nxrs_inline_jitGetRwAddr(&mut self.raw) } as *mut u8;
        Ok((ptr, self.raw.size))
    }

    /// Makes the allocation executable and returns its address.
    ///
    /// Calls `jitTransitionToExecutable` when the memory is writable,
    /// then libnx's `jitGetRxAddr`.
    pub fn as_executable(&mut self) -> crate::Result<usize> {
        if !self.raw.is_executable {
            let res = unsafe { sys::jitTransitionToExecutable(&mut self.raw) };
            crate::result::check(res)?;
        }
        let addr = unsafe { sys::nxrs_inline_jitGetRxAddr(&mut self.raw) } as usize;
        Ok(addr)
    }
}

impl Drop for Jit {
    fn drop(&mut self) {
        // SAFETY: this value owns the allocation from `jitCreate`.
        let _ = unsafe { sys::jitClose(&mut self.raw) };
    }
}
