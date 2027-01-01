//! GPU queue wrapper.

use crate::cmdbuf::{CmdList, Submission};
use crate::device::{Device, DeviceInner, Fence};
use crate::error::{Error, Result};
use crate::flags::define_flags;
use crate::memory::MemBlockInner;
use crate::swapchain::Swapchain;
use alloc::rc::Rc;
use alloc::vec::Vec;
use core::mem;
use deko3d_sys as sys;

define_flags! {
    /// Flags for [`Queue::new`].
    pub struct QueueFlags {
        /// Enables graphics work.
        GRAPHICS = sys::DkQueueFlags_Graphics;
        /// Enables compute work.
        COMPUTE = sys::DkQueueFlags_Compute;
        /// Medium priority.
        MEDIUM_PRIO = sys::DkQueueFlags_MediumPrio;
        /// High priority.
        HIGH_PRIO = sys::DkQueueFlags_HighPrio;
        /// Low priority.
        LOW_PRIO = sys::DkQueueFlags_LowPrio;
        /// Enables Zcull.
        ENABLE_ZCULL = sys::DkQueueFlags_EnableZcull;
        /// Disables Zcull.
        DISABLE_ZCULL = sys::DkQueueFlags_DisableZcull;
    }
}

/// Configuration for [`Queue::with_config`].
#[derive(Copy, Clone, Debug)]
pub struct QueueConfig {
    /// Queue flags.
    pub flags: QueueFlags,
    /// Size of the command memory in bytes.
    pub command_memory_size: u32,
    /// Size of the command memory flush threshold in bytes.
    pub flush_threshold: u32,
    /// Size of the per-warp scratch memory in bytes.
    pub per_warp_scratch_memory_size: u32,
    /// Maximum number of concurrent compute jobs.
    pub max_concurrent_compute_jobs: u32,
}

impl QueueConfig {
    /// Creates a queue configuration with the deko3d defaults and the given
    /// flags.
    pub const fn new(flags: QueueFlags) -> Self {
        Self {
            flags,
            command_memory_size: sys::DK_QUEUE_MIN_CMDMEM_SIZE,
            flush_threshold: sys::DK_QUEUE_MIN_CMDMEM_SIZE / 8,
            per_warp_scratch_memory_size: 4 * sys::DK_PER_WARP_SCRATCH_MEM_ALIGNMENT,
            max_concurrent_compute_jobs: sys::DK_DEFAULT_MAX_COMPUTE_CONCURRENT_JOBS,
        }
    }
}

/// A GPU command queue.
///
/// `Drop` waits for the queue to become idle and destroys it.
pub struct Queue {
    inner: Rc<QueueInner>,
    in_flight: Vec<InFlight>,
}

pub(crate) struct QueueInner {
    raw: sys::DkQueue,
    device: Rc<DeviceInner>,
}

impl QueueInner {
    pub(crate) fn flush(&self) {
        // SAFETY: this value owns the queue.
        unsafe { sys::dkQueueFlush(self.raw) };
    }
}

impl Drop for QueueInner {
    fn drop(&mut self) {
        // SAFETY: this value owns the queue. Waiting first makes sure that
        // the GPU no longer uses its memory.
        unsafe {
            sys::dkQueueWaitIdle(self.raw);
            sys::dkQueueDestroy(self.raw);
        }
    }
}

/// Submitted work and everything the GPU needs until it is done.
struct InFlight {
    submission: Rc<Submission>,
    _memory: Vec<Rc<MemBlockInner>>,
    _fences: Vec<Fence>,
}

impl Queue {
    /// Creates a queue with the deko3d default memory settings.
    ///
    /// Calls `dkQueueMakerDefaults` and `dkQueueCreate`.
    pub fn new(device: &Device, flags: QueueFlags) -> Result<Self> {
        Self::with_config(device, QueueConfig::new(flags))
    }

