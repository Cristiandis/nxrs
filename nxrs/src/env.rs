//! Homebrew loader environment queries from `switch/runtime/env.h`.
//!
//! These functions read information that the homebrew loader placed in the
//! process environment before `main` ran. They need no initialization.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::env;
//!
//! // These return data from the homebrew loader on a Switch target.
//! let _ = env::is_nso();
//! ```

use core::ffi::CStr;
use nxrs_sys as sys;

/// Returns the loader information text, if the loader provided one.
///
/// The bytes come from the process environment block and stay valid for the
/// life of the process. This wraps `envGetLoaderInfo` and
/// `envGetLoaderInfoSize`.
pub fn loader_info() -> Option<&'static [u8]> {
    // SAFETY: the loader environment block lives for the whole process and is
    // not changed after startup. The returned pointer is either null or valid
    // for the size reported by `envGetLoaderInfoSize`.
    unsafe {
        let ptr = sys::envGetLoaderInfo();
        if ptr.is_null() {
            return None;
        }
        let size = sys::envGetLoaderInfoSize() as usize;
        if size == 0 {
            Some(&[])
        } else {
            Some(core::slice::from_raw_parts(ptr.cast::<u8>(), size))
        }
    }
}

/// Returns `true` when the application runs as an NSO, `false` for an NRO.
pub fn is_nso() -> bool {
    // SAFETY: `envIsNso` has no pointer arguments and reads startup state.
    unsafe { sys::envIsNso() }
}

/// Returns `true` when the loader provided a heap override.
pub fn has_heap_override() -> bool {
    // SAFETY: `envHasHeapOverride` has no pointer arguments.
    unsafe { sys::envHasHeapOverride() }
}

/// Returns the size of the heap override, or `0` when there is none.
pub fn heap_override_size() -> u64 {
    // SAFETY: `envGetHeapOverrideSize` has no pointer arguments.
    unsafe { sys::envGetHeapOverrideSize() }
}

/// Returns `true` when the loader provided an argv array.
pub fn has_argv() -> bool {
    // SAFETY: `envHasArgv` has no pointer arguments.
    unsafe { sys::envHasArgv() }
}

/// Returns `true` when the loader hints that syscall `number` is available.
pub fn is_syscall_hinted(number: u32) -> bool {
    unsafe { sys::envIsSyscallHinted(number) }
}

/// Returns `true` when the environment supports [`set_next_load`].
pub fn has_next_load() -> bool {
    // SAFETY: `envHasNextLoad` has no pointer arguments.
    unsafe { sys::envHasNextLoad() }
}

/// Returns the result code from the previous NRO load.
///
/// Calls `envGetLastLoadResult` and converts the code with
/// [`crate::result::check`].
pub fn last_load_result() -> crate::Result<()> {
    // SAFETY: `envGetLastLoadResult` has no pointer arguments.
    let res = unsafe { sys::envGetLastLoadResult() };
    crate::result::check(res)
}

/// Returns `true` when the environment provides a random seed.
pub fn has_random_seed() -> bool {
    // SAFETY: `envHasRandomSeed` has no pointer arguments.
    unsafe { sys::envHasRandomSeed() }
}

/// Returns the random seed provided by the environment, if there is one.
///
/// Calls `envHasRandomSeed` and `envGetRandomSeed`.
pub fn random_seed() -> Option<[u64; 2]> {
    if !has_random_seed() {
        return None;
    }
    let mut seed = [0u64; 2];
    // SAFETY: `envGetRandomSeed` writes exactly two `u64` values into the
    // buffer when the environment provides a seed.
    unsafe {
        sys::envGetRandomSeed(seed.as_mut_ptr());
    }
    Some(seed)
}

/// Configures the next homebrew application to load.
///
/// Calls `envSetNextLoad`. Both values are null-terminated C strings.
/// Returns an error when the environment does not support next load.
pub fn set_next_load(path: &CStr, argv: &CStr) -> crate::Result<()> {
    // SAFETY: both paths are valid C strings that live for the call.
    let res = unsafe { sys::envSetNextLoad(path.as_ptr(), argv.as_ptr()) };
    crate::result::check(res)
}

/// Returns the loader return function, if the loader provided one.
///
/// Calls `envGetExitFuncPtr`. Calling the returned function is unsafe.
pub fn exit_func() -> sys::LoaderReturnFn {
    unsafe { sys::envGetExitFuncPtr() }
}

/// Sets the loader return function that is called on program exit.
///
/// # Safety
///
/// libnx jumps to `func` after the program has shut down. It must be safe to
/// call at that point and must never return.
pub unsafe fn set_exit_func(func: sys::LoaderReturnFn) {
    // SAFETY: the caller promises that `func` can be called on exit.
    unsafe { sys::envSetExitFuncPtr(func) }
}

/// Returns the address of the overridden heap, if there is one.
///
/// Calls `envGetHeapOverrideAddr`. Use [`heap_override_size`] for the
/// size of the region.
pub fn heap_override_addr() -> Option<usize> {
    let ptr = unsafe { sys::envGetHeapOverrideAddr() };
    if ptr.is_null() {
        None
    } else {
        Some(ptr as usize)
    }
}

/// Returns the handle of the main thread.
pub fn main_thread_handle() -> u32 {
    unsafe { sys::envGetMainThreadHandle() }
}

/// Returns the handle of the running homebrew process.
pub fn own_process_handle() -> u32 {
    unsafe { sys::envGetOwnProcessHandle() }
}

/// Returns a copy of the user id storage, if present.
///
/// Calls `envGetUserIdStorage`. The pointer is owned by the loader
/// environment, so this returns a copy and not a reference.
pub fn user_id_storage() -> Option<sys::AccountUid> {
    // SAFETY: the pointer is either null or points to loader data that stays
    // valid for the whole process.
    let ptr = unsafe { sys::envGetUserIdStorage() };
    if ptr.is_null() {
        None
    } else {
        // SAFETY: the loader data is valid for the process lifetime and
        // `AccountUid` is plain data.
        Some(unsafe { *ptr })
    }
}
