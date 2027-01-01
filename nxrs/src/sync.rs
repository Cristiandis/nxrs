//! Synchronization primitives from the libnx kernel headers.
//!
//! This module wraps the mutex, read/write lock, semaphore, and event types
//! from `switch/kernel/`. The types keep the libnx state inside Rust values
//! and release locks with `Drop`.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::sync::Mutex;
//!
//! let counter = Mutex::new(0u32);
//! *counter.lock() += 1;
//! assert_eq!(*counter.lock(), 1);
//! ```

#[cfg(feature = "alloc")]
use crate::alloc::boxed::Box;
use core::cell::UnsafeCell;
use core::marker::PhantomData;
use core::mem;
use core::ops::{Deref, DerefMut};
use nxrs_sys as sys;

/// A mutual exclusion lock that protects a value of type `T`.
///
/// The lock calls `mutexLock` and `mutexUnlock`. A [`MutexGuard`] unlocks the
/// mutex in `Drop`.
pub struct Mutex<T> {
    raw: UnsafeCell<sys::Mutex>,
    data: UnsafeCell<T>,
}

unsafe impl<T: Send> Send for Mutex<T> {}
unsafe impl<T: Send> Sync for Mutex<T> {}

impl<T> Mutex<T> {
    /// Creates a mutex that protects `data`.
    pub fn new(data: T) -> Self {
        // SAFETY: `raw` is initialized by `mutexInit` before it is read.
        let raw = unsafe {
            let mut raw: core::mem::MaybeUninit<sys::Mutex> = mem::MaybeUninit::uninit();
            sys::nxrs_inline_mutexInit(raw.as_mut_ptr());
            raw.assume_init()
        };
        Self {
            raw: UnsafeCell::new(raw),
            data: UnsafeCell::new(data),
        }
    }

    /// Locks the mutex and returns a guard for the protected value.
    ///
    /// This blocks until the current thread owns the mutex.
    pub fn lock(&self) -> MutexGuard<'_, T> {
        unsafe {
            sys::mutexLock(self.raw.get());
        }
        MutexGuard {
            mutex: self,
            not_send: PhantomData,
        }
    }

    /// Tries to lock the mutex without blocking.
    ///
    /// Returns `None` when another thread holds the mutex.
    pub fn try_lock(&self) -> Option<MutexGuard<'_, T>> {
        let locked = unsafe { sys::mutexTryLock(self.raw.get()) };
        if locked {
            Some(MutexGuard {
                mutex: self,
                not_send: PhantomData,
            })
        } else {
            None
        }
    }

    /// Returns a mutable reference to the protected value.
    ///
    /// The exclusive borrow of the mutex makes locking unnecessary.
    pub fn get_mut(&mut self) -> &mut T {
        self.data.get_mut()
    }
}

/// A guard that unlocks a [`Mutex`] when it is dropped.
pub struct MutexGuard<'a, T> {
    mutex: &'a Mutex<T>,
    not_send: PhantomData<*mut ()>,
}

impl<T> Deref for MutexGuard<'_, T> {
    type Target = T;

    fn deref(&self) -> &T {
        // SAFETY: the guard holds the mutex lock, so no other reference to the
        // protected value can exist.
        unsafe { &*self.mutex.data.get() }
    }
}

impl<T> DerefMut for MutexGuard<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        // SAFETY: the guard holds the mutex lock, so no other reference to the
        // protected value can exist.
        unsafe { &mut *self.mutex.data.get() }
    }
}

impl<T> Drop for MutexGuard<'_, T> {
    fn drop(&mut self) {
        // SAFETY: this guard acquired `self.mutex.raw` and the mutex must be
        // released on the same thread that acquired it.
        unsafe {
            sys::mutexUnlock(self.mutex.raw.get());
        }
    }
}

/// A read/write lock that protects a value of type `T`.
///
/// Multiple readers may hold the lock at the same time. A writer has
/// exclusive access. Guards release the lock with `Drop`.
pub struct RwLock<T> {
    raw: UnsafeCell<sys::RwLock>,
    data: UnsafeCell<T>,
}

