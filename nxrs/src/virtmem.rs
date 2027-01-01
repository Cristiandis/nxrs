//! Finding and reserving free address space.
//!
//! This is only needed to map memory yourself with [`crate::svc`]. Hold the
//! [`AddressSpace`] lock from finding an address until the memory is mapped or
//! reserved, so that no other thread takes the same address.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::virtmem::AddressSpace;
//!
//! let space = AddressSpace::lock();
//! let address = space.find_aslr(0x10000, 0x1000).expect("no free address space");
//! let reservation = space.reserve(address, 0x10000);
//! drop(space);
//! # let _ = reservation;
//! ```

use core::ffi::c_void;
use core::marker::PhantomData;
use core::ptr::NonNull;
use nxrs_sys as sys;

/// The locked address space of this process. Dropping it unlocks.
///
/// Locking twice on one thread, or dropping a [`Reservation`] while the same
/// thread holds the lock, blocks forever.
pub struct AddressSpace {
    // The thread that locks the mutex has to unlock it.
    _not_send: PhantomData<*mut ()>,
}

fn address(ptr: *mut c_void) -> Option<usize> {
    (!ptr.is_null()).then_some(ptr as usize)
}

impl AddressSpace {
    /// Waits for the lock. Calls `virtmemLock`.
    pub fn lock() -> Self {
        // SAFETY: this only locks a mutex.
        unsafe { sys::virtmemLock() };
        Self {
            _not_send: PhantomData,
        }
    }

    /// Finds free general purpose address space.
    ///
    /// `guard_size` bytes on both sides are also free. Calls
    /// `virtmemFindAslr`.
    pub fn find_aslr(&self, size: usize, guard_size: usize) -> Option<usize> {
        // SAFETY: the lock is held.
        address(unsafe { sys::virtmemFindAslr(size, guard_size) })
    }

    /// Finds free address space for a stack. Calls `virtmemFindStack`.
    pub fn find_stack(&self, size: usize, guard_size: usize) -> Option<usize> {
        // SAFETY: the lock is held.
        address(unsafe { sys::virtmemFindStack(size, guard_size) })
    }

    /// Finds free address space for code. Calls `virtmemFindCodeMemory`.
    pub fn find_code_memory(&self, size: usize, guard_size: usize) -> Option<usize> {
        // SAFETY: the lock is held.
        address(unsafe { sys::virtmemFindCodeMemory(size, guard_size) })
    }

    /// Keeps libnx from using an address range until the result is dropped.
    ///
    /// Returns `None` when out of memory. Calls `virtmemAddReservation`.
    pub fn reserve(&self, address: usize, size: usize) -> Option<Reservation> {
        // SAFETY: the lock is held, and libnx only stores the range.
        let raw = unsafe { sys::virtmemAddReservation(address as *mut c_void, size) };
        NonNull::new(raw).map(|raw| Reservation { raw })
    }
}

impl Drop for AddressSpace {
    fn drop(&mut self) {
        // SAFETY: this value holds the lock.
        unsafe { sys::virtmemUnlock() };
    }
}

/// A reserved address range. See [`AddressSpace::reserve`].
pub struct Reservation {
    raw: NonNull<sys::VirtmemReservation>,
}

// SAFETY: libnx's list of reservations is only used with the lock held.
unsafe impl Send for Reservation {}

impl Drop for Reservation {
    fn drop(&mut self) {
        let _space = AddressSpace::lock();
        // SAFETY: the lock is held and this value owns the reservation.
        unsafe { sys::virtmemRemoveReservation(self.raw.as_ptr()) };
    }
}
