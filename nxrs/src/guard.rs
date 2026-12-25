//! Process-wide exclusive guard for global libnx services.

use core::sync::atomic::{AtomicBool, Ordering};

/// An exclusive-open flag for a libnx service that has one global session.
pub(crate) struct Guard {
    open: AtomicBool,
}

impl Guard {
    /// Creates a released guard.
    pub(crate) const fn new() -> Self {
        Self {
            open: AtomicBool::new(false),
        }
    }

    /// Claims the guard. Returns `false` when another value holds it.
    pub(crate) fn acquire(&self) -> bool {
        self.open
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_ok()
    }

    /// Releases the guard after the service is closed.
    pub(crate) fn release(&self) {
        self.open.store(false, Ordering::Release);
    }
}
