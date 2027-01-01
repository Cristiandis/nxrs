//! Shared memory: kernel-owned memory that two processes can map.
//!
//! Creating it needs extra privileges, so applications usually only map shared
//! memory that a service gives them. To lend out your own memory, see
//! [`crate::tmem`].
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::shmem::SharedMemory;
//! use nxrs::tmem::Permission;
//!
//! let mut mem = SharedMemory::new(0x1000, Permission::ReadWrite, Permission::Read)?;
//! mem.map()?;
//! mem.write(0, b"hello");
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::tmem::{Permission, read_shared, write_shared};
use core::mem;
use core::ptr::NonNull;
use nxrs_sys as sys;

/// A shared memory object.
///
/// Dropping it unmaps the memory and closes the handle.
pub struct SharedMemory {
    raw: sys::SharedMemory,
    permission: Permission,
}

impl SharedMemory {
    /// Creates shared memory of `size` bytes.
    ///
    /// `local` is the access of this process and `remote` the access of the
    /// other one. This is a privileged call that applications cannot use.
    /// Calls `shmemCreate`.
    pub fn new(size: usize, local: Permission, remote: Permission) -> crate::Result<Self> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut raw: sys::SharedMemory = unsafe { mem::zeroed() };
        // SAFETY: `raw` is writable.
        crate::result::check(unsafe {
            sys::shmemCreate(&mut raw, size, local.raw(), remote.raw())
        })?;
        Ok(Self {
            raw,
            permission: local,
        })
    }

    /// Takes over a shared memory handle from a service.
    ///
    /// Calls `shmemLoadRemote`.
    ///
    /// # Safety
    ///
    /// `handle` must be a shared memory handle that nothing else closes, and
    /// `size` must be its size.
    pub unsafe fn from_handle(handle: sys::Handle, size: usize, permission: Permission) -> Self {
        // SAFETY: zero is a valid value for this plain struct.
        let mut raw: sys::SharedMemory = unsafe { mem::zeroed() };
        // SAFETY: `raw` is writable; the caller guarantees the handle.
        unsafe { sys::shmemLoadRemote(&mut raw, handle, size, permission.raw()) };
        Self { raw, permission }
    }

    /// Maps the memory into this process. Does nothing if it is mapped.
    ///
    /// Calls `shmemMap`.
    pub fn map(&mut self) -> crate::Result<()> {
        if !self.raw.map_addr.is_null() {
            return Ok(());
        }
        // SAFETY: `raw` is a live shared memory object.
        crate::result::check(unsafe { sys::shmemMap(&mut self.raw) })
    }

    /// Unmaps the memory. Does nothing if it is not mapped.
    ///
    /// Calls `shmemUnmap`.
    pub fn unmap(&mut self) -> crate::Result<()> {
        if self.raw.map_addr.is_null() {
            return Ok(());
        }
        // SAFETY: the memory is mapped, and no reference to it is ever given
        // out.
        crate::result::check(unsafe { sys::shmemUnmap(&mut self.raw) })
    }

    /// Returns the kernel handle to send to another process.
    ///
    /// The handle is closed when this value is dropped.
    pub fn handle(&self) -> sys::Handle {
        self.raw.handle
    }

    /// Returns the size in bytes.
    pub fn size(&self) -> usize {
        self.raw.size
    }

    /// Copies bytes at `offset` into `out`.
    ///
    /// # Panics
    ///
    /// Panics if the memory is not mapped or cannot be read, or if the range
    /// is outside it.
    pub fn read(&self, offset: usize, out: &mut [u8]) {
        assert!(
            self.permission.can_read(),
            "the shared memory cannot be read"
        );
        let base = NonNull::new(self.raw.map_addr.cast()).expect("shared memory is not mapped");
        // SAFETY: the mapping is `size` bytes long and readable.
        unsafe { read_shared(base, self.raw.size, offset, out) };
    }

    /// Copies `data` to `offset`.
    ///
    /// # Panics
    ///
    /// Panics if the memory is not mapped or cannot be written, or if the
    /// range is outside it.
    pub fn write(&mut self, offset: usize, data: &[u8]) {
        assert!(
            self.permission == Permission::ReadWrite,
            "the shared memory cannot be written"
        );
        let base = NonNull::new(self.raw.map_addr.cast()).expect("shared memory is not mapped");
        // SAFETY: the mapping is `size` bytes long and writable.
        unsafe { write_shared(base, self.raw.size, offset, data) };
    }
}

impl Drop for SharedMemory {
    fn drop(&mut self) {
        // SAFETY: this value owns the object.
        unsafe { sys::shmemClose(&mut self.raw) };
    }
}