unsafe impl<T: Send + Sync> Send for RwLock<T> {}
unsafe impl<T: Send + Sync> Sync for RwLock<T> {}

impl<T> RwLock<T> {
    fn write_held(&self) -> bool {
        unsafe { sys::rwlockIsWriteLockHeldByCurrentThread(self.raw.get()) }
    }

    /// Creates a read/write lock that protects `data`.
    pub fn new(data: T) -> Self {
        let raw = unsafe {
            let mut raw: sys::RwLock = mem::zeroed();
            sys::rwlockInit(&mut raw);
            raw
        };
        Self {
            raw: UnsafeCell::new(raw),
            data: UnsafeCell::new(data),
        }
    }

    /// Acquires a shared read lock.
    pub fn read(&self) -> RwLockReadGuard<'_, T> {
        assert!(
            !self.write_held(),
            "RwLock is already write-locked by this thread"
        );
        unsafe {
            sys::rwlockReadLock(self.raw.get());
        }
        RwLockReadGuard {
            lock: self,
            not_send: PhantomData,
        }
    }

    /// Tries to acquire a shared read lock without blocking.
    pub fn try_read(&self) -> Option<RwLockReadGuard<'_, T>> {
        if self.write_held() {
            return None;
        }
        if unsafe { sys::rwlockTryReadLock(self.raw.get()) } {
            Some(RwLockReadGuard {
                lock: self,
                not_send: PhantomData,
            })
        } else {
            None
        }
    }

    /// Acquires an exclusive write lock.
    pub fn write(&self) -> RwLockWriteGuard<'_, T> {
        assert!(
            !self.write_held(),
            "RwLock is already write-locked by this thread"
        );
        unsafe {
            sys::rwlockWriteLock(self.raw.get());
        }
        RwLockWriteGuard {
            lock: self,
            not_send: PhantomData,
        }
    }

    /// Tries to acquire an exclusive write lock without blocking.
    pub fn try_write(&self) -> Option<RwLockWriteGuard<'_, T>> {
        if self.write_held() {
            return None;
        }
        if unsafe { sys::rwlockTryWriteLock(self.raw.get()) } {
            Some(RwLockWriteGuard {
                lock: self,
                not_send: PhantomData,
            })
        } else {
            None
        }
    }

    /// Returns a mutable reference to the protected value.
    pub fn get_mut(&mut self) -> &mut T {
        self.data.get_mut()
    }
}

/// A guard that releases a read lock when it is dropped.
pub struct RwLockReadGuard<'a, T> {
    lock: &'a RwLock<T>,
    not_send: PhantomData<*mut ()>,
}

impl<T> Deref for RwLockReadGuard<'_, T> {
    type Target = T;

    fn deref(&self) -> &T {
        // SAFETY: the guard holds a read lock, so the value cannot be mutated
        // while the guard exists.
        unsafe { &*self.lock.data.get() }
    }
}

impl<T> Drop for RwLockReadGuard<'_, T> {
    fn drop(&mut self) {
        // SAFETY: this guard acquired a read lock on `self.lock.raw`.
        unsafe {
            sys::rwlockReadUnlock(self.lock.raw.get());
        }
    }
}

/// A guard that releases a write lock when it is dropped.
pub struct RwLockWriteGuard<'a, T> {
    lock: &'a RwLock<T>,
    not_send: PhantomData<*mut ()>,
}

impl<T> Deref for RwLockWriteGuard<'_, T> {
    type Target = T;

    fn deref(&self) -> &T {
        // SAFETY: the guard holds the exclusive write lock.
        unsafe { &*self.lock.data.get() }
    }
}

impl<T> DerefMut for RwLockWriteGuard<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        // SAFETY: the guard holds the exclusive write lock.
        unsafe { &mut *self.lock.data.get() }
    }
}

impl<T> Drop for RwLockWriteGuard<'_, T> {
    fn drop(&mut self) {
        // SAFETY: this guard acquired a write lock on `self.lock.raw`.
        unsafe {
            sys::rwlockWriteUnlock(self.lock.raw.get());
        }
    }
}

