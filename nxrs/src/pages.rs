//! Page-aligned memory for threads, USB transfers and audio.
//!
//! libnx needs some buffers to start on a 4 KiB page and to be a whole number
//! of pages long. A plain array or `Vec` does not guarantee that, so use one
//! of these types:
//!
//! - [`StaticPages`]: a buffer in a `static`, with no heap use.
//! - [`PageBuf`]: a heap buffer (needs the `alloc` feature).
//!
//! # Examples
//!
//! ```
//! use nxrs::pages::StaticPages;
//!
//! static STACK: StaticPages<0x4000> = StaticPages::new();
//!
//! let stack = STACK.take().expect("the stack is already in use");
//! assert_eq!(stack.as_ptr() as usize % nxrs::pages::PAGE_SIZE, 0);
//! assert!(STACK.take().is_none());
//! ```

use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicBool, Ordering};

/// The size of a memory page in bytes.
pub const PAGE_SIZE: usize = 0x1000;

#[repr(C, align(4096))]
struct Aligned<const N: usize>(UnsafeCell<[u8; N]>);

/// A page-aligned buffer that lives in a `static`.
///
/// `N` must be a multiple of [`PAGE_SIZE`]; other sizes fail to compile.
pub struct StaticPages<const N: usize> {
    data: Aligned<N>,
    taken: AtomicBool,
}

// SAFETY: `take` hands out the buffer at most once, so only one thread can
// ever reach the bytes.
unsafe impl<const N: usize> Sync for StaticPages<N> {}

impl<const N: usize> StaticPages<N> {
    /// Creates a zeroed buffer.
    pub const fn new() -> Self {
        const { assert!(N > 0 && N % PAGE_SIZE == 0, "N must be a multiple of 4096") };
        Self {
            data: Aligned(UnsafeCell::new([0; N])),
            taken: AtomicBool::new(false),
        }
    }

    /// Returns the buffer the first time it is called, then `None`.
    // The `taken` flag makes sure that only one caller ever gets the slice.
    #[allow(clippy::mut_from_ref)]
    pub fn take(&'static self) -> Option<&'static mut [u8]> {
        if self.taken.swap(true, Ordering::AcqRel) {
            return None;
        }
        // SAFETY: the flag makes this the only reference ever created.
        Some(unsafe { &mut *self.data.0.get() })
    }
}

impl<const N: usize> Default for StaticPages<N> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(feature = "alloc")]
pub use heap::PageBuf;

#[cfg(feature = "alloc")]
mod heap {
    use super::PAGE_SIZE;
    use alloc::alloc::{Layout, alloc_zeroed, dealloc, handle_alloc_error};
    use core::ops::{Deref, DerefMut};
    use core::ptr::NonNull;

    /// A zeroed, page-aligned heap buffer.
    pub struct PageBuf {
        ptr: NonNull<u8>,
        layout: Layout,
    }

    // SAFETY: this type owns its bytes like a `Box<[u8]>` does.
    unsafe impl Send for PageBuf {}
    // SAFETY: shared access only allows reads.
    unsafe impl Sync for PageBuf {}

    impl PageBuf {
        /// Allocates at least `len` bytes, rounded up to whole pages.
        ///
        /// # Panics
        ///
        /// Panics if `len` is 0 or too large to round up.
        pub fn new(len: usize) -> Self {
            assert!(len > 0, "a page buffer must not be empty");
            let layout = len
                .checked_next_multiple_of(PAGE_SIZE)
                .and_then(|size| Layout::from_size_align(size, PAGE_SIZE).ok())
                .expect("page buffer is too large");
            // SAFETY: the layout has a non-zero size.
            let ptr = unsafe { alloc_zeroed(layout) };
            let Some(ptr) = NonNull::new(ptr) else {
                handle_alloc_error(layout)
            };
            Self { ptr, layout }
        }

        /// Gives up ownership and returns the bytes for the rest of the
        /// program.
        pub fn leak(self) -> &'static mut [u8] {
            let this = core::mem::ManuallyDrop::new(self);
            // SAFETY: the allocation is never freed once `this` is forgotten.
            unsafe { core::slice::from_raw_parts_mut(this.ptr.as_ptr(), this.layout.size()) }
        }
    }

    impl Deref for PageBuf {
        type Target = [u8];
        fn deref(&self) -> &[u8] {
            // SAFETY: the allocation is initialized and owned by `self`.
            unsafe { core::slice::from_raw_parts(self.ptr.as_ptr(), self.layout.size()) }
        }
    }

    impl DerefMut for PageBuf {
        fn deref_mut(&mut self) -> &mut [u8] {
            // SAFETY: as in `deref`, and `&mut self` makes it exclusive.
            unsafe { core::slice::from_raw_parts_mut(self.ptr.as_ptr(), self.layout.size()) }
        }
    }

    impl Drop for PageBuf {
        fn drop(&mut self) {
            // SAFETY: `ptr` came from `alloc_zeroed` with this layout.
            unsafe { dealloc(self.ptr.as_ptr(), self.layout) }
        }
    }
}