    /// Creates a queue with a custom configuration.
    ///
    /// Calls `dkQueueMakerDefaults` and `dkQueueCreate`.
    pub fn with_config(device: &Device, config: QueueConfig) -> Result<Self> {
        let mut maker: sys::DkQueueMaker = unsafe { mem::zeroed() };
        unsafe { sys::deko3d_inline_dkQueueMakerDefaults(&mut maker, device.raw()) };
        maker.flags = config.flags.bits();
        maker.commandMemorySize = config.command_memory_size;
        maker.flushThreshold = config.flush_threshold;
        maker.perWarpScratchMemorySize = config.per_warp_scratch_memory_size;
        maker.maxConcurrentComputeJobs = config.max_concurrent_compute_jobs;
        // SAFETY: `maker` is valid for the call.
        let raw = unsafe { sys::dkQueueCreate(&maker) };
        if raw.is_null() {
            return Err(Error::CreationFailed);
        }
        Ok(Self {
            inner: Rc::new(QueueInner {
                raw,
                device: device.keepalive(),
            }),
            in_flight: Vec::new(),
        })
    }

    /// Returns whether the queue is in an error state.
    pub fn is_in_error_state(&self) -> bool {
        unsafe { sys::dkQueueIsInErrorState(self.inner.raw) }
    }

    /// Submits a command list.
    ///
    /// The queue keeps the memory, shaders and fences of the list alive until
    /// the GPU has finished it.
    pub fn submit_commands(&mut self, commands: CmdList<'_>) {
        self.in_flight.retain(|work| !work.submission.is_done());
        // SAFETY: the list and every list it calls are alive for this call,
        // which is when deko3d reads them.
        unsafe { sys::dkQueueSubmitCommands(self.inner.raw, commands.handle()) };
        let fence = Fence::new();
        self.signal_fence(&fence, false);
        let submission = Rc::new(Submission::new(Rc::downgrade(&self.inner), fence));
        for buffer in &commands.buffers {
            buffer.track(&submission);
        }
        self.in_flight.push(InFlight {
            submission,
            _memory: commands.memory,
            _fences: commands.fences,
        });
    }

    /// Makes the GPU wait for a fence.
    pub fn wait_fence(&mut self, fence: &Fence) {
        // SAFETY: the fence has a stable address and is valid for the call.
        unsafe { sys::dkQueueWaitFence(self.inner.raw, fence.raw_ptr()) };
    }

    /// Makes the GPU signal a fence.
    pub fn signal_fence(&mut self, fence: &Fence, flush: bool) {
        // SAFETY: the fence has a stable address and is valid for the call.
        unsafe {
            sys::dkQueueSignalFence(self.inner.raw, fence.signal_ptr(&self.inner.device), flush)
        };
    }

    /// Flushes pending work to the GPU.
    pub fn flush(&mut self) {
        unsafe { sys::dkQueueFlush(self.inner.raw) };
    }

    /// Waits for all queued work to finish.
    pub fn wait_idle(&mut self) {
        unsafe { sys::dkQueueWaitIdle(self.inner.raw) };
        self.in_flight.clear();
    }

    /// Acquires the next image from a swapchain and returns its slot.
    pub fn acquire_image(&mut self, swapchain: &Swapchain) -> i32 {
        // SAFETY: both objects are live for the call.
        unsafe { sys::dkQueueAcquireImage(self.inner.raw, swapchain.raw()) }
    }

    /// Presents an image slot of a swapchain.
    ///
    /// # Panics
    ///
    /// Panics if the swapchain has no image `slot`.
    pub fn present_image(&mut self, swapchain: &Swapchain, slot: i32) {
        assert!(
            usize::try_from(slot).is_ok_and(|slot| slot < swapchain.image_count()),
            "image slot is out of range"
        );
        // SAFETY: both objects are live for the call.
        unsafe { sys::dkQueuePresentImage(self.inner.raw, swapchain.raw(), slot) };
    }
}

impl Drop for Queue {
    fn drop(&mut self) {
        // The fields drop after this, so the GPU is idle before the queue
        // lets go of the resources in `in_flight`.
        self.wait_idle();
    }
}
