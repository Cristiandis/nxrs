//! Thread creation wrapper from `switch/kernel/thread.h`.
//!
//! [`Thread`] uses a caller-provided stack that must stay alive for the whole
//! thread lifetime. Pass a `&'static mut [u8]` that is page-aligned and has a
//! page-aligned length, as libnx requires.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::thread::Thread;
//!
//! static mut STACK: [u8; 0x10000] = [0; 0x10000];
//!
//! fn worker() {}
//!
//! let stack = unsafe { &mut *core::ptr::addr_of_mut!(STACK) };
//! let thread = Thread::spawn(stack, worker)?;
//! thread.join()?;
//! # Ok::<(), nxrs::Error>(())
//! ```

use core::ffi::c_void;
#[cfg(feature = "alloc")]
use core::marker::PhantomData;
use core::mem;
use crate::sync::WaitToken;
use nxrs_sys as sys;

/// The usual priority of the main thread.
pub const MAIN_PRIORITY: i32 = 0x2C;

/// The default core value that lets libnx select the process core.
pub const DEFAULT_CPU: i32 = -2;

/// A spawned libnx thread.
///
/// The thread is waited on and closed in `Drop`. The stack memory must stay
/// valid for the whole lifetime of this value.
pub struct Thread {
    // libnx links this struct into a global list, so it lives in the first
    // page of the caller's `'static` stack buffer and never moves.
    raw: *mut sys::Thread,
}

unsafe extern "C" fn trampoline(arg: *mut c_void) {
    // SAFETY: `arg` was created from a `fn()` pointer in `Thread::spawn_with`.
    let entry: fn() = unsafe { mem::transmute(arg) };
    entry();
}

impl Thread {
    /// Creates and starts a thread with [`MAIN_PRIORITY`] and
    /// [`DEFAULT_CPU`].
    ///
    /// # Panics
    ///
    /// Panics if `stack` is empty, not page-aligned, or its length is not
    /// page-aligned.
    pub fn spawn(stack: &'static mut [u8], entry: fn()) -> crate::Result<Self> {
        Self::spawn_with(stack, entry, MAIN_PRIORITY, DEFAULT_CPU)
    }

    /// Creates and starts a thread with an explicit priority and CPU core.
    ///
    /// `priority` must be in `0..=0x3F`. `cpuid` must be `0..=3` or
    /// [`DEFAULT_CPU`].
    ///
    /// # Panics
    ///
    /// Panics if `stack` is empty, not page-aligned, or its length is not
    /// page-aligned, or if `priority` or `cpuid` is out of range.
    pub fn spawn_with(
        stack: &'static mut [u8],
        entry: fn(),
        priority: i32,
        cpuid: i32,
    ) -> crate::Result<Self> {
        assert!(!stack.is_empty(), "thread stack must not be empty");
        assert!(
            stack.as_ptr() as usize % 0x1000 == 0,
            "thread stack must be page-aligned"
        );
        assert!(
            stack.len() % 0x1000 == 0,
            "thread stack length must be page-aligned"
        );
        assert!(
            (0..=0x3F).contains(&priority),
            "thread priority must be in 0..=0x3F"
        );
        assert!(
            cpuid == DEFAULT_CPU || (0..=3).contains(&cpuid),
            "thread cpuid must be -2 or 0..=3"
        );
        assert!(stack.len() >= 0x2000, "thread stack needs at least two pages");
        let (head, stack) = stack.split_at_mut(0x1000);
        let raw = head.as_mut_ptr().cast::<sys::Thread>();
        // SAFETY: `head` is a page-aligned `'static` page that nothing else
        // uses, and zero bytes are a valid libnx `Thread`.
        unsafe { raw.write_bytes(0, 1) };
        let entry_ptr = entry as usize as *mut c_void;
        // SAFETY: the stack is valid for the thread lifetime, its pointer and
        // length are page-aligned, and `raw` is writable.
        let res = unsafe {
            sys::threadCreate(
                raw,
                Some(trampoline),
                entry_ptr,
                stack.as_mut_ptr().cast(),
                stack.len(),
                priority,
                cpuid,
            )
        };
        crate::result::check(res)?;
        // SAFETY: `raw` was created by `threadCreate` and not started yet.
        let res = unsafe { sys::threadStart(raw) };
        if let Err(err) = crate::result::check(res) {
            // SAFETY: `raw` was created and start failed, so it is closed.
            unsafe {
                let _ = sys::threadClose(raw);
            }
            return Err(err);
        }
        Ok(Self { raw })
    }

    /// Waits for the thread to finish.
    pub fn join(self) -> crate::Result<()> {
        let res = unsafe { sys::threadWaitForExit(self.raw) };
        crate::result::check(res)
    }

    /// Pauses the thread.
    pub fn pause(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::threadPause(self.raw) };
        crate::result::check(res)
    }

    /// Resumes a paused thread.
    pub fn resume(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::threadResume(self.raw) };
        crate::result::check(res)
    }

    /// Writes a dump of the thread CPU context into `ctx`.
    ///
    /// Calls `threadDumpContext`. The thread must be paused or stopped.
    pub fn dump_context(&mut self, ctx: &mut sys::ThreadContext) -> crate::Result<()> {
        let res = unsafe { sys::threadDumpContext(ctx, self.raw) };
        crate::result::check(res)
    }

    /// Returns a wait token for this thread.
    ///
    /// Calls libnx's `waiterForThread`.
    pub fn wait_token(&self) -> WaitToken<'_> {
        let raw = unsafe { sys::nxrs_inline_waiterForThread(self.raw) };
        WaitToken::from_waitable(raw)
    }
}

