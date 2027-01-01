//! Command buffer wrapper.

use crate::device::{Device, DeviceInner, Fence, Variable};
use crate::enums::*;
use crate::error::{Error, Result};
use crate::flags::define_flags;
use crate::image::{Image, ImageView};
use crate::memory::{BufferSlice, MemBlock, MemBlockInner};
use crate::queue::QueueInner;
use crate::shader::Shader;
use crate::state::*;
use alloc::rc::{Rc, Weak};
use alloc::vec::Vec;
use core::cell::RefCell;
use core::marker::PhantomData;
use core::mem;
use deko3d_sys as sys;

define_flags! {
    /// A set of shader stages.
    pub struct StageFlags {
        /// Vertex shader.
        VERTEX = sys::DkStageFlag_Vertex;
        /// Tessellation control shader.
        TESS_CTRL = sys::DkStageFlag_TessCtrl;
        /// Tessellation evaluation shader.
        TESS_EVAL = sys::DkStageFlag_TessEval;
        /// Geometry shader.
        GEOMETRY = sys::DkStageFlag_Geometry;
        /// Fragment shader.
        FRAGMENT = sys::DkStageFlag_Fragment;
        /// Compute shader.
        COMPUTE = sys::DkStageFlag_Compute;
        /// Every stage except compute.
        GRAPHICS = sys::DkStageFlag_GraphicsMask;
    }
}

define_flags! {
    /// GPU caches that a barrier clears.
    pub struct InvalidateFlags {
        /// Image cache.
        IMAGE = sys::DkInvalidateFlags_Image;
        /// Shader code, uniform and global caches.
        SHADER = sys::DkInvalidateFlags_Shader;
        /// Descriptor caches.
        DESCRIPTORS = sys::DkInvalidateFlags_Descriptors;
        /// Zcull state.
        ZCULL = sys::DkInvalidateFlags_Zcull;
        /// Level 2 cache.
        L2_CACHE = sys::DkInvalidateFlags_L2Cache;
    }
}

define_flags! {
    /// Options for copies and blits.
    pub struct BlitFlags {
        /// Mirrors the X axis.
        FLIP_X = sys::DkBlitFlag_FlipX;
        /// Mirrors the Y axis.
        FLIP_Y = sys::DkBlitFlag_FlipY;
        /// Mirrors the Z axis.
        FLIP_Z = sys::DkBlitFlag_FlipZ;
        /// Uses the nearest pixel when scaling (the default).
        FILTER_NEAREST = sys::DkBlitFlag_FilterNearest;
        /// Blends neighboring pixels when scaling.
        FILTER_LINEAR = sys::DkBlitFlag_FilterLinear;
        /// Skips pixels with zero alpha.
        MODE_ALPHA_MASK = sys::DkBlitFlag_ModeAlphaMask;
        /// Blends by alpha.
        MODE_ALPHA_BLEND = sys::DkBlitFlag_ModeAlphaBlend;
        /// Multiplies by the blit factor.
        MODE_PREMULT_BLIT = sys::DkBlitFlag_ModePremultBlit;
        /// Blends with premultiplied alpha.
        MODE_PREMULT_BLEND = sys::DkBlitFlag_ModePremultBlend;
    }
}

/// How image data is laid out in a buffer.
#[derive(Clone)]
pub struct CopyBuffer {
    /// The bytes to copy from or to.
    pub buffer: BufferSlice,
    /// Bytes from one row of blocks to the next, or 0 for no gaps.
    pub row_stride: u32,
    /// Bytes from one layer to the next, or 0 for no gaps.
    pub layer_stride: u32,
}

impl From<BufferSlice> for CopyBuffer {
    fn from(buffer: BufferSlice) -> Self {
        Self {
            buffer,
            row_stride: 0,
            layer_stride: 0,
        }
    }
}

impl CopyBuffer {
    #[track_caller]
    fn check(&self, format: ImageFormat, rect: &ImageRect) -> sys::DkCopyBuf {
        let (block_w, block_h, block_size) = format.block();
        let row = u64::from(rect.width.div_ceil(block_w)) * u64::from(block_size);
        let rows = u64::from(rect.height.div_ceil(block_h));
        let row_stride = match self.row_stride {
            0 => row,
            stride => u64::from(stride),
        };
        let layer_stride = match self.layer_stride {
            0 => row_stride.saturating_mul(rows),
            stride => u64::from(stride),
        };
        let size = (u64::from(rect.depth) - 1)
            .saturating_mul(layer_stride)
            .saturating_add((rows - 1).saturating_mul(row_stride))
            .saturating_add(row);
        assert!(
            size <= u64::from(self.buffer.size()),
            "the buffer is too small for the copy"
        );
        sys::DkCopyBuf {
            addr: self.buffer.gpu_addr(),
            rowLength: self.row_stride,
            imageHeight: self.layer_stride,
        }
    }
}

/// One submission of a command list to a queue.
pub(crate) struct Submission {
    queue: Weak<QueueInner>,
    fence: Fence,
}

impl Submission {
    pub(crate) fn new(queue: Weak<QueueInner>, fence: Fence) -> Self {
        Self { queue, fence }
    }

    /// Returns whether the GPU has finished, without waiting.
    pub(crate) fn is_done(&self) -> bool {
        // Dropping a queue waits for all of its work.
        self.queue.strong_count() == 0 || self.fence.wait(0).is_ok()
    }

    fn wait(&self) {
        if self.is_done() {
            return;
        }
        if let Some(queue) = self.queue.upgrade() {
            // The fence never fires while its command is still unsent.
            queue.flush();
            self.fence
                .wait(-1)
                .expect("the GPU stopped before it finished a command list");
        }
    }
}

/// The deko3d command buffer, shared with command buffers that call its lists.
pub(crate) struct CmdBufInner {
    raw: sys::DkCmdBuf,
    submissions: RefCell<Vec<Rc<Submission>>>,
    device: Rc<DeviceInner>,
}

impl CmdBufInner {
    pub(crate) fn track(&self, submission: &Rc<Submission>) {
        let mut submissions = self.submissions.borrow_mut();
        submissions.retain(|old| !old.is_done());
        submissions.push(Rc::clone(submission));
    }
}

impl Drop for CmdBufInner {
    fn drop(&mut self) {
        // SAFETY: this value owns the command buffer.
        unsafe { sys::dkCmdBufDestroy(self.raw) };
    }
}

