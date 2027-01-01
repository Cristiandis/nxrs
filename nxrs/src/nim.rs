//! System update tasks (`nim`).
//!
//! [`Nim`] lists and removes pending system updates.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::nim::Nim;
//!
//! let service = Nim::open()?.expect("nim is already open");
//! # drop(service);
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

/// An exclusive guard for the `nim` service.
pub struct Nim {
    _private: (),
}

impl Nim {
    /// Opens the service.
    ///
    /// Returns `None` when another [`Nim`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only guard.
        let res = unsafe { sys::nimInitialize() };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Writes the ids of pending system updates and returns how many.
    pub fn list_system_update_tasks(
        &self,
        out: &mut [sys::NimSystemUpdateTaskId],
    ) -> crate::Result<usize> {
        let mut count = 0;
        // SAFETY: the count passed to libnx is the length of `out`.
        let res = unsafe { sys::nimListSystemUpdateTask(&mut count, out.as_mut_ptr(), out.len()) };
        crate::result::check(res)?;
        Ok(count.max(0) as usize)
    }

    /// Removes a pending system update.
    pub fn destroy_system_update_task(&self, id: &sys::NimSystemUpdateTaskId) -> crate::Result<()> {
        // SAFETY: `id` is readable and the service is open.
        crate::result::check(unsafe { sys::nimDestroySystemUpdateTask(id) })
    }
}

impl Drop for Nim {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open service.
        unsafe { sys::nimExit() };
        OPEN.release();
    }
}
