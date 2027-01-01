//! Loading code, with separate permissions for each part of it.
//!
//! This is for programs that load other programs, such as an ELF loader. To
//! generate code while the program runs, use [`crate::jit`], which is simpler
//! but makes the whole block executable.
//!
//! 1. Create a [`CodeBuffer`], write the program into it, and apply relocations
//!    for [`CodeBuffer::address`].
//! 2. Call [`CodeBuffer::map`]. The code appears at that address, and the
//!    buffer can no longer be changed.
//! 3. Set the permissions of each part of the [`CodeMemory`]. Parts without
//!    permissions cannot be used at all.
//!
//! It only works when the program may use the system calls for it, which
//! depends on how it was started.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::code_memory::CodeBuffer;
//!
//! # let (text, data): (&[u8], &[u8]) = (&[], &[]);
//! let mut buffer = CodeBuffer::new(0x3000)?;
//! buffer.bytes_mut()[..text.len()].copy_from_slice(text);
//! buffer.bytes_mut()[0x2000..][..data.len()].copy_from_slice(data);
//!
//! let mut code = buffer.map()?;
//! // SAFETY: `text` is valid code for this console.
//! unsafe { code.make_executable(0, 0x2000)? };
//! code.make_writable(0x2000, 0x1000)?;
//! let entry = code.address();
//! # let _ = entry;
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::pages::{PAGE_SIZE, PageBuf};
use crate::virtmem::{AddressSpace, Reservation};
use core::mem::ManuallyDrop;
use nxrs_sys as sys;

/// Code that is not mapped yet and can still be changed.
pub struct CodeBuffer {
    pages: PageBuf,
    address: usize,
    // Keeps the address free until the code is unmapped.
    _reservation: Reservation,
}

impl CodeBuffer {
    /// Allocates at least `size` zeroed bytes, rounded up to whole pages, and
    /// picks the address where the code will appear.
    ///
    /// Returns an error if the program may not create executable memory.
    ///
    /// # Panics
    ///
    /// Panics if `size` is 0.
    pub fn new(size: usize) -> crate::Result<Self> {
        // SetProcessMemoryPermission, MapProcessCodeMemory and
        // UnmapProcessCodeMemory. Calling one that is not allowed would crash.
        let allowed = [0x73, 0x77, 0x78]
            .into_iter()
            .all(crate::env::is_syscall_hinted);
        if !allowed || crate::env::own_process_handle() == 0 {
            return Err(crate::Error::JIT_UNAVAILABLE);
        }
        let pages = PageBuf::new(size);
        let space = AddressSpace::lock();
        let found = space
            .find_code_memory(pages.len(), PAGE_SIZE)
            .and_then(|address| Some((address, space.reserve(address, pages.len())?)));
        drop(space);
        let (address, reservation) = found.ok_or(crate::Error::OUT_OF_MEMORY)?;
        Ok(Self {
            pages,
            address,
            _reservation: reservation,
        })
    }

    /// Returns the address where the first byte will be after
    /// [`map`](Self::map).
    pub fn address(&self) -> usize {
        self.address
    }

    /// Returns the bytes.
    pub fn bytes(&self) -> &[u8] {
        &self.pages
    }

    /// Returns the bytes for writing.
    pub fn bytes_mut(&mut self) -> &mut [u8] {
        &mut self.pages
    }

    /// Maps the code at [`address`](Self::address), without any permissions.
    ///
    /// Calls `svcMapProcessCodeMemory`.
    pub fn map(mut self) -> crate::Result<CodeMemory> {
        let source = self.pages.as_mut_ptr();
        let size = self.pages.len();
        // SAFETY: the pages are owned by `self`. The destination is reserved
        // and free, and the kernel checks both ranges.
        let res = unsafe {
            // Instructions are read from memory, not from the data cache.
            sys::armDCacheFlush(source.cast(), size);
            sys::svcMapProcessCodeMemory(
                crate::env::own_process_handle(),
                self.address as u64,
                source as u64,
                size as u64,
            )
        };
        crate::result::check(res)?;
        Ok(CodeMemory {
            source: source as usize,
            size,
            buffer: ManuallyDrop::new(self),
        })
    }
}

/// Mapped code. Dropping it unmaps the code and frees its memory.
pub struct CodeMemory {
    // The kernel locks these pages while the code is mapped, so nothing may
    // touch them before they are unmapped.
    buffer: ManuallyDrop<CodeBuffer>,
    source: usize,
    size: usize,
}

impl CodeMemory {
    /// Returns the address of the first byte.
    pub fn address(&self) -> usize {
        self.buffer.address
    }