/// A recorded command list.
///
/// Submit it with [`Queue::submit_commands`](crate::Queue::submit_commands) or
/// call it from another buffer with [`CmdBuf::call_list`]. It keeps the
/// resources it uses alive.
pub struct CmdList<'a> {
    handle: usize,
    pub(crate) memory: Vec<Rc<MemBlockInner>>,
    pub(crate) fences: Vec<Fence>,
    /// The buffers that hold this list and the lists it calls.
    pub(crate) buffers: Vec<Rc<CmdBufInner>>,
    _borrow: PhantomData<&'a CmdBuf>,
}

impl CmdList<'_> {
    pub(crate) fn handle(&self) -> usize {
        self.handle
    }
}

impl core::fmt::Debug for CmdList<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("CmdList").field(&self.handle).finish()
    }
}

/// A deko3d command buffer.
///
/// Add memory with [`add_memory`](Self::add_memory), record commands, then
/// turn them into a [`CmdList`] with [`finish_list`](Self::finish_list).
///
/// Recorded commands keep their buffers, images and shaders alive. Two things
/// are up to you, because the GPU decides what to access while it runs: images
/// that shaders reach through descriptors (see
/// [`keep_image_alive`](Self::keep_image_alive)), and the addresses that a
/// shader computes itself. Mistakes there can only reach GPU memory blocks.
pub struct CmdBuf {
    inner: Rc<CmdBufInner>,
    command_memory: Vec<Rc<MemBlockInner>>,
    fences: Vec<Fence>,
    memory: Vec<Rc<MemBlockInner>>,
    called: Vec<Rc<CmdBufInner>>,
    // Size of the bound index buffer in indices.
    index_count: u64,
    capturing: bool,
}

fn retain(list: &mut Vec<Rc<MemBlockInner>>, mem: &Rc<MemBlockInner>) {
    if !list.iter().any(|old| Rc::ptr_eq(old, mem)) {
        list.push(Rc::clone(mem));
    }
}

#[track_caller]
fn check_slots(first: u32, count: usize, limit: u32) -> u32 {
    let count = u32::try_from(count).unwrap_or(u32::MAX);
    assert!(
        first.checked_add(count).is_some_and(|end| end <= limit),
        "binding {first} + {count} is over the limit of {limit}"
    );
    count
}