/// A counting semaphore.
///
/// This wraps libnx `Semaphore` with `semaphoreInit`, `semaphoreWait`,
/// `semaphoreSignal`, and `semaphoreTryWait`.
pub struct Semaphore {
    raw: UnsafeCell<sys::Semaphore>,
}

unsafe impl Send for Semaphore {}
unsafe impl Sync for Semaphore {}

impl Semaphore {
    /// Creates a semaphore with `initial_count` tokens.
    pub fn new(initial_count: u64) -> Self {
        let raw = unsafe {
            let mut raw: sys::Semaphore = mem::zeroed();
            sys::semaphoreInit(&mut raw, initial_count);
            raw
        };
        Self {
            raw: UnsafeCell::new(raw),
        }
    }

    /// Adds one token and wakes a waiting thread if there is one.
    pub fn signal(&self) {
        unsafe {
            sys::semaphoreSignal(self.raw.get());
        }
    }

    /// Waits for a token and consumes it.
    pub fn wait(&self) {
        unsafe {
            sys::semaphoreWait(self.raw.get());
        }
    }

    /// Tries to consume a token without blocking.
    pub fn try_wait(&self) -> bool {
        unsafe { sys::semaphoreTryWait(self.raw.get()) }
    }
}

/// A kernel event, created here or received from a system service.
///
/// Dropping it calls `eventClose`, so it never has to be closed by hand.
pub struct Event {
    raw: UnsafeCell<sys::Event>,
}

unsafe impl Send for Event {}
unsafe impl Sync for Event {}

impl Event {
    /// Creates a kernel-mode event.
    ///
    /// Calls `eventCreate`. This is a privileged operation and may fail or
    /// be unavailable on unprivileged homebrew.
    pub fn new(autoclear: bool) -> crate::Result<Self> {
        let mut raw: sys::Event = unsafe { mem::zeroed() };
        let res = unsafe { sys::eventCreate(&mut raw, autoclear) };
        crate::result::check(res)?;
        Ok(Self {
            raw: UnsafeCell::new(raw),
        })
    }

    /// Waits until the event is signaled, with no timeout.
    pub fn wait(&self) -> crate::Result<()> {
        let res = unsafe { sys::eventWait(self.raw.get(), u64::MAX) };
        crate::result::check(res)
    }

    /// Waits until the event is signaled or `timeout_ns` nanoseconds pass.
    pub fn wait_timeout(&self, timeout_ns: u64) -> crate::Result<()> {
        let res = unsafe { sys::eventWait(self.raw.get(), timeout_ns) };
        crate::result::check(res)
    }

    /// Signals the event.
    ///
    /// Calls `eventFire`. It only works for events created by
    /// [`Event::new`].
    pub fn fire(&self) -> crate::Result<()> {
        let res = unsafe { sys::eventFire(self.raw.get()) };
        crate::result::check(res)
    }

    /// Clears the event.
    ///
    /// Calls `eventClear`. Do not call it on autoclear events.
    pub fn clear(&self) -> crate::Result<()> {
        let res = unsafe { sys::eventClear(self.raw.get()) };
        crate::result::check(res)
    }

    /// Returns `true` when the event handle is initialized.
    ///
    /// This mirrors libnx's `eventActive`, which checks the handle rather
    /// than the signaled state.
    pub fn is_active(&self) -> bool {
        unsafe { sys::nxrs_inline_eventActive(self.raw.get()) }
    }

    /// Creates an event that wraps a remote handle.
    ///
    /// Calls `eventLoadRemote`. The new value takes ownership of
    /// `handle` and closes it in `Drop`. Do not close `handle` yourself.
    ///
    /// # Safety
    ///
    /// `handle` must be an open readable event handle that nothing else owns.
    /// Passing a handle owned by another object closes it under that object.
    pub unsafe fn from_remote(handle: u32, autoclear: bool) -> Self {
        let mut raw: sys::Event = unsafe { mem::zeroed() };
        unsafe { sys::eventLoadRemote(&mut raw, handle, autoclear) };
        Self {
            raw: UnsafeCell::new(raw),
        }
    }