    /// Returns the size in bytes.
    pub fn size(&self) -> usize {
        self.size
    }

    /// Makes a part readable and executable.
    ///
    /// `offset` and `size` are in bytes from the start of the code. Calls
    /// `svcSetProcessMemoryPermission`, `armDCacheFlush` and
    /// `armICacheInvalidate`.
    ///
    /// # Safety
    ///
    /// The part must hold valid code. Nothing may run or use it after this
    /// value is dropped or after the part gets other permissions.
    ///
    /// # Panics
    ///
    /// Panics if the part is empty, outside the code, or not whole pages.
    pub unsafe fn make_executable(&mut self, offset: usize, size: usize) -> crate::Result<()> {
        self.set_permission(offset, size, sys::Permission_Perm_Rx)?;
        // SAFETY: the range was checked above and is readable now.
        unsafe {
            let start = (self.address() + offset) as *mut core::ffi::c_void;
            sys::armDCacheFlush(start, size);
            sys::armICacheInvalidate(start, size);
        }
        Ok(())
    }

    /// Makes a part read-only, for constants.
    ///
    /// Calls `svcSetProcessMemoryPermission`.
    ///
    /// # Panics
    ///
    /// Panics if the part is empty, outside the code, or not whole pages.
    pub fn make_read_only(&mut self, offset: usize, size: usize) -> crate::Result<()> {
        self.set_permission(offset, size, sys::Permission_Perm_R)
    }

    /// Makes a part readable and writable, for variables.
    ///
    /// Do this last: the system may refuse to change the part again. Calls
    /// `svcSetProcessMemoryPermission`.
    ///
    /// # Panics
    ///
    /// Panics if the part is empty, outside the code, or not whole pages.
    pub fn make_writable(&mut self, offset: usize, size: usize) -> crate::Result<()> {
        self.set_permission(offset, size, sys::Permission_Perm_Rw)
    }

    fn set_permission(
        &mut self,
        offset: usize,
        size: usize,
        permission: sys::Permission,
    ) -> crate::Result<()> {
        check_part(self.size, offset, size);
        // SAFETY: the range is inside the mapping that this value owns.
        crate::result::check(unsafe {
            sys::svcSetProcessMemoryPermission(
                crate::env::own_process_handle(),
                (self.address() + offset) as u64,
                size as u64,
                permission,
            )
        })
    }

    /// Unmaps everything. Each part with its own permissions is unmapped by
    /// itself, because not every kernel version accepts a mixed range.
    fn unmap(&mut self) -> crate::Result<()> {
        let start = self.address() as u64;
        let end = start + self.size as u64;
        let mut address = start;
        while address < end {
            let part_end = crate::svc::query_memory(address)?.end().min(end);
            if part_end <= address {
                return Err(crate::Error::OUT_OF_MEMORY);
            }
            // SAFETY: the range belongs to the mapping, and the caller of
            // `make_executable` promised that nothing uses it any more.
            crate::result::check(unsafe {
                sys::svcUnmapProcessCodeMemory(
                    crate::env::own_process_handle(),
                    address,
                    self.source as u64 + (address - start),
                    part_end - address,
                )
            })?;
            address = part_end;
        }
        Ok(())
    }
}

fn check_part(total: usize, offset: usize, size: usize) {
    assert!(
        size != 0 && offset.is_multiple_of(PAGE_SIZE) && size.is_multiple_of(PAGE_SIZE),
        "the part must consist of whole pages"
    );
    assert!(
        offset.checked_add(size).is_some_and(|end| end <= total),
        "the part is outside the code"
    );
}

impl Drop for CodeMemory {
    fn drop(&mut self) {
        // If unmapping fails, the kernel still uses the pages and the address,
        // so neither may be given back.
        if self.unmap().is_ok() {
            // SAFETY: this is the only place that drops the buffer.
            unsafe { ManuallyDrop::drop(&mut self.buffer) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::check_part;

    #[test]
    fn valid_parts() {
        check_part(0x3000, 0, 0x3000);
        check_part(0x3000, 0x2000, 0x1000);
    }

    #[test]
    #[should_panic(expected = "outside the code")]
    fn part_outside() {
        check_part(0x3000, 0x2000, 0x2000);
    }

    #[test]
    #[should_panic(expected = "outside the code")]
    fn part_overflow() {
        check_part(0x3000, 0usize.wrapping_sub(0x1000), 0x1000);
    }

    #[test]
    #[should_panic(expected = "whole pages")]
    fn part_of_a_page() {
        check_part(0x3000, 0, 0x800);
    }
}
