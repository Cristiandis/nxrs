//! Transfer memory: memory that this process lends to another one.
//!
//! Many services take a [`TransferMemory`] handle to use as working memory.
//! For memory that the kernel owns, see [`crate::shmem`].
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::tmem::{Permission, TransferMemory};
//!
//! let work = TransferMemory::new(0x10000, Permission::None)?;
//! let handle = work.handle(); // Pass this to the service.
//! # let _ = handle;
//! # Ok::<(), nxrs::Error>(())
//! ```

use core::mem;
use core::ptr::NonNull;
use nxrs_sys as sys;

/// How a process may access a piece of memory.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Permission {
    /// No access.
    None,
    /// Read only.
    Read,
    /// Read and write.
    ReadWrite,
}

impl Permission {
    pub(crate) fn raw(self) -> sys::Permission {
        match self {
            Permission::None => sys::Permission_Perm_None,
            Permission::Read => sys::Permission_Perm_R,
            Permission::ReadWrite => sys::Permission_Perm_Rw,
        }
    }

    /// Returns whether memory with this permission can be read.
    pub(crate) fn can_read(self) -> bool {
        self != Permission::None
    }
}

/// Copies bytes out of memory that another process may be writing.
///
/// # Safety
///
/// `base` must be readable for `size` bytes.
pub(crate) unsafe fn read_shared(base: NonNull<u8>, size: usize, offset: usize, out: &mut [u8]) {
    let end = offset
        .checked_add(out.len())
        .expect("memory range overflow");
    assert!(end <= size, "memory range is outside the mapping");
    for (i, byte) in out.iter_mut().enumerate() {
        // SAFETY: `offset + i` is less than `size`. Volatile access is used
        // because the other process can change the memory at any time.
        *byte = unsafe { base.add(offset + i).read_volatile() };
    }
}

/// Copies bytes into memory that another process may be reading.
///
/// # Safety
///
/// `base` must be writable for `size` bytes.
pub(crate) unsafe fn write_shared(base: NonNull<u8>, size: usize, offset: usize, data: &[u8]) {
    let end = offset
        .checked_add(data.len())
        .expect("memory range overflow");
    assert!(end <= size, "memory range is outside the mapping");
    for (i, byte) in data.iter().enumerate() {
        // SAFETY: `offset + i` is less than `size`.
        unsafe { base.add(offset + i).write_volatile(*byte) };
    }
}

/// Closes transfer memory and frees its storage if the kernel has returned it.
///
/// # Safety
///
/// `raw` must be a transfer memory object that libnx created, and nothing may
/// use it or its storage afterwards.
pub(crate) unsafe fn close(raw: &mut sys::TransferMemory) {
    // SAFETY: closing the handle first lets the kernel unlock the pages once no
    // other process uses them.
    unsafe { sys::tmemCloseHandle(raw) };
    if !raw.src_addr.is_null() && is_borrowed(raw.src_addr as u64, raw.size as u64) {
        raw.src_addr = core::ptr::null_mut();
    }
    // SAFETY: the storage is either unlocked or no longer recorded in `raw`.
    unsafe { sys::tmemClose(raw) };
}

/// Returns whether the kernel still marks any page of the range as lent out.
fn is_borrowed(start: u64, size: u64) -> bool {
    let end = start + size;
    let mut address = start;
    while address < end {
        // SAFETY: zero is a valid value for this plain struct.
        let mut info: sys::MemoryInfo = unsafe { mem::zeroed() };
        let mut page_info = 0u32;
        // SAFETY: both output pointers are writable.
        let res = unsafe { sys::svcQueryMemory(&mut info, &mut page_info, address) };
        if res != 0 || info.size == 0 || info.attr & sys::MemoryAttribute_MemAttr_IsBorrowed != 0 {
            return true;
        }
        address = info.addr + info.size;
    }
    false
}

/// Transfer memory with storage that libnx allocates.
///
/// Dropping it closes the handle and frees the storage. If another process
/// still holds the memory at that point, the storage is leaked instead, because
/// the allocator must not reuse memory that someone else can write.
pub struct TransferMemory {
    raw: sys::TransferMemory,
    permission: Permission,
}

impl TransferMemory {
    /// Allocates `size` zeroed bytes and creates transfer memory from them.
    ///
    /// `permission` is the access this process keeps while the memory is lent
    /// out. Calls `tmemCreate`.
    ///
    /// # Panics
    ///
    /// Panics if `size` is zero or not a multiple of 4096.
    pub fn new(size: usize, permission: Permission) -> crate::Result<Self> {
        assert!(
            size != 0 && size % crate::pages::PAGE_SIZE == 0,
            "transfer memory size must be a multiple of 4096"
        );
        // SAFETY: zero is a valid value for this plain struct.
        let mut raw: sys::TransferMemory = unsafe { mem::zeroed() };
        // SAFETY: `raw` is writable and libnx allocates the storage.
        crate::result::check(unsafe { sys::tmemCreate(&mut raw, size, permission.raw()) })?;
        Ok(Self { raw, permission })
    }

    pub(crate) fn raw_mut(&mut self) -> &mut sys::TransferMemory {
        &mut self.raw
    }

    /// Returns the kernel handle to send to a service.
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
    /// Panics if the range is outside the memory, or if this process has no
    /// read access.
    pub fn read(&self, offset: usize, out: &mut [u8]) {
        assert!(
            self.permission.can_read(),
            "the transfer memory cannot be read"
        );
        let base = NonNull::new(self.raw.src_addr.cast()).expect("transfer memory has no storage");
        // SAFETY: the storage is `size` bytes long and readable.
        unsafe { read_shared(base, self.raw.size, offset, out) };
    }

    /// Copies `data` to `offset`.
    ///
    /// # Panics
    ///
    /// Panics if the range is outside the memory, or if this process has no
    /// write access.
    pub fn write(&mut self, offset: usize, data: &[u8]) {
        assert!(
            self.permission == Permission::ReadWrite,
            "the transfer memory cannot be written"
        );
        let base = NonNull::new(self.raw.src_addr.cast()).expect("transfer memory has no storage");
        // SAFETY: the storage is `size` bytes long and writable.
        unsafe { write_shared(base, self.raw.size, offset, data) };
    }

    /// Waits until the other process gives the memory back with at least
    /// `permission`.
    ///
    /// This closes the handle first, because the kernel only returns the memory
    /// when every handle is closed. [`handle`](Self::handle) returns 0
    /// afterwards. It waits forever if the other process never closes its copy.
    ///
    /// Calls `tmemCloseHandle` and `tmemWaitForPermission`.
    pub fn wait_for_permission(&mut self, permission: Permission) -> crate::Result<()> {
        // SAFETY: this value owns the handle.
        crate::result::check(unsafe { sys::tmemCloseHandle(&mut self.raw) })?;
        // SAFETY: `raw` is a live transfer memory object.
        crate::result::check(unsafe { sys::tmemWaitForPermission(&mut self.raw, permission.raw()) })
    }
}

impl Drop for TransferMemory {
    fn drop(&mut self) {
        // SAFETY: this value owns the object and its storage.
        unsafe { close(&mut self.raw) };
    }
}