    /// Takes ownership of an event that libnx filled in.
    ///
    /// # Safety
    ///
    /// Nothing else may close the event.
    pub(crate) unsafe fn from_raw(raw: sys::Event) -> Self {
        Self {
            raw: UnsafeCell::new(raw),
        }
    }

    /// Returns a wait token for this event.
    ///
    /// Calls libnx's `waiterForEvent`.
    pub fn wait_token(&self) -> WaitToken<'_> {
        let raw = unsafe { sys::nxrs_inline_waiterForEvent(self.raw.get()) };
        WaitToken::from_waitable(raw)
    }
}

impl Drop for Event {
    fn drop(&mut self) {
        unsafe {
            sys::eventClose(self.raw.get());
        }
    }
}

/// A barrier that blocks threads until a fixed count reaches it.
pub struct Barrier {
    raw: UnsafeCell<sys::Barrier>,
}

unsafe impl Send for Barrier {}
unsafe impl Sync for Barrier {}

impl Barrier {
    /// Creates a barrier for `thread_count` threads.
    ///
    /// Calls `barrierInit`. `thread_count` must be at least 1.
    pub fn new(thread_count: u64) -> Self {
        let mut raw: sys::Barrier = unsafe { mem::zeroed() };
        unsafe { sys::barrierInit(&mut raw, thread_count) };
        Self {
            raw: UnsafeCell::new(raw),
        }
    }

    /// Blocks until all threads have reached the barrier.
    pub fn wait(&self) {
        // SAFETY: `self.raw` was initialized by `barrierInit`.
        unsafe { sys::barrierWait(self.raw.get()) }
    }
}

/// A condition variable for the mutex in this module.
pub struct CondVar {
    raw: UnsafeCell<sys::CondVar>,
}

unsafe impl Send for CondVar {}
unsafe impl Sync for CondVar {}

impl CondVar {
    /// Creates a condition variable.
    ///
    /// Calls libnx's `condvarInit`.
    pub fn new() -> Self {
        let mut raw: sys::CondVar = unsafe { mem::zeroed() };
        unsafe { sys::nxrs_inline_condvarInit(&mut raw) };
        Self {
            raw: UnsafeCell::new(raw),
        }
    }

    /// Waits on the condition variable and releases `guard` while waiting.
    ///
    /// Calls libnx's `condvarWait`. The mutex
    /// is locked again before this function returns.
    pub fn wait<'a, T>(&self, guard: &mut MutexGuard<'a, T>) -> crate::Result<()> {
        // SAFETY: the guard holds the lock on `guard.mutex` and the mutex is
        // locked again before libnx returns.
        let res = unsafe { sys::nxrs_inline_condvarWait(self.raw.get(), guard.mutex.raw.get()) };
        crate::result::check(res)
    }

    /// Waits with a timeout in nanoseconds and releases `guard` while waiting.
    ///
    /// Calls `condvarWaitTimeout`. The mutex is locked again before this
    /// function returns.
    pub fn wait_timeout<'a, T>(
        &self,
        guard: &mut MutexGuard<'a, T>,
        timeout_ns: u64,
    ) -> crate::Result<()> {
        // SAFETY: the guard holds the lock on `guard.mutex` and the mutex is
        // locked again before libnx returns.
        let res =
            unsafe { sys::condvarWaitTimeout(self.raw.get(), guard.mutex.raw.get(), timeout_ns) };
        crate::result::check(res)
    }

    /// Wakes up to `count` waiting threads.
    ///
    /// Calls libnx's `condvarWake`.
    pub fn wake(&self, count: i32) -> crate::Result<()> {
        let res =
            unsafe { sys::nxrs_inline_condvarWake(self.raw.get(), count as core::ffi::c_int) };
        crate::result::check(res)
    }

    /// Wakes one waiting thread.
    ///
    /// Calls libnx's `condvarWakeOne`.
    pub fn wake_one(&self) -> crate::Result<()> {
        let res = unsafe { sys::nxrs_inline_condvarWakeOne(self.raw.get()) };
        crate::result::check(res)
    }

    /// Wakes all waiting threads.
    ///
    /// Calls libnx's `condvarWakeAll`.
    pub fn wake_all(&self) -> crate::Result<()> {
        let res = unsafe { sys::nxrs_inline_condvarWakeAll(self.raw.get()) };
        crate::result::check(res)
    }
}

