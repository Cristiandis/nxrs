//! Global allocator backed by the newlib heap that libnx sets up at startup.

use core::alloc::{GlobalAlloc, Layout};
use core::ffi::c_void;

unsafe extern "C" {
    fn memalign(align: usize, size: usize) -> *mut c_void;
    fn free(ptr: *mut c_void);
}

struct NxAllocator;

// SAFETY: newlib returns blocks with the requested alignment, `free` accepts
// pointers from `memalign`, and libnx provides the malloc locks.
unsafe impl GlobalAlloc for NxAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: the alignment is a power of two, as `Layout` guarantees.
        unsafe { memalign(layout.align().max(16), layout.size()).cast() }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, _layout: Layout) {
        // SAFETY: the caller passes a pointer that `alloc` returned.
        unsafe { free(ptr.cast()) }
    }
}

#[global_allocator]
static GLOBAL_ALLOCATOR: NxAllocator = NxAllocator;
