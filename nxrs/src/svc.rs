//! Small kernel syscall wrappers from `switch/kernel/svc.h`.
//!
//! These helpers cover sleeping, debug output, memory queries, `svcGetInfo` and
//! ending the process. No service guard is needed.

use nxrs_sys as sys;

/// Sleeps for `ns` nanoseconds on the calling thread.
///
/// Calls `svcSleepThread`. Values larger than `i64::MAX` are clamped.
pub fn sleep(ns: u64) {
    let ns = ns.min(i64::MAX as u64) as sys::s64;
    unsafe { sys::svcSleepThread(ns) }
}

/// Writes `text` to the debug output.
///
/// Calls `svcOutputDebugString`. The text is used only for the duration
/// of the call.
pub fn debug_output(text: &str) -> crate::Result<()> {
    let len = text.len().min(u64::MAX as usize) as u64;
    let res = unsafe { sys::svcOutputDebugString(text.as_ptr().cast(), len) };
    crate::result::check(res)
}

/// Reads kernel information for `id0`, `handle`, and `id1`.
///
/// Calls `svcGetInfo`. Pass `handle` 0 when the info id does not use a
/// handle. Returns the value written by the kernel.
pub fn get_info(id0: u32, handle: u32, id1: u64) -> crate::Result<u64> {
    let mut out = 0u64;
    let res = unsafe { sys::svcGetInfo(&mut out, id0, handle, id1) };
    crate::result::check(res)?;
    Ok(out)
}

/// A range of memory with the same properties. See [`query_memory`].
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct MemoryRegion {
    /// Where the range starts.
    pub address: u64,
    /// The size of the range in bytes.
    pub size: u64,
    /// What the memory is used for. Compare it with the `MemoryType_*`
    /// constants in `nxrs_sys`.
    pub kind: sys::MemoryType,
    /// A combination of the `MemoryAttribute_*` flags in `nxrs_sys`.
    pub attributes: sys::MemoryAttribute,
    /// Whether this process can read the memory.
    pub readable: bool,
    /// Whether this process can write the memory.
    pub writable: bool,
    /// Whether this process can run code from the memory.
    pub executable: bool,
}

impl MemoryRegion {
    fn from_raw(info: &sys::MemoryInfo) -> Self {
        Self {
            address: info.addr,
            size: info.size,
            // The other bits say what the kernel allows for this type.
            kind: info.type_ & sys::MemoryState_MemState_Type,
            attributes: info.attr,
            readable: info.perm & sys::Permission_Perm_R != 0,
            writable: info.perm & sys::Permission_Perm_W != 0,
            executable: info.perm & sys::Permission_Perm_X != 0,
        }
    }

    /// Returns the address after the last byte.
    pub fn end(&self) -> u64 {
        self.address.saturating_add(self.size)
    }

    /// Returns whether there is memory at these addresses.
    pub fn is_mapped(&self) -> bool {
        self.kind != sys::MemoryType_MemType_Unmapped
    }

    /// Returns whether the memory is lent to another process or mapping.
    pub fn is_borrowed(&self) -> bool {
        self.attributes & sys::MemoryAttribute_MemAttr_IsBorrowed != 0
    }
}

/// Returns the memory range that contains `address`.
///
/// `address` can be any number, also one without memory. To list all memory,
/// start at 0 and continue at [`MemoryRegion::end`] until it is no longer
/// larger than the address you asked for.
///
/// Calls `svcQueryMemory`.
pub fn query_memory(address: u64) -> crate::Result<MemoryRegion> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut info: sys::MemoryInfo = unsafe { core::mem::zeroed() };
    let mut page_info = 0u32;
    // SAFETY: both outputs are writable, and the kernel accepts any address.
    crate::result::check(unsafe { sys::svcQueryMemory(&mut info, &mut page_info, address) })?;
    Ok(MemoryRegion::from_raw(&info))
}

/// Ends the whole process at once.
///
/// Nothing is cleaned up: no value is dropped, files are not flushed, and no
/// exit handler runs. Programs started from the Homebrew Menu normally end by
/// returning from `main`, which goes back to the menu.
///
/// Calls `svcExitProcess`.
pub fn exit_process() -> ! {
    // SAFETY: the call has no requirements and never returns.
    unsafe { sys::svcExitProcess() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_region_from_kernel_info() {
        // SAFETY: zero is a valid value for this plain struct.
        let mut info: sys::MemoryInfo = unsafe { core::mem::zeroed() };
        info.addr = 0x1000;
        info.size = 0x3000;
        info.type_ = 0x42_D005;
        info.attr = 1;
        info.perm = 3;
        let region = MemoryRegion::from_raw(&info);
        assert_eq!(region.kind, sys::MemoryType_MemType_Heap);
        assert_eq!(region.end(), 0x4000);
        assert!(region.is_mapped() && region.is_borrowed());
        assert!(region.readable && region.writable && !region.executable);
    }
}