impl Default for CondVar {
    /// Creates a condition variable with [`CondVar::new`].
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(feature = "alloc")]
/// A user-mode event that can be waited on from several threads.
pub struct UEvent {
    // Boxed: the libnx list head points to itself, so it must not move.
    raw: Box<UnsafeCell<sys::UEvent>>,
}

#[cfg(feature = "alloc")]
unsafe impl Send for UEvent {}
#[cfg(feature = "alloc")]
unsafe impl Sync for UEvent {}

#[cfg(feature = "alloc")]
impl UEvent {
    /// Creates a user-mode event.
    ///
    /// Calls `ueventCreate`. When `auto_clear` is `true`, a wait clears
    /// the signal.
    pub fn new(auto_clear: bool) -> Self {
        let raw: Box<UnsafeCell<sys::UEvent>> = Box::new(UnsafeCell::new(unsafe { mem::zeroed() }));
        unsafe { sys::ueventCreate(raw.get(), auto_clear) };
        Self { raw }
    }

    /// Signals the event.
    pub fn signal(&self) {
        // SAFETY: `self.raw` was initialized by `ueventCreate`.
        unsafe { sys::ueventSignal(self.raw.get()) }
    }

    /// Clears the event signal.
    pub fn clear(&self) {
        // SAFETY: `self.raw` was initialized by `ueventCreate`.
        unsafe { sys::ueventClear(self.raw.get()) }
    }

    /// Returns a wait token for this event.
    ///
    /// Calls libnx's `waiterForUEvent`.
    pub fn wait_token(&self) -> WaitToken<'_> {
        // SAFETY: `self.raw` was initialized by `ueventCreate` and the token
        // borrows it.
        let raw = unsafe { sys::nxrs_inline_waiterForUEvent(self.raw.get()) };
        WaitToken::from_waitable(raw)
    }

    /// Waits until the event is signaled or `timeout_ns` pass.
    pub fn wait(&self, timeout_ns: u64) -> crate::Result<()> {
        wait_single(&self.wait_token(), timeout_ns)
    }
}

/// The repeat mode of a [`UTimer`].
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum TimerType {
    /// The timer fires once.
    #[default]
    OneShot,
    /// The timer fires at every interval.
    Repeating,
}

#[cfg(feature = "alloc")]
impl TimerType {
    fn raw(self) -> sys::TimerType {
        match self {
            TimerType::OneShot => sys::TimerType_TimerType_OneShot,
            TimerType::Repeating => sys::TimerType_TimerType_Repeating,
        }
    }
}

#[cfg(feature = "alloc")]
/// A user-mode timer.
pub struct UTimer {
    // Boxed: the libnx list head points to itself, so it must not move.
    raw: Box<UnsafeCell<sys::UTimer>>,
}

#[cfg(feature = "alloc")]
unsafe impl Send for UTimer {}
#[cfg(feature = "alloc")]
unsafe impl Sync for UTimer {}

#[cfg(feature = "alloc")]
impl UTimer {
    /// Creates a user-mode timer that fires after `interval_ns`.
    pub fn new(interval_ns: u64, timer_type: TimerType) -> Self {
        let raw: Box<UnsafeCell<sys::UTimer>> = Box::new(UnsafeCell::new(unsafe { mem::zeroed() }));
        unsafe { sys::utimerCreate(raw.get(), interval_ns, timer_type.raw()) };
        Self { raw }
    }

    /// Starts the timer.
    pub fn start(&self) {
        // SAFETY: `self.raw` was initialized by `utimerCreate`.
        unsafe { sys::utimerStart(self.raw.get()) }
    }