impl CmdBuf {
    /// Creates a command buffer for `device`.
    ///
    /// Calls `dkCmdBufMakerDefaults` and `dkCmdBufCreate`.
    pub fn new(device: &Device) -> Result<Self> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut maker: sys::DkCmdBufMaker = unsafe { mem::zeroed() };
        // SAFETY: `maker` is writable and the device is alive.
        unsafe { sys::deko3d_inline_dkCmdBufMakerDefaults(&mut maker, device.raw()) };
        // SAFETY: the maker only holds deko3d's defaults.
        unsafe { Self::from_maker(device, &maker) }
    }

    /// Creates a command buffer from a raw maker, for example to add memory
    /// from a callback.
    ///
    /// # Safety
    ///
    /// `maker.device` must be `device`. The callback must follow the deko3d
    /// documentation, and its user data and the memory it adds must stay valid
    /// until the command buffer is dropped and the GPU is done with it.
    pub unsafe fn from_maker(device: &Device, maker: &sys::DkCmdBufMaker) -> Result<Self> {
        // SAFETY: guaranteed by the caller.
        let raw = unsafe { sys::dkCmdBufCreate(maker) };
        if raw.is_null() {
            return Err(Error::CreationFailed);
        }
        Ok(Self {
            inner: Rc::new(CmdBufInner {
                raw,
                submissions: RefCell::new(Vec::new()),
                device: device.keepalive(),
            }),
            command_memory: Vec::new(),
            fences: Vec::new(),
            memory: Vec::new(),
            called: Vec::new(),
            index_count: 0,
            capturing: false,
        })
    }

    /// Adds command memory from `mem` to this command buffer.
    ///
    /// Do not use the range for anything else. Calls `dkCmdBufAddMemory`.
    ///
    /// # Panics
    ///
    /// Panics if the range is outside `mem`, if `offset` or `size` is not a
    /// multiple of 4, or if the CPU cannot access `mem`.
    pub fn add_memory(&mut self, mem: &MemBlock, offset: u32, size: u32) {
        let end = offset
            .checked_add(size)
            .expect("command memory range overflow");
        assert!(
            end <= mem.size(),
            "command memory range is outside the block"
        );
        assert!(
            offset % sys::DK_CMDMEM_ALIGNMENT == 0 && size % sys::DK_CMDMEM_ALIGNMENT == 0,
            "command memory must be aligned to 4 bytes"
        );
        let inner = mem.keepalive();
        assert!(
            !inner.cpu_addr().is_null(),
            "the CPU must be able to access command memory"
        );
        retain(&mut self.command_memory, &inner);
        // SAFETY: the range is inside a block that this value keeps alive.
        unsafe { sys::dkCmdBufAddMemory(self.inner.raw, mem.raw(), offset, size) };
    }

    /// Finishes the current command list.
    ///
    /// Calls `dkCmdBufFinishList`.
    ///
    /// # Panics
    ///
    /// Panics inside [`capture_cmds`](Self::capture_cmds).
    pub fn finish_list(&mut self) -> CmdList<'_> {
        assert!(
            !self.capturing,
            "cannot finish a list while capturing commands"
        );
        // SAFETY: this value owns the command buffer.
        let handle = unsafe { sys::dkCmdBufFinishList(self.inner.raw) };
        let mut memory = self.command_memory.clone();
        memory.extend(self.memory.iter().cloned());
        let mut buffers = self.called.clone();
        buffers.push(Rc::clone(&self.inner));
        CmdList {
            handle,
            memory,
            fences: self.fences.clone(),
            buffers,
            _borrow: PhantomData,
        }
    }

    /// Clears the command buffer so that it can be recorded again.
    ///
    /// If the GPU is still running a list from this buffer, this waits until
    /// it has finished. Record into another `CmdBuf` to avoid the wait. Calls
    /// `dkCmdBufClear`.
    ///
    /// # Panics
    ///
    /// Panics if another command buffer called a list from this one and has
    /// not been cleared or dropped, or inside
    /// [`capture_cmds`](Self::capture_cmds).
    pub fn clear(&mut self) {
        assert!(!self.capturing, "cannot clear while capturing commands");
        assert!(
            Rc::strong_count(&self.inner) == 1,
            "another command buffer still calls a list from this one"
        );
        for submission in self.inner.submissions.take() {
            submission.wait();
        }
        // SAFETY: the GPU is done with every list of this buffer, and no other
        // buffer refers to one.
        unsafe { sys::dkCmdBufClear(self.inner.raw) };
        self.memory.clear();
        self.fences.clear();
        self.called.clear();
        self.index_count = 0;
    }

    /// Keeps an image alive until the GPU has finished the recorded commands.
    ///
    /// Use this for images that shaders reach through descriptors.
    pub fn keep_image_alive(&mut self, image: &Image) {
        retain(&mut self.memory, image.mem());
    }

    /// Captures the commands recorded by `f` into `storage`.
    ///
    /// Calls `dkCmdBufBeginCaptureCmds` and `dkCmdBufEndCaptureCmds` around
    /// `f`. Returns the number of captured words.
    ///
    /// # Panics
    ///
    /// Panics if `storage` is empty or a capture is already active.
    pub fn capture_cmds<F: FnOnce(&mut Self)>(&mut self, storage: &mut [u32], f: F) -> u32 {
        assert!(
            !storage.is_empty(),
            "command capture storage must not be empty"
        );
        assert!(!self.capturing, "a capture is already active");
        let len = u32::try_from(storage.len()).unwrap_or(u32::MAX);
        // `f` could swap `self` with another buffer, so hold on to this one.
        let inner = Rc::clone(&self.inner);
        self.capturing = true;
        // SAFETY: `storage` is borrowed for this whole function, so it stays
        // valid until the capture ends below.
        unsafe { sys::dkCmdBufBeginCaptureCmds(inner.raw, storage.as_mut_ptr(), len) };
        f(self);
        // SAFETY: the capture was started above and `inner` is still alive.
        let words = unsafe { sys::dkCmdBufEndCaptureCmds(inner.raw) };
        self.capturing = false;
        words
    }

    /// Replays captured command words.
    ///
    /// Calls `dkCmdBufReplayCmds`.
    ///
    /// # Safety
    ///
    /// `words` must come from [`capture_cmds`](Self::capture_cmds) on a command
    /// buffer of the same device, and every resource that those commands use
    /// must stay alive until the GPU is done. Other words make the GPU run
    /// arbitrary commands.
    pub unsafe fn replay_cmds(&mut self, words: &[u32]) {
        // SAFETY: caller guarantees `words` are valid captured commands and
        // stay valid for the call.
        unsafe { sys::dkCmdBufReplayCmds(self.inner.raw, words.as_ptr(), words.len() as u32) };
    }

    /// Runs a list from another command buffer.
    ///
    /// Until this buffer is cleared or dropped, the other buffer stays alive
    /// and cannot be cleared. Calls `dkCmdBufCallList`.
    pub fn call_list(&mut self, list: CmdList<'_>) {
        // SAFETY: `called` keeps the buffer that holds the list alive, and
        // `clear` refuses to reuse its memory.
        unsafe { sys::dkCmdBufCallList(self.inner.raw, list.handle()) };
        for mem in &list.memory {
            retain(&mut self.memory, mem);
        }
        self.fences.extend(list.fences);
        for buffer in list.buffers {
            if !self.called.iter().any(|old| Rc::ptr_eq(old, &buffer)) {
                self.called.push(buffer);
            }
        }
    }

    /// Makes the GPU wait for a fence.
    ///
    /// The command list stores the fence address. This command buffer keeps a
    /// clone of the fence alive until the command buffer is dropped.
    pub fn wait_fence(&mut self, fence: &Fence) {
        self.fences.push(fence.clone());
        // SAFETY: `fence` has a stable heap address and its clone keeps it
        // alive while the command buffer exists.
        unsafe { sys::dkCmdBufWaitFence(self.inner.raw, fence.raw_ptr()) };
    }

    /// Makes the GPU signal a fence.
    ///
    /// The command list stores the fence address. This command buffer keeps a
    /// clone of the fence alive until the command buffer is dropped.
    pub fn signal_fence(&mut self, fence: &Fence, flush: bool) {
        self.fences.push(fence.clone());
        // SAFETY: `fence` has a stable heap address and its clone keeps it
        // alive while the command buffer exists.
        unsafe {
            sys::dkCmdBufSignalFence(self.inner.raw, fence.signal_ptr(&self.inner.device), flush)
        };
    }

    /// Makes the GPU wait for a variable.
    pub fn wait_variable(&mut self, variable: &Variable, op: VarCompareOp, value: u32) {
        retain(&mut self.memory, variable.keepalive());
        // SAFETY: `memory` keeps the variable's block alive.
        unsafe { sys::dkCmdBufWaitVariable(self.inner.raw, variable.raw(), op.raw(), value) };
    }

    /// Makes the GPU signal a variable.
    pub fn signal_variable(
        &mut self,
        variable: &Variable,
        op: VarOp,
        value: u32,
        pos: PipelinePos,
    ) {
        retain(&mut self.memory, variable.keepalive());
        // SAFETY: `memory` keeps the variable's block alive.
        unsafe {
            sys::dkCmdBufSignalVariable(self.inner.raw, variable.raw(), op.raw(), value, pos.raw())
        };
    }

    /// Inserts a barrier.
    pub fn barrier(&mut self, mode: Barrier, invalidate: InvalidateFlags) {
        unsafe { sys::dkCmdBufBarrier(self.inner.raw, mode.raw(), invalidate.bits()) };
    }

    /// Binds shaders for the stages in `stages`.
    ///
    /// # Panics
    ///
    /// Panics if `shaders` has more than 6 entries.
    pub fn bind_shaders(&mut self, stages: StageFlags, shaders: &[&Shader]) {
        assert!(shaders.len() <= 6, "too many shader stages");
        let mut ptrs = [core::ptr::null(); 6];
        for (slot, shader) in ptrs.iter_mut().zip(shaders) {
            *slot = shader.raw() as *const sys::DkShader;
            retain(&mut self.memory, shader.keepalive());
        }
        // SAFETY: `ptrs` holds valid shader pointers for `shaders.len()`
        // entries.
        unsafe {
            sys::dkCmdBufBindShaders(
                self.inner.raw,
                stages.bits(),
                ptrs.as_ptr(),
                shaders.len() as u32,
            )
        };
    }

    /// Binds uniform buffers to consecutive slots, starting at `first_id`.
    ///
    /// # Panics
    ///
    /// Panics if a slot is 16 or more, or if a buffer is larger than 64 KiB or
    /// not aligned to 256 bytes.
    pub fn bind_uniform_buffers(&mut self, stage: Stage, first_id: u32, buffers: &[&BufferSlice]) {
        let count = check_slots(first_id, buffers.len(), sys::DK_NUM_UNIFORM_BUFS);
        let mut extents =
            [sys::DkBufExtents { addr: 0, size: 0 }; sys::DK_NUM_UNIFORM_BUFS as usize];
        for (slot, buffer) in extents.iter_mut().zip(buffers) {
            buffer.require(sys::DK_UNIFORM_BUF_ALIGNMENT, 0);
            assert!(
                buffer.size() <= sys::DK_UNIFORM_BUF_MAX_SIZE,
                "the uniform buffer is too large"
            );
            retain(&mut self.memory, buffer.keepalive());
            *slot = buffer.extents();
        }
        // SAFETY: `extents` holds `count` entries, and `memory` keeps their
        // blocks alive.
        unsafe {
            sys::dkCmdBufBindUniformBuffers(
                self.inner.raw,
                stage.raw(),
                first_id,
                extents.as_ptr(),
                count,
            )
        };
    }

    /// Binds one uniform buffer.
    ///
    /// Panics like [`bind_uniform_buffers`](Self::bind_uniform_buffers).
    pub fn bind_uniform_buffer(&mut self, stage: Stage, id: u32, buffer: &BufferSlice) {
        self.bind_uniform_buffers(stage, id, &[buffer]);
    }

    /// Binds storage buffers to consecutive slots, starting at `first_id`.
    ///
    /// # Panics
    ///
    /// Panics if a slot is 16 or more, or a buffer is not aligned to 16 bytes.
    pub fn bind_storage_buffers(&mut self, stage: Stage, first_id: u32, buffers: &[&BufferSlice]) {
        let count = check_slots(first_id, buffers.len(), sys::DK_NUM_STORAGE_BUFS);
        let mut extents =
            [sys::DkBufExtents { addr: 0, size: 0 }; sys::DK_NUM_STORAGE_BUFS as usize];
        for (slot, buffer) in extents.iter_mut().zip(buffers) {
            buffer.require(16, 0);
            retain(&mut self.memory, buffer.keepalive());
            *slot = buffer.extents();
        }
        // SAFETY: `extents` holds `count` entries, and `memory` keeps their
        // blocks alive.
        unsafe {
            sys::dkCmdBufBindStorageBuffers(
                self.inner.raw,
                stage.raw(),
                first_id,
                extents.as_ptr(),
                count,
            )
        };
    }

    /// Binds one storage buffer.
    ///
    /// Panics like [`bind_storage_buffers`](Self::bind_storage_buffers).
    pub fn bind_storage_buffer(&mut self, stage: Stage, id: u32, buffer: &BufferSlice) {
        self.bind_storage_buffers(stage, id, &[buffer]);
    }

    /// Binds textures.
    pub fn bind_textures(&mut self, stage: Stage, first_id: u32, handles: &[u32]) {
        let count = check_slots(first_id, handles.len(), sys::DK_NUM_TEXTURE_BINDINGS);
        // SAFETY: `count` is the length of `handles`.
        unsafe {
            sys::dkCmdBufBindTextures(
                self.inner.raw,
                stage.raw(),
                first_id,
                handles.as_ptr(),
                count,
            )
        };
    }

    /// Binds one texture.
    pub fn bind_texture(&mut self, stage: Stage, id: u32, handle: u32) {
        self.bind_textures(stage, id, &[handle]);
    }

    /// Binds images.
    pub fn bind_images(&mut self, stage: Stage, first_id: u32, handles: &[u32]) {
        let count = check_slots(first_id, handles.len(), sys::DK_NUM_IMAGE_BINDINGS);
        // SAFETY: `count` is the length of `handles`.
        unsafe {
            sys::dkCmdBufBindImages(
                self.inner.raw,
                stage.raw(),
                first_id,
                handles.as_ptr(),
                count,
            )
        };
    }

    /// Binds one image.
    pub fn bind_image(&mut self, stage: Stage, id: u32, handle: u32) {
        self.bind_images(stage, id, &[handle]);
    }

    /// Binds a buffer of [`ImageDescriptor`](crate::ImageDescriptor)s.
    ///
    /// Panics if the buffer is not aligned to 32 bytes or is too small.
    pub fn bind_image_descriptor_set(&mut self, buffer: &BufferSlice, count: u32) {
        buffer.require(32, count.saturating_mul(32));
        retain(&mut self.memory, buffer.keepalive());
        // SAFETY: the buffer holds `count` descriptors and is kept alive.
        unsafe { sys::dkCmdBufBindImageDescriptorSet(self.inner.raw, buffer.gpu_addr(), count) };
    }

    /// Binds a buffer of [`SamplerDescriptor`](crate::SamplerDescriptor)s.
    ///
    /// Panics if the buffer is not aligned to 32 bytes or is too small.
    pub fn bind_sampler_descriptor_set(&mut self, buffer: &BufferSlice, count: u32) {
        buffer.require(32, count.saturating_mul(32));
        retain(&mut self.memory, buffer.keepalive());
        // SAFETY: the buffer holds `count` descriptors and is kept alive.
        unsafe { sys::dkCmdBufBindSamplerDescriptorSet(self.inner.raw, buffer.gpu_addr(), count) };
    }

    /// Binds color render targets and an optional depth target.
    ///
    /// # Panics
    ///
    /// Panics if `color_targets` has more than 8 entries.
    pub fn bind_render_targets(
        &mut self,
        color_targets: &[&ImageView],
        depth_target: Option<&ImageView>,
    ) {
        assert!(
            color_targets.len() <= sys::DK_MAX_RENDER_TARGETS as usize,
            "too many render targets"
        );
        let mut ptrs = [core::ptr::null(); sys::DK_MAX_RENDER_TARGETS as usize];
        for (slot, view) in ptrs.iter_mut().zip(color_targets) {
            *slot = view.raw() as *const sys::DkImageView;
            retain(&mut self.memory, view.mem());
        }
        if let Some(view) = depth_target {
            retain(&mut self.memory, view.mem());
        }
        let depth = depth_target
            .map(|view| view.raw() as *const sys::DkImageView)
            .unwrap_or(core::ptr::null());
        // SAFETY: `ptrs` holds valid view pointers for the given length.
        unsafe {
            sys::dkCmdBufBindRenderTargets(
                self.inner.raw,
                ptrs.as_ptr(),
                color_targets.len() as u32,
                depth,
            )
        };
    }

    /// Binds one color render target and an optional depth target.
    pub fn bind_render_target(
        &mut self,
        color_target: &ImageView,
        depth_target: Option<&ImageView>,
    ) {
        self.bind_render_targets(&[color_target], depth_target);
    }

    /// Binds a rasterizer state.
    pub fn bind_rasterizer_state(&mut self, state: &RasterizerState) {
        // SAFETY: `state` is readable and the command buffer is open.
        unsafe { sys::dkCmdBufBindRasterizerState(self.inner.raw, &state.0) };
    }

    /// Binds a multisample state.
    pub fn bind_multisample_state(&mut self, state: &MultisampleState) {
        // SAFETY: `state` is readable and the command buffer is open.
        unsafe { sys::dkCmdBufBindMultisampleState(self.inner.raw, &state.0) };
    }

    /// Binds a color state.
    pub fn bind_color_state(&mut self, state: &ColorState) {
        // SAFETY: `state` is readable and the command buffer is open.
        unsafe { sys::dkCmdBufBindColorState(self.inner.raw, &state.0) };
    }

    /// Binds a color write state.
    pub fn bind_color_write_state(&mut self, state: &ColorWriteState) {
        // SAFETY: `state` is readable and the command buffer is open.
        unsafe { sys::dkCmdBufBindColorWriteState(self.inner.raw, &state.0) };
    }

    /// Binds blend states starting at `first_id`.
    pub fn bind_blend_states(&mut self, first_id: u32, states: &[BlendState]) {
        let count = check_slots(first_id, states.len(), 8);
        // SAFETY: `count` is the length of `states`, which has the C layout.
        unsafe {
            sys::dkCmdBufBindBlendStates(self.inner.raw, first_id, states.as_ptr().cast(), count)
        };
    }

    /// Binds one blend state.
    pub fn bind_blend_state(&mut self, id: u32, state: &BlendState) {
        self.bind_blend_states(id, core::slice::from_ref(state));
    }

    /// Binds a depth stencil state.
    pub fn bind_depth_stencil_state(&mut self, state: &DepthStencilState) {
        // SAFETY: `state` is readable and the command buffer is open.
        unsafe { sys::dkCmdBufBindDepthStencilState(self.inner.raw, &state.0) };
    }

    /// Binds vertex attribute states.
    pub fn bind_vtx_attrib_state(&mut self, states: &[VertexAttribState]) {
        let count = check_slots(0, states.len(), sys::DK_MAX_VERTEX_ATTRIBS);
        // SAFETY: `count` is the length of `states`, which has the C layout.
        unsafe { sys::dkCmdBufBindVtxAttribState(self.inner.raw, states.as_ptr().cast(), count) };
    }

    /// Binds vertex buffer states.
    pub fn bind_vtx_buffer_state(&mut self, states: &[VertexBufferState]) {
        let count = check_slots(0, states.len(), sys::DK_MAX_VERTEX_BUFFERS);
        // SAFETY: `count` is the length of `states`, which has the C layout.
        unsafe { sys::dkCmdBufBindVtxBufferState(self.inner.raw, states.as_ptr().cast(), count) };
    }

    /// Binds vertex buffers to consecutive slots, starting at `first_id`.
    ///
    /// # Panics
    ///
    /// Panics if a slot is 16 or more.
    pub fn bind_vtx_buffers(&mut self, first_id: u32, buffers: &[&BufferSlice]) {
        let count = check_slots(first_id, buffers.len(), sys::DK_MAX_VERTEX_BUFFERS);
        let mut extents =
            [sys::DkBufExtents { addr: 0, size: 0 }; sys::DK_MAX_VERTEX_BUFFERS as usize];
        for (slot, buffer) in extents.iter_mut().zip(buffers) {
            retain(&mut self.memory, buffer.keepalive());
            *slot = buffer.extents();
        }
        // SAFETY: `extents` holds `count` entries, and `memory` keeps their
        // blocks alive.
        unsafe { sys::dkCmdBufBindVtxBuffers(self.inner.raw, first_id, extents.as_ptr(), count) };
    }

    /// Binds one vertex buffer.
    ///
    /// Panics like [`bind_vtx_buffers`](Self::bind_vtx_buffers).
    pub fn bind_vtx_buffer(&mut self, id: u32, buffer: &BufferSlice) {
        self.bind_vtx_buffers(id, &[buffer]);
    }

    /// Binds the index buffer.
    ///
    /// # Panics
    ///
    /// Panics if the buffer is not aligned to the size of an index.
    pub fn bind_idx_buffer(&mut self, format: IndexFormat, buffer: &BufferSlice) {
        buffer.require(format.size(), 0);
        retain(&mut self.memory, buffer.keepalive());
        self.index_count = u64::from(buffer.size() / format.size());
        // SAFETY: `memory` keeps the buffer alive.
        unsafe { sys::dkCmdBufBindIdxBuffer(self.inner.raw, format.raw(), buffer.gpu_addr()) };
    }

    /// Sets viewports starting at `first_id`.
    pub fn set_viewports(&mut self, first_id: u32, viewports: &[Viewport]) {
        let count = check_slots(first_id, viewports.len(), sys::DK_NUM_VIEWPORTS);
        // SAFETY: `count` is the length of `viewports`, which has the C layout.
        unsafe {
            sys::dkCmdBufSetViewports(self.inner.raw, first_id, viewports.as_ptr().cast(), count)
        };
    }

    /// Sets viewport swizzles starting at `first_id`.
    pub fn set_viewport_swizzles(&mut self, first_id: u32, swizzles: &[ViewportSwizzle]) {
        let count = check_slots(first_id, swizzles.len(), sys::DK_NUM_VIEWPORTS);
        // SAFETY: `count` is the length of `swizzles`, which has the C layout.
        unsafe {
            sys::dkCmdBufSetViewportSwizzles(
                self.inner.raw,
                first_id,
                swizzles.as_ptr().cast(),
                count,
            )
        };
    }

    /// Sets the subpixel precision bias.
    pub fn set_subpixel_precision_bias(&mut self, x_bits: u32, y_bits: u32) {
        unsafe { sys::dkCmdBufSetSubpixelPrecisionBias(self.inner.raw, x_bits, y_bits) };
    }

    /// Sets scissor rectangles starting at `first_id`.
    pub fn set_scissors(&mut self, first_id: u32, scissors: &[Scissor]) {
        let count = check_slots(first_id, scissors.len(), sys::DK_NUM_SCISSORS);
        // SAFETY: `count` is the length of `scissors`, which has the C layout.
        unsafe {
            sys::dkCmdBufSetScissors(self.inner.raw, first_id, scissors.as_ptr().cast(), count)
        };
    }

    /// Sets the depth bias.
    pub fn set_depth_bias(&mut self, constant_factor: f32, clamp: f32, slope_factor: f32) {
        unsafe { sys::dkCmdBufSetDepthBias(self.inner.raw, constant_factor, clamp, slope_factor) };
    }

    /// Sets the point size.
    pub fn set_point_size(&mut self, size: f32) {
        unsafe { sys::dkCmdBufSetPointSize(self.inner.raw, size) };
    }

    /// Sets the line width.
    pub fn set_line_width(&mut self, width: f32) {
        unsafe { sys::dkCmdBufSetLineWidth(self.inner.raw, width) };
    }

    /// Configures line stipple.
    pub fn set_line_stipple(&mut self, enable: bool, factor: u32, pattern: u16) {
        unsafe { sys::dkCmdBufSetLineStipple(self.inner.raw, enable, factor, pattern) };
    }

    /// Sets the polygon stipple pattern.
    pub fn set_polygon_stipple(&mut self, pattern: &[u32; 32]) {
        // SAFETY: `pattern` has the 32 words that libnx reads.
        unsafe { sys::dkCmdBufSetPolygonStipple(self.inner.raw, pattern.as_ptr()) };
    }

    /// Enables or disables conservative rasterization.
    pub fn set_conservative_raster_enable(&mut self, enable: bool) {
        unsafe { sys::dkCmdBufSetConservativeRasterEnable(self.inner.raw, enable) };
    }

    /// Sets the conservative raster dilate.
    pub fn set_conservative_raster_dilate(&mut self, dilate: f32) {
        unsafe { sys::dkCmdBufSetConservativeRasterDilate(self.inner.raw, dilate) };
    }

    /// Sets the sample mask.
    pub fn set_sample_mask(&mut self, mask: u32) {
        unsafe { sys::dkCmdBufSetSampleMask(self.inner.raw, mask) };
    }

    /// Sets the coverage modulation table.
    pub fn set_coverage_modulation_table(&mut self, table: &[f32; 16]) {
        // SAFETY: `table` has the 16 values that libnx reads.
        unsafe { sys::dkCmdBufSetCoverageModulationTable(self.inner.raw, table.as_ptr()) };
    }

    /// Configures depth bounds.
    pub fn set_depth_bounds(&mut self, enable: bool, near: f32, far: f32) {
        unsafe { sys::dkCmdBufSetDepthBounds(self.inner.raw, enable, near, far) };
    }

    /// Sets the alpha reference value.
    pub fn set_alpha_ref(&mut self, reference: f32) {
        unsafe { sys::dkCmdBufSetAlphaRef(self.inner.raw, reference) };
    }

    /// Sets the blend constant color.
    pub fn set_blend_const(&mut self, red: f32, green: f32, blue: f32, alpha: f32) {
        unsafe { sys::dkCmdBufSetBlendConst(self.inner.raw, red, green, blue, alpha) };
    }

    /// Sets stencil state for a face.
    pub fn set_stencil(&mut self, face: Face, mask: u8, func_ref: u8, func_mask: u8) {
        unsafe { sys::dkCmdBufSetStencil(self.inner.raw, face.raw(), mask, func_ref, func_mask) };
    }

    /// Configures primitive restart.
    pub fn set_primitive_restart(&mut self, enable: bool, index: u32) {
        unsafe { sys::dkCmdBufSetPrimitiveRestart(self.inner.raw, enable, index) };
    }

    /// Sets the patch size.
    pub fn set_patch_size(&mut self, size: u32) {
        unsafe { sys::dkCmdBufSetPatchSize(self.inner.raw, size) };
    }

    /// Sets tessellation outer levels.
    pub fn set_tess_outer_levels(&mut self, l0: f32, l1: f32, l2: f32, l3: f32) {
        unsafe { sys::dkCmdBufSetTessOuterLevels(self.inner.raw, l0, l1, l2, l3) };
    }

    /// Sets tessellation inner levels.
    pub fn set_tess_inner_levels(&mut self, l0: f32, l1: f32) {
        unsafe { sys::dkCmdBufSetTessInnerLevels(self.inner.raw, l0, l1) };
    }

    /// Sets the tile size.
    pub fn set_tile_size(&mut self, width: u32, height: u32) {
        unsafe { sys::dkCmdBufSetTileSize(self.inner.raw, width, height) };
    }

    /// Performs a tiled cache operation.
    pub fn tiled_cache_op(&mut self, op: TiledCacheOp) {
        unsafe { sys::dkCmdBufTiledCacheOp(self.inner.raw, op.raw()) };
    }

    /// Clears a color target with a raw 16-byte value.
    pub fn clear_color(&mut self, target_id: u32, mask: ColorMask, data: &[u8; 16]) {
        // SAFETY: `data` has the 16 bytes that libnx reads.
        unsafe {
            sys::dkCmdBufClearColor(self.inner.raw, target_id, mask.bits(), data.as_ptr().cast())
        };
    }

    /// Clears a color target with floating point values.
    pub fn clear_color_float(
        &mut self,
        target_id: u32,
        mask: ColorMask,
        red: f32,
        green: f32,
        blue: f32,
        alpha: f32,
    ) {
        unsafe {
            sys::deko3d_inline_dkCmdBufClearColorFloat(
                self.inner.raw,
                target_id,
                mask.bits(),
                red,
                green,
                blue,
                alpha,
            )
        };
    }

    /// Clears a color target with unsigned integer values.
    pub fn clear_color_uint(
        &mut self,
        target_id: u32,
        mask: ColorMask,
        red: u32,
        green: u32,
        blue: u32,
        alpha: u32,
    ) {
        unsafe {
            sys::deko3d_inline_dkCmdBufClearColorUint(
                self.inner.raw,
                target_id,
                mask.bits(),
                red,
                green,
                blue,
                alpha,
            )
        };
    }

    /// Clears a color target with signed integer values.
    pub fn clear_color_sint(
        &mut self,
        target_id: u32,
        mask: ColorMask,
        red: i32,
        green: i32,
        blue: i32,
        alpha: i32,
    ) {
        unsafe {
            sys::deko3d_inline_dkCmdBufClearColorSint(
                self.inner.raw,
                target_id,
                mask.bits(),
                red,
                green,
                blue,
                alpha,
            )
        };
    }

    /// Clears depth and/or stencil.
    pub fn clear_depth_stencil(
        &mut self,
        clear_depth: bool,
        depth_value: f32,
        stencil_mask: u8,
        stencil_value: u8,
    ) {
        unsafe {
            sys::dkCmdBufClearDepthStencil(
                self.inner.raw,
                clear_depth,
                depth_value,
                stencil_mask,
                stencil_value,
            )
        };
    }

    /// Discards a color target.
    pub fn discard_color(&mut self, target_id: u32) {
        unsafe { sys::dkCmdBufDiscardColor(self.inner.raw, target_id) };
    }

    /// Discards the depth stencil target.
    pub fn discard_depth_stencil(&mut self) {
        unsafe { sys::dkCmdBufDiscardDepthStencil(self.inner.raw) };
    }

    /// Resolves depth values.
    pub fn resolve_depth_values(&mut self) {
        unsafe { sys::dkCmdBufResolveDepthValues(self.inner.raw) };
    }

    /// Draws non-indexed geometry.
    pub fn draw(
        &mut self,
        primitive: Primitive,
        vertex_count: u32,
        instance_count: u32,
        first_vertex: u32,
        first_instance: u32,
    ) {
        unsafe {
            sys::dkCmdBufDraw(
                self.inner.raw,
                primitive.raw(),
                vertex_count,
                instance_count,
                first_vertex,
                first_instance,
            )
        };
    }

    /// Draws non-indexed geometry from indirect data.
    pub fn draw_indirect(&mut self, primitive: Primitive, indirect: &BufferSlice) {
        indirect.require(4, 16);
        retain(&mut self.memory, indirect.keepalive());
        // SAFETY: `memory` keeps the buffer alive.
        unsafe { sys::dkCmdBufDrawIndirect(self.inner.raw, primitive.raw(), indirect.gpu_addr()) };
    }

    /// Draws indexed geometry.
    ///
    /// # Panics
    ///
    /// Panics if the indices are outside the buffer from
    /// [`bind_idx_buffer`](Self::bind_idx_buffer). Bind it in the same command
    /// buffer, after any [`clear`](Self::clear).
    pub fn draw_indexed(
        &mut self,
        primitive: Primitive,
        index_count: u32,
        instance_count: u32,
        first_index: u32,
        vertex_offset: i32,
        first_instance: u32,
    ) {
        assert!(
            u64::from(first_index) + u64::from(index_count) <= self.index_count,
            "the indices are outside the bound index buffer"
        );
        // SAFETY: the indices are inside the bound buffer.
        unsafe {
            sys::dkCmdBufDrawIndexed(
                self.inner.raw,
                primitive.raw(),
                index_count,
                instance_count,
                first_index,
                vertex_offset,
                first_instance,
            )
        };
    }

    /// Draws indexed geometry from indirect data.
    pub fn draw_indexed_indirect(&mut self, primitive: Primitive, indirect: &BufferSlice) {
        indirect.require(4, 20);
        retain(&mut self.memory, indirect.keepalive());
        // SAFETY: `memory` keeps the buffer alive.
        unsafe {
            sys::dkCmdBufDrawIndexedIndirect(self.inner.raw, primitive.raw(), indirect.gpu_addr())
        };
    }

    /// Dispatches a compute grid.
    pub fn dispatch_compute(&mut self, groups_x: u32, groups_y: u32, groups_z: u32) {
        unsafe { sys::dkCmdBufDispatchCompute(self.inner.raw, groups_x, groups_y, groups_z) };
    }

    /// Dispatches a compute grid from indirect data.
    pub fn dispatch_compute_indirect(&mut self, indirect: &BufferSlice) {
        indirect.require(4, 12);
        retain(&mut self.memory, indirect.keepalive());
        // SAFETY: `memory` keeps the buffer alive.
        unsafe { sys::dkCmdBufDispatchComputeIndirect(self.inner.raw, indirect.gpu_addr()) };
    }

    /// Writes `data` into a uniform buffer at `offset` while the GPU runs.
    ///
    /// # Panics
    ///
    /// Panics if the data does not fit in `buffer`, if `offset` or the length
    /// is not a multiple of 4, or if `buffer` is not a valid uniform buffer
    /// (see [`bind_uniform_buffers`](Self::bind_uniform_buffers)).
    pub fn push_constants(&mut self, buffer: &BufferSlice, offset: u32, data: &[u8]) {
        buffer.require(sys::DK_UNIFORM_BUF_ALIGNMENT, 0);
        assert!(
            buffer.size() <= sys::DK_UNIFORM_BUF_MAX_SIZE,
            "the uniform buffer is too large"
        );
        let len = check_push(buffer, offset, data);
        retain(&mut self.memory, buffer.keepalive());
        // SAFETY: the data fits in the buffer, which `memory` keeps alive.
        unsafe {
            sys::dkCmdBufPushConstants(
                self.inner.raw,
                buffer.gpu_addr(),
                buffer.size(),
                offset,
                len,
                data.as_ptr().cast(),
            )
        };
    }

    /// Writes `data` to the start of `buffer` while the GPU runs.
    ///
    /// # Panics
    ///
    /// Panics if the data does not fit in `buffer`, or if its length is not a
    /// multiple of 4.
    pub fn push_data(&mut self, buffer: &BufferSlice, data: &[u8]) {
        buffer.require(4, 0);
        let len = check_push(buffer, 0, data);
        retain(&mut self.memory, buffer.keepalive());
        // SAFETY: the data fits in the buffer, which `memory` keeps alive.
        unsafe {
            sys::dkCmdBufPushData(self.inner.raw, buffer.gpu_addr(), data.as_ptr().cast(), len)
        };
    }

    /// Copies all of `src` to the start of `dst`.
    ///
    /// # Panics
    ///
    /// Panics if `dst` is smaller than `src`.
    pub fn copy_buffer(&mut self, src: &BufferSlice, dst: &BufferSlice) {
        dst.require(1, src.size());
        retain(&mut self.memory, src.keepalive());
        retain(&mut self.memory, dst.keepalive());
        // SAFETY: both buffers hold `src.size()` bytes and are kept alive.
        unsafe {
            sys::dkCmdBufCopyBuffer(self.inner.raw, src.gpu_addr(), dst.gpu_addr(), src.size())
        };
    }

    /// Copies an image region to another image region.
    pub fn copy_image(
        &mut self,
        src_view: &ImageView,
        src_rect: &ImageRect,
        dst_view: &ImageView,
        dst_rect: &ImageRect,
        flags: BlitFlags,
    ) {
        src_view.check_rect(src_rect);
        dst_view.check_rect(dst_rect);
        retain(&mut self.memory, src_view.mem());
        retain(&mut self.memory, dst_view.mem());
        // SAFETY: both rectangles are inside their images, which are kept alive.
        unsafe {
            sys::dkCmdBufCopyImage(
                self.inner.raw,
                src_view.raw(),
                src_rect,
                dst_view.raw(),
                dst_rect,
                flags.bits(),
            )
        };
    }

    /// Blits an image region to another image region.
    pub fn blit_image(
        &mut self,
        src_view: &ImageView,
        src_rect: &ImageRect,
        dst_view: &ImageView,
        dst_rect: &ImageRect,
        flags: BlitFlags,
        factor: u32,
    ) {
        src_view.check_rect(src_rect);
        dst_view.check_rect(dst_rect);
        retain(&mut self.memory, src_view.mem());
        retain(&mut self.memory, dst_view.mem());
        // SAFETY: both rectangles are inside their images, which are kept alive.
        unsafe {
            sys::dkCmdBufBlitImage(
                self.inner.raw,
                src_view.raw(),
                src_rect,
                dst_view.raw(),
                dst_rect,
                flags.bits(),
                factor,
            )
        };
    }

    /// Resolves a multisample image into another image.
    pub fn resolve_image(&mut self, src_view: &ImageView, dst_view: &ImageView) {
        retain(&mut self.memory, src_view.mem());
        retain(&mut self.memory, dst_view.mem());
        // SAFETY: both images are kept alive.
        unsafe { sys::dkCmdBufResolveImage(self.inner.raw, src_view.raw(), dst_view.raw()) };
    }

    /// Copies a buffer to an image region.
    pub fn copy_buffer_to_image(
        &mut self,
        src: &CopyBuffer,
        dst_view: &ImageView,
        dst_rect: &ImageRect,
        flags: BlitFlags,
    ) {
        dst_view.check_rect(dst_rect);
        let raw = src.check(dst_view.format(), dst_rect);
        retain(&mut self.memory, src.buffer.keepalive());
        retain(&mut self.memory, dst_view.mem());
        // SAFETY: the copy is inside the buffer and the image, which are kept
        // alive.
        unsafe {
            sys::dkCmdBufCopyBufferToImage(
                self.inner.raw,
                &raw,
                dst_view.raw(),
                dst_rect,
                flags.bits(),
            )
        };
    }

    /// Copies an image region to a buffer.
    pub fn copy_image_to_buffer(
        &mut self,
        src_view: &ImageView,
        src_rect: &ImageRect,
        dst: &CopyBuffer,
        flags: BlitFlags,
    ) {
        src_view.check_rect(src_rect);
        let raw = dst.check(src_view.format(), src_rect);
        retain(&mut self.memory, src_view.mem());
        retain(&mut self.memory, dst.buffer.keepalive());
        // SAFETY: the copy is inside the buffer and the image, which are kept
        // alive.
        unsafe {
            sys::dkCmdBufCopyImageToBuffer(
                self.inner.raw,
                src_view.raw(),
                src_rect,
                &raw,
                flags.bits(),
            )
        };
    }

    /// Writes a hardware counter to a buffer: the value, then a timestamp, as
    /// two `u64`s.
    ///
    /// Panics if the buffer is not aligned to 16 bytes or smaller than that.
    pub fn report_counter(&mut self, counter: Counter, buffer: &BufferSlice) {
        buffer.require(16, 16);
        retain(&mut self.memory, buffer.keepalive());
        // SAFETY: the report fits in the buffer, which is kept alive.
        unsafe { sys::dkCmdBufReportCounter(self.inner.raw, counter.raw(), buffer.gpu_addr()) };
    }

    /// Writes `value` to a buffer when earlier work is done.
    ///
    /// Panics if the buffer is not aligned to 16 bytes or smaller than that.
    pub fn report_value(&mut self, value: u32, buffer: &BufferSlice) {
        buffer.require(16, 16);
        retain(&mut self.memory, buffer.keepalive());
        // SAFETY: the report fits in the buffer, which is kept alive.
        unsafe { sys::dkCmdBufReportValue(self.inner.raw, value, buffer.gpu_addr()) };
    }

    /// Resets a hardware counter.
    pub fn reset_counter(&mut self, counter: Counter) {
        unsafe { sys::dkCmdBufResetCounter(self.inner.raw, counter.raw()) };
    }
}

#[track_caller]
fn check_push(buffer: &BufferSlice, offset: u32, data: &[u8]) -> u32 {
    assert!(
        offset % 4 == 0 && data.len() % 4 == 0,
        "pushed data must be a multiple of 4 bytes"
    );
    let end = u64::from(offset) + data.len() as u64;
    assert!(
        end <= u64::from(buffer.size()),
        "pushed data does not fit in the buffer"
    );
    data.len() as u32
}
