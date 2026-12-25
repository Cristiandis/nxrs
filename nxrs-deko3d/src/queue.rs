//! GPU queue wrapper.

use crate::cmdbuf::CmdList;
use crate::memory::MemBlockInner;
use crate::device::{Device, DeviceInner, Fence};
use crate::error::{Error, Result};
use crate::flags::define_flags;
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
    raw: sys::DkQueue,
    memory: Vec<Rc<MemBlockInner>>,
    fences: Vec<Fence>,
    _device: Rc<DeviceInner>,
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
            raw,
            memory: Vec::new(),
            fences: Vec::new(),
            _device: device.keepalive(),
        })
    }

    /// Returns whether the queue is in an error state.
    pub fn is_in_error_state(&self) -> bool {
        unsafe { sys::dkQueueIsInErrorState(self.raw) }
    }

    /// Submits a command list.
    ///
    /// The list's memory and fences are kept alive by this queue until it
    /// becomes idle, so the command buffer need not outlive submission.
    pub fn submit_commands(&mut self, commands: CmdList<'_>) {
        let handle = commands.handle();
        self.memory.extend(commands.memory);
        self.fences.extend(commands.fences);
        // record.
        unsafe { sys::dkQueueSubmitCommands(self.raw, handle) };
    }

    /// Makes the GPU wait for a fence.
    pub fn wait_fence(&mut self, fence: &Fence) {
        // SAFETY: the fence has a stable address and is valid for the call.
        unsafe { sys::dkQueueWaitFence(self.raw, fence.raw_ptr()) };
    }

    /// Makes the GPU signal a fence.
    pub fn signal_fence(&mut self, fence: &Fence, flush: bool) {
        // SAFETY: the fence has a stable address and is valid for the call.
        unsafe { sys::dkQueueSignalFence(self.raw, fence.raw_ptr(), flush) };
    }

    /// Flushes pending work to the GPU.
    pub fn flush(&mut self) {
        unsafe { sys::dkQueueFlush(self.raw) };
    }

    /// Waits for all queued work to finish.
    pub fn wait_idle(&mut self) {
        unsafe { sys::dkQueueWaitIdle(self.raw) };
        self.memory.clear();
        self.fences.clear();
    }

    /// Acquires the next image from a swapchain.
    pub fn acquire_image(&mut self, swapchain: &Swapchain) -> i32 {
        // SAFETY: both objects are live for the call.
        unsafe { sys::dkQueueAcquireImage(self.raw, swapchain.raw()) }
    }

    /// Presents an image slot of a swapchain.
    pub fn present_image(&mut self, swapchain: &Swapchain, slot: i32) {
        // SAFETY: both objects are live for the call.
        unsafe { sys::dkQueuePresentImage(self.raw, swapchain.raw(), slot) };
    }
}

impl Drop for Queue {
    fn drop(&mut self) {
        // Wait for the queue so that in-flight work does not use resources
        // that the application destroys after this queue.
        unsafe {
            sys::dkQueueWaitIdle(self.raw);
            sys::dkQueueDestroy(self.raw);
        }
    }
}