    /// Stops the timer.
    pub fn stop(&self) {
        // SAFETY: `self.raw` was initialized by `utimerCreate`.
        unsafe { sys::utimerStop(self.raw.get()) }
    }

    /// Returns a wait token for this timer.
    ///
    /// Calls libnx's `waiterForUTimer`.
    pub fn wait_token(&self) -> WaitToken<'_> {
        // SAFETY: `self.raw` was initialized by `utimerCreate` and the token
        // borrows it.
        let raw = unsafe { sys::nxrs_inline_waiterForUTimer(self.raw.get()) };
        WaitToken::from_waitable(raw)
    }

    /// Waits until the timer fires or `timeout_ns` pass.
    pub fn wait(&self, timeout_ns: u64) -> crate::Result<()> {
        wait_single(&self.wait_token(), timeout_ns)
    }
}

/// A kernel wait target.
///
/// A token borrows the object it waits on, or wraps a plain handle. Use it
/// with [`wait_single`] or [`wait_objects`].
#[repr(transparent)]
pub struct WaitToken<'a> {
    raw: sys::Waiter,
    marker: PhantomData<&'a ()>,
}

impl WaitToken<'static> {
    /// Creates a wait token for a kernel handle.
    ///
    /// Calls libnx's `waiterForHandle`.
    pub fn from_handle(handle: u32) -> Self {
        let raw = unsafe { sys::nxrs_inline_waiterForHandle(handle) };
        Self {
            raw,
            marker: PhantomData,
        }
    }
}

impl<'a> WaitToken<'a> {
    pub(crate) fn from_waitable(raw: sys::Waiter) -> Self {
        Self {
            raw,
            marker: PhantomData,
        }
    }
}

/// Returns a wait token for a kernel handle.
///
/// Calls libnx's `waiterForHandle`.
pub fn waiter_for_handle(handle: u32) -> WaitToken<'static> {
    WaitToken::from_handle(handle)
}

/// Waits on one wait token with a timeout in nanoseconds.
///
/// Calls libnx's `waitSingle`.
pub fn wait_single(token: &WaitToken<'_>, timeout_ns: u64) -> crate::Result<()> {
    // SAFETY: the token comes from a live handle or borrowed object.
    let res = unsafe { sys::nxrs_inline_waitSingle(token.raw, timeout_ns) };
    crate::result::check(res)
}

/// Waits on one kernel handle with a timeout in nanoseconds.
///
/// Calls libnx's `waitSingleHandle`.
pub fn wait_single_handle(handle: u32, timeout_ns: u64) -> crate::Result<()> {
    let res = unsafe { sys::nxrs_inline_waitSingleHandle(handle, timeout_ns) };
    crate::result::check(res)
}

/// Waits on several kernel handles and returns the index that was signaled.
///
/// Calls `waitHandles`. `handles` must not be empty.
pub fn wait_handles(handles: &[u32], timeout_ns: u64) -> crate::Result<usize> {
    let count = handles.len().min(i32::MAX as usize) as sys::s32;
    let mut index: sys::s32 = 0;
    let res = unsafe { sys::waitHandles(&mut index, handles.as_ptr(), count, timeout_ns) };
    crate::result::check(res)?;
    Ok(index.max(0) as usize)
}

/// Waits on several wait tokens and returns the index that was signaled.
///
/// Calls `waitObjects`. `objects` must not be empty.
pub fn wait_objects(objects: &[WaitToken<'_>], timeout_ns: u64) -> crate::Result<usize> {
    let count = objects.len().min(i32::MAX as usize) as sys::s32;
    let mut index: sys::s32 = 0;
    // SAFETY: `WaitToken` is transparent over `sys::Waiter`, `objects` is
    // readable for `count` entries, and every token borrows a live object or
    // holds a plain handle.
    let res = unsafe {
        sys::waitObjects(
            &mut index,
            objects.as_ptr() as *const sys::Waiter,
            count,
            timeout_ns,
        )
    };
    crate::result::check(res)?;
    Ok(index.max(0) as usize)
}