impl Drop for Thread {
    fn drop(&mut self) {
        // first makes sure the thread no longer uses its stack.
        unsafe {
            let _ = sys::threadWaitForExit(self.raw);
            let _ = sys::threadClose(self.raw);
        }
    }
}

/// Returns the raw handle of the current thread.
pub fn current_handle() -> u32 {
    unsafe { sys::threadGetCurHandle() }
}

/// A non-owning view of the calling thread.
///
/// This value does not close the thread on `Drop`. Create it with [`current`].
pub struct CurrentThread {
    raw: *mut sys::Thread,
}

impl CurrentThread {
    /// Writes a dump of the current thread CPU context into `ctx`.
    ///
    /// Calls `threadDumpContext` on the thread from `threadGetSelf`.
    pub fn dump_context(&self, ctx: &mut sys::ThreadContext) -> crate::Result<()> {
        let res = unsafe { sys::threadDumpContext(ctx, self.raw) };
        crate::result::check(res)
    }

    /// Returns a wait token for the current thread.
    ///
    /// Calls libnx's `waiterForThread`.
    pub fn wait_token(&self) -> WaitToken<'_> {
        // SAFETY: `self.raw` is the current thread and the token borrows it.
        let raw = unsafe { sys::nxrs_inline_waiterForThread(self.raw) };
        WaitToken::from_waitable(raw)
    }
}

/// Returns a non-owning view of the calling thread.
pub fn current() -> CurrentThread {
    // SAFETY: the current thread is always valid while it runs.
    CurrentThread {
        raw: unsafe { sys::threadGetSelf() },
    }
}

#[cfg(feature = "alloc")]
extern "C" fn tls_drop<T>(ptr: *mut c_void) {
    if !ptr.is_null() {
        // SAFETY: the pointer came from `Box::into_raw` in `Tls::set`.
        unsafe { drop(alloc::boxed::Box::from_raw(ptr.cast::<T>())) };
    }
}

/// A thread-local slot that stores a value of type `T`.
///
/// This wrapper needs the `alloc` feature. Each thread sees its own value.
/// The value is freed when it is replaced, when the slot is dropped, or when
/// the thread exits.
#[cfg(feature = "alloc")]
pub struct Tls<T> {
    slot: sys::s32,
    marker: PhantomData<T>,
}

#[cfg(feature = "alloc")]
impl<T> Tls<T> {
    /// Allocates a new thread-local slot.
    ///
    /// Calls `threadTlsAlloc` with a destructor that frees the boxed
    /// value. Returns `None` when libnx has no free slot.
    pub fn new() -> Option<Self> {
        // SAFETY: the destructor frees a box allocated by `Tls::set`.
        let slot = unsafe { sys::threadTlsAlloc(Some(tls_drop::<T>)) };
        if slot < 0 {
            None
        } else {
            Some(Self {
                slot,
                marker: PhantomData,
            })
        }
    }

    /// Stores `value` in the calling thread's slot.
    ///
    /// The previous value of this thread is freed.
    ///
    /// Calls `threadTlsSet` after freeing the old value with
    /// `threadTlsGet`.
    pub fn set(&mut self, value: T) {
        // SAFETY: `self.slot` is an allocated slot and the pointer is null or
        // came from `Box::into_raw` in this slot.
        let old = unsafe { sys::threadTlsGet(self.slot) };
        if !old.is_null() {
            // SAFETY: `old` is a box created by `set` on this thread.
            unsafe { drop(alloc::boxed::Box::from_raw(old.cast::<T>())) };
        }
        let ptr = alloc::boxed::Box::into_raw(alloc::boxed::Box::new(value)) as *mut c_void;
        // SAFETY: `self.slot` is allocated and the pointer is valid for `T`.
        unsafe { sys::threadTlsSet(self.slot, ptr) };
    }

    /// Returns a reference to the calling thread's value.
    ///
    /// Calls `threadTlsGet`. Returns `None` when the slot has no value
    /// on this thread.
    pub fn get(&mut self) -> Option<&T> {
        // SAFETY: `self.slot` is allocated and the pointer is null or a live
        // box from `set`.
        let ptr = unsafe { sys::threadTlsGet(self.slot) };
        if ptr.is_null() {
            None
        } else {
            // SAFETY: the box stays alive while `&mut self` is borrowed.
            Some(unsafe { &*ptr.cast::<T>() })
        }
    }

    /// Removes the calling thread's value and returns it.
    ///
    /// Calls `threadTlsGet` and `threadTlsSet` with a null pointer.
    pub fn take(&mut self) -> Option<T> {
        // SAFETY: `self.slot` is allocated and the pointer is null or a live
        // box from `set`.
        let ptr = unsafe { sys::threadTlsGet(self.slot) };
        if ptr.is_null() {
            return None;
        }
        // SAFETY: `self.slot` is allocated; clearing the pointer transfers
        // ownership of the box to the caller.
        unsafe { sys::threadTlsSet(self.slot, core::ptr::null_mut()) };
        // SAFETY: `ptr` is a box created by `set` on this thread.
        Some(unsafe { *alloc::boxed::Box::from_raw(ptr.cast::<T>()) })
    }
}

#[cfg(feature = "alloc")]
impl<T> Drop for Tls<T> {
    fn drop(&mut self) {
        // SAFETY: `self.slot` is allocated and the pointer is null or a live
        // box from `set` on this thread.
        let ptr = unsafe { sys::threadTlsGet(self.slot) };
        if !ptr.is_null() {
            // SAFETY: `ptr` is a box created by `set` on this thread.
            unsafe { drop(alloc::boxed::Box::from_raw(ptr.cast::<T>())) };
        }
        // SAFETY: this value owns the slot from `threadTlsAlloc`.
        unsafe { sys::threadTlsFree(self.slot) };
    }
}
