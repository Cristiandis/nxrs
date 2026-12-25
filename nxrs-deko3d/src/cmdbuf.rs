//! Command buffer wrapper.

use crate::device::{Device, DeviceInner, Fence, Variable};
use crate::error::{Error, Result};
use crate::image::ImageView;
use crate::memory::{MemBlock, MemBlockInner};
use crate::shader::Shader;
use alloc::rc::Rc;
use alloc::vec::Vec;
use core::marker::PhantomData;
use core::mem;
use deko3d_sys as sys;

pub use deko3d_sys::{
    DkBlendState, DkBufExtents, DkColorState, DkColorWriteState, DkCopyBuf, DkDepthStencilState,
    DkImageRect, DkMultisampleState, DkRasterizerState, DkScissor, DkViewport, DkViewportSwizzle,
    DkVtxAttribState, DkVtxBufferState,
};

/// A recorded command list handle.
///
/// Carries the memory and fences it references so they stay alive until the
/// list is submitted and the GPU finishes using them.
pub struct CmdList<'a> {
    handle: usize,
    pub(crate) memory: Vec<Rc<MemBlockInner>>,
    pub(crate) fences: Vec<Fence>,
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
/// `Drop` destroys the command buffer with `dkCmdBufDestroy`.
pub struct CmdBuf {
    raw: sys::DkCmdBuf,
    fences: Vec<Fence>,
    memory: Vec<Rc<MemBlockInner>>,
    _device: Rc<DeviceInner>,
}

impl CmdBuf {
    /// Creates a command buffer for `device`.
    ///
    /// Calls `dkCmdBufMakerDefaults` and `dkCmdBufCreate`.
    pub fn new(device: &Device) -> Result<Self> {
        let mut maker: sys::DkCmdBufMaker = unsafe { mem::zeroed() };
        unsafe { sys::deko3d_inline_dkCmdBufMakerDefaults(&mut maker, device.raw()) };
        // SAFETY: `maker` is valid for the call.
        let raw = unsafe { sys::dkCmdBufCreate(&maker) };
        if raw.is_null() {
            return Err(Error::CreationFailed);
        }
        Ok(Self {
            raw,
            fences: Vec::new(),
            memory: Vec::new(),
            _device: device.keepalive(),
        })
    }

    /// Adds command memory from `mem` to this command buffer.
    ///
    /// Calls `dkCmdBufAddMemory`.
    ///
    /// # Panics
    ///
    /// Panics if the range is outside `mem`.
    pub fn add_memory(&mut self, mem: &MemBlock, offset: u32, size: u32) {
        let end = offset.checked_add(size).expect("command memory range overflow");
        assert!(end <= mem.size(), "command memory range is outside the block");
        self.memory.push(mem.keepalive());
        // bounds, and `memory` keeps the block alive while this command buffer
        // exists.
        unsafe { sys::dkCmdBufAddMemory(self.raw, mem.raw(), offset, size) };
    }

    /// Finishes the current command list and returns its handle.
    ///
    /// Calls `dkCmdBufFinishList`.
    pub fn finish_list(&mut self) -> CmdList<'_> {
        let handle = unsafe { sys::dkCmdBufFinishList(self.raw) };
        CmdList {
            handle,
            memory: self.memory.clone(),
            fences: self.fences.clone(),
            _borrow: PhantomData,
        }
    }

    /// Clears the command buffer.
    ///
    /// Calls `dkCmdBufClear`.
    pub fn clear(&mut self) {
        unsafe { sys::dkCmdBufClear(self.raw) };
    }

    /// Captures the commands recorded by `f` into `storage`.
    ///
    /// Calls `dkCmdBufBeginCaptureCmds` and `dkCmdBufEndCaptureCmds` around
    /// `f`. `storage` is borrowed for the whole call, so it cannot be dropped
    /// or reused while capture is active. Returns the number of captured words.
    ///
    /// # Panics
    ///
    /// Panics if `storage` is empty.
    pub fn capture_cmds<F: FnOnce(&mut Self)>(&mut self, storage: &mut [u32], f: F) -> u32 {
        assert!(!storage.is_empty(), "command capture storage must not be empty");
        // SAFETY: `storage` is borrowed for this whole function, so it stays
        // valid and unmodified until capture ends; this value owns a live
        // command buffer.
        unsafe {
            sys::dkCmdBufBeginCaptureCmds(self.raw, storage.as_mut_ptr(), storage.len() as u32)
        };
        f(self);
        // SAFETY: capture was started above on this value.
        unsafe { sys::dkCmdBufEndCaptureCmds(self.raw) }
    }

    /// Starts capturing commands into `storage`.
    ///
    /// Calls `dkCmdBufBeginCaptureCmds`.
    ///
    /// # Safety
    ///
    /// `storage` must stay valid, writable, and unmodified until
    /// `end_capture_cmds` returns. Prefer [`Self::capture_cmds`] for a safe
    /// API.
    ///
    /// # Panics
    ///
    /// Panics if `storage` is empty.
    pub unsafe fn begin_capture_cmds(&mut self, storage: &mut [u32]) {
        assert!(!storage.is_empty(), "command capture storage must not be empty");
        // SAFETY: caller guarantees `storage` stays valid until capture ends.
        unsafe {
            sys::dkCmdBufBeginCaptureCmds(self.raw, storage.as_mut_ptr(), storage.len() as u32)
        };
    }

    /// Stops capturing commands and returns the number of captured words.
    ///
    /// Calls `dkCmdBufEndCaptureCmds`.
    pub fn end_capture_cmds(&mut self) -> u32 {
        // SAFETY: capture was started by `begin_capture_cmds` on this value.
        unsafe { sys::dkCmdBufEndCaptureCmds(self.raw) }
    }

    /// Replays captured command words.
    ///
    /// Calls `dkCmdBufReplayCmds`.
    ///
    /// # Safety
    ///
    /// `words` must contain words captured by `begin_capture_cmds` on a
    /// command buffer from the same device, and must stay valid for the call.
    /// Feeding arbitrary words makes the GPU execute attacker-controlled
    /// commands.
    pub unsafe fn replay_cmds(&mut self, words: &[u32]) {
        // SAFETY: caller guarantees `words` are valid captured commands and
        // stay valid for the call.
        unsafe { sys::dkCmdBufReplayCmds(self.raw, words.as_ptr(), words.len() as u32) };
    }

    /// Calls a recorded command list.
    ///
    /// Calls `dkCmdBufCallList`. The list's memory and fences are kept alive
    /// by this command buffer, so the recorded buffer need not outlive this
    /// call.
    pub fn call_list(&mut self, list: CmdList<'_>) {
        let handle = list.handle();
        self.memory.extend(list.memory);
        self.fences.extend(list.fences);
        // to a live record.
        unsafe { sys::dkCmdBufCallList(self.raw, handle) };
    }

    /// Makes the GPU wait for a fence.
    ///
    /// The command list stores the fence address. This command buffer keeps a
    /// clone of the fence alive until the command buffer is dropped.
    pub fn wait_fence(&mut self, fence: &Fence) {
        self.fences.push(fence.clone());
        // SAFETY: `fence` has a stable heap address and its clone keeps it
        // alive while the command buffer exists.
        unsafe { sys::dkCmdBufWaitFence(self.raw, fence.raw_ptr()) };
    }

    /// Makes the GPU signal a fence.
    ///
    /// The command list stores the fence address. This command buffer keeps a
    /// clone of the fence alive until the command buffer is dropped.
    pub fn signal_fence(&mut self, fence: &Fence, flush: bool) {
        self.fences.push(fence.clone());
        // SAFETY: `fence` has a stable heap address and its clone keeps it
        // alive while the command buffer exists.
        unsafe { sys::dkCmdBufSignalFence(self.raw, fence.raw_ptr(), flush) };
    }

    /// Makes the GPU wait for a variable.
    pub fn wait_variable(&mut self, variable: &Variable, op: sys::DkVarCompareOp, value: u32) {
        // SAFETY: `variable` is valid for the call.
        unsafe { sys::dkCmdBufWaitVariable(self.raw, variable.raw(), op, value) };
    }

    /// Makes the GPU signal a variable.
    pub fn signal_variable(
        &mut self,
        variable: &Variable,
        op: sys::DkVarOp,
        value: u32,
        pos: sys::DkPipelinePos,
    ) {
        // SAFETY: `variable` is valid for the call.
        unsafe { sys::dkCmdBufSignalVariable(self.raw, variable.raw(), op, value, pos) };
    }

    /// Inserts a barrier.
    pub fn barrier(&mut self, mode: sys::DkBarrier, invalidate_flags: u32) {
        unsafe { sys::dkCmdBufBarrier(self.raw, mode, invalidate_flags) };
    }

    /// Binds shaders for the stages in `stage_mask`.
    ///
    /// # Panics
    ///
    /// Panics if `shaders` has more than 6 entries.
    pub fn bind_shaders(&mut self, stage_mask: u32, shaders: &[&Shader]) {
        assert!(shaders.len() <= 6, "too many shader stages");
        let mut ptrs = [core::ptr::null(); 6];
        for (slot, shader) in ptrs.iter_mut().zip(shaders) {
            *slot = shader.raw() as *const sys::DkShader;
        }
        // SAFETY: `ptrs` holds valid shader pointers for `shaders.len()`
        // entries.
        unsafe {
            sys::dkCmdBufBindShaders(self.raw, stage_mask, ptrs.as_ptr(), shaders.len() as u32)
        };
    }

    /// Binds uniform buffers.
    pub fn bind_uniform_buffers(
        &mut self,
        stage: sys::DkStage,
        first_id: u32,
        buffers: &[DkBufExtents],
    ) {
        unsafe {
            sys::dkCmdBufBindUniformBuffers(
                self.raw,
                stage,
                first_id,
                buffers.as_ptr(),
                buffers.len() as u32,
            )
        };
    }

    /// Binds one uniform buffer.
    pub fn bind_uniform_buffer(
        &mut self,
        stage: sys::DkStage,
        id: u32,
        address: u64,
        size: u32,
    ) {
        unsafe { sys::deko3d_inline_dkCmdBufBindUniformBuffer(self.raw, stage, id, address, size) };
    }

    /// Binds storage buffers.
    pub fn bind_storage_buffers(
        &mut self,
        stage: sys::DkStage,
        first_id: u32,
        buffers: &[DkBufExtents],
    ) {
        unsafe {
            sys::dkCmdBufBindStorageBuffers(
                self.raw,
                stage,
                first_id,
                buffers.as_ptr(),
                buffers.len() as u32,
            )
        };
    }

    /// Binds one storage buffer.
    pub fn bind_storage_buffer(
        &mut self,
        stage: sys::DkStage,
        id: u32,
        address: u64,
        size: u32,
    ) {
        unsafe { sys::deko3d_inline_dkCmdBufBindStorageBuffer(self.raw, stage, id, address, size) };
    }

    /// Binds textures.
    pub fn bind_textures(&mut self, stage: sys::DkStage, first_id: u32, handles: &[u32]) {
        unsafe {
            sys::dkCmdBufBindTextures(
                self.raw,
                stage,
                first_id,
                handles.as_ptr(),
                handles.len() as u32,
            )
        };
    }

    /// Binds one texture.
    pub fn bind_texture(&mut self, stage: sys::DkStage, id: u32, handle: u32) {
        // SAFETY: the inline helper passes one handle.
        unsafe { sys::deko3d_inline_dkCmdBufBindTexture(self.raw, stage, id, handle) };
    }

    /// Binds images.
    pub fn bind_images(&mut self, stage: sys::DkStage, first_id: u32, handles: &[u32]) {
        unsafe {
            sys::dkCmdBufBindImages(
                self.raw,
                stage,
                first_id,
                handles.as_ptr(),
                handles.len() as u32,
            )
        };
    }

    /// Binds one image.
    pub fn bind_image(&mut self, stage: sys::DkStage, id: u32, handle: u32) {
        // SAFETY: the inline helper passes one handle.
        unsafe { sys::deko3d_inline_dkCmdBufBindImage(self.raw, stage, id, handle) };
    }

    /// Binds an image descriptor set.
    pub fn bind_image_descriptor_set(&mut self, address: u64, num_descriptors: u32) {
        unsafe { sys::dkCmdBufBindImageDescriptorSet(self.raw, address, num_descriptors) };
    }

    /// Binds a sampler descriptor set.
    pub fn bind_sampler_descriptor_set(&mut self, address: u64, num_descriptors: u32) {
        unsafe { sys::dkCmdBufBindSamplerDescriptorSet(self.raw, address, num_descriptors) };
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
        assert!(color_targets.len() <= sys::DK_MAX_RENDER_TARGETS as usize, "too many render targets");
        let mut ptrs = [core::ptr::null(); sys::DK_MAX_RENDER_TARGETS as usize];
        for (slot, view) in ptrs.iter_mut().zip(color_targets) {
            *slot = view.raw() as *const sys::DkImageView;
        }
        let depth = depth_target
            .map(|view| view.raw() as *const sys::DkImageView)
            .unwrap_or(core::ptr::null());
        // SAFETY: `ptrs` holds valid view pointers for the given length.
        unsafe {
            sys::dkCmdBufBindRenderTargets(self.raw, ptrs.as_ptr(), color_targets.len() as u32, depth)
        };
    }

    /// Binds one color render target and an optional depth target.
    pub fn bind_render_target(
        &mut self,
        color_target: &ImageView,
        depth_target: Option<&ImageView>,
    ) {
        // SAFETY: both references are valid for the call.
        unsafe {
            sys::deko3d_inline_dkCmdBufBindRenderTarget(
                self.raw,
                color_target.raw(),
                depth_target
                    .map(|v| v.raw() as *const sys::DkImageView)
                    .unwrap_or(core::ptr::null()),
            )
        };
    }

    /// Binds a rasterizer state.
    pub fn bind_rasterizer_state(&mut self, state: &DkRasterizerState) {
        unsafe { sys::dkCmdBufBindRasterizerState(self.raw, state) };
    }

    /// Binds a multisample state.
    pub fn bind_multisample_state(&mut self, state: &DkMultisampleState) {
        unsafe { sys::dkCmdBufBindMultisampleState(self.raw, state) };
    }

    /// Binds a color state.
    pub fn bind_color_state(&mut self, state: &DkColorState) {
        unsafe { sys::dkCmdBufBindColorState(self.raw, state) };
    }

    /// Binds a color write state.
    pub fn bind_color_write_state(&mut self, state: &DkColorWriteState) {
        unsafe { sys::dkCmdBufBindColorWriteState(self.raw, state) };
    }

    /// Binds blend states starting at `first_id`.
    pub fn bind_blend_states(&mut self, first_id: u32, states: &[DkBlendState]) {
        unsafe {
            sys::dkCmdBufBindBlendStates(
                self.raw,
                first_id,
                states.as_ptr(),
                states.len() as u32,
            )
        };
    }

    /// Binds one blend state.
    pub fn bind_blend_state(&mut self, id: u32, state: &DkBlendState) {
        unsafe { sys::deko3d_inline_dkCmdBufBindBlendState(self.raw, id, state) };
    }

    /// Binds a depth stencil state.
    pub fn bind_depth_stencil_state(&mut self, state: &DkDepthStencilState) {
        unsafe { sys::dkCmdBufBindDepthStencilState(self.raw, state) };
    }

    /// Binds vertex attribute states.
    pub fn bind_vtx_attrib_state(&mut self, states: &[DkVtxAttribState]) {
        unsafe {
            sys::dkCmdBufBindVtxAttribState(self.raw, states.as_ptr(), states.len() as u32)
        };
    }

    /// Binds vertex buffer states.
    pub fn bind_vtx_buffer_state(&mut self, states: &[DkVtxBufferState]) {
        unsafe {
            sys::dkCmdBufBindVtxBufferState(self.raw, states.as_ptr(), states.len() as u32)
        };
    }

    /// Binds vertex buffers.
    pub fn bind_vtx_buffers(&mut self, first_id: u32, buffers: &[DkBufExtents]) {
        unsafe {
            sys::dkCmdBufBindVtxBuffers(
                self.raw,
                first_id,
                buffers.as_ptr(),
                buffers.len() as u32,
            )
        };
    }

    /// Binds one vertex buffer.
    pub fn bind_vtx_buffer(&mut self, id: u32, address: u64, size: u32) {
        unsafe { sys::deko3d_inline_dkCmdBufBindVtxBuffer(self.raw, id, address, size) };
    }

    /// Binds the index buffer.
    pub fn bind_idx_buffer(&mut self, format: sys::DkIdxFormat, address: u64) {
        unsafe { sys::dkCmdBufBindIdxBuffer(self.raw, format, address) };
    }

    /// Sets viewports starting at `first_id`.
    pub fn set_viewports(&mut self, first_id: u32, viewports: &[DkViewport]) {
        unsafe {
            sys::dkCmdBufSetViewports(
                self.raw,
                first_id,
                viewports.as_ptr(),
                viewports.len() as u32,
            )
        };
    }

    /// Sets viewport swizzles starting at `first_id`.
    pub fn set_viewport_swizzles(&mut self, first_id: u32, swizzles: &[DkViewportSwizzle]) {
        unsafe {
            sys::dkCmdBufSetViewportSwizzles(
                self.raw,
                first_id,
                swizzles.as_ptr(),
                swizzles.len() as u32,
            )
        };
    }

    /// Sets the subpixel precision bias.
    pub fn set_subpixel_precision_bias(&mut self, x_bits: u32, y_bits: u32) {
        unsafe { sys::dkCmdBufSetSubpixelPrecisionBias(self.raw, x_bits, y_bits) };
    }

    /// Sets scissor rectangles starting at `first_id`.
    pub fn set_scissors(&mut self, first_id: u32, scissors: &[DkScissor]) {
        unsafe {
            sys::dkCmdBufSetScissors(
                self.raw,
                first_id,
                scissors.as_ptr(),
                scissors.len() as u32,
            )
        };
    }

    /// Sets the depth bias.
    pub fn set_depth_bias(&mut self, constant_factor: f32, clamp: f32, slope_factor: f32) {
        unsafe { sys::dkCmdBufSetDepthBias(self.raw, constant_factor, clamp, slope_factor) };
    }

    /// Sets the point size.
    pub fn set_point_size(&mut self, size: f32) {
        unsafe { sys::dkCmdBufSetPointSize(self.raw, size) };
    }

    /// Sets the line width.
    pub fn set_line_width(&mut self, width: f32) {
        unsafe { sys::dkCmdBufSetLineWidth(self.raw, width) };
    }

    /// Configures line stipple.
    pub fn set_line_stipple(&mut self, enable: bool, factor: u32, pattern: u16) {
        unsafe { sys::dkCmdBufSetLineStipple(self.raw, enable, factor, pattern) };
    }

    /// Sets the polygon stipple pattern.
    pub fn set_polygon_stipple(&mut self, pattern: &[u32; 32]) {
        // SAFETY: `pattern` has the 32 words that libnx reads.
        unsafe { sys::dkCmdBufSetPolygonStipple(self.raw, pattern.as_ptr()) };
    }

    /// Enables or disables conservative rasterization.
    pub fn set_conservative_raster_enable(&mut self, enable: bool) {
        unsafe { sys::dkCmdBufSetConservativeRasterEnable(self.raw, enable) };
    }

    /// Sets the conservative raster dilate.
    pub fn set_conservative_raster_dilate(&mut self, dilate: f32) {
        unsafe { sys::dkCmdBufSetConservativeRasterDilate(self.raw, dilate) };
    }

    /// Sets the sample mask.
    pub fn set_sample_mask(&mut self, mask: u32) {
        unsafe { sys::dkCmdBufSetSampleMask(self.raw, mask) };
    }

    /// Sets the coverage modulation table.
    pub fn set_coverage_modulation_table(&mut self, table: &[f32; 16]) {
        // SAFETY: `table` has the 16 values that libnx reads.
        unsafe { sys::dkCmdBufSetCoverageModulationTable(self.raw, table.as_ptr()) };
    }

    /// Configures depth bounds.
    pub fn set_depth_bounds(&mut self, enable: bool, near: f32, far: f32) {
        unsafe { sys::dkCmdBufSetDepthBounds(self.raw, enable, near, far) };
    }

    /// Sets the alpha reference value.
    pub fn set_alpha_ref(&mut self, reference: f32) {
        unsafe { sys::dkCmdBufSetAlphaRef(self.raw, reference) };
    }

    /// Sets the blend constant color.
    pub fn set_blend_const(&mut self, red: f32, green: f32, blue: f32, alpha: f32) {
        unsafe { sys::dkCmdBufSetBlendConst(self.raw, red, green, blue, alpha) };
    }

    /// Sets stencil state for a face.
    pub fn set_stencil(&mut self, face: sys::DkFace, mask: u8, func_ref: u8, func_mask: u8) {
        unsafe { sys::dkCmdBufSetStencil(self.raw, face, mask, func_ref, func_mask) };
    }

    /// Configures primitive restart.
    pub fn set_primitive_restart(&mut self, enable: bool, index: u32) {
        unsafe { sys::dkCmdBufSetPrimitiveRestart(self.raw, enable, index) };
    }

    /// Sets the patch size.
    pub fn set_patch_size(&mut self, size: u32) {
        unsafe { sys::dkCmdBufSetPatchSize(self.raw, size) };
    }

    /// Sets tessellation outer levels.
    pub fn set_tess_outer_levels(&mut self, l0: f32, l1: f32, l2: f32, l3: f32) {
        unsafe { sys::dkCmdBufSetTessOuterLevels(self.raw, l0, l1, l2, l3) };
    }

    /// Sets tessellation inner levels.
    pub fn set_tess_inner_levels(&mut self, l0: f32, l1: f32) {
        unsafe { sys::dkCmdBufSetTessInnerLevels(self.raw, l0, l1) };
    }

    /// Sets the tile size.
    pub fn set_tile_size(&mut self, width: u32, height: u32) {
        unsafe { sys::dkCmdBufSetTileSize(self.raw, width, height) };
    }

    /// Performs a tiled cache operation.
    pub fn tiled_cache_op(&mut self, op: sys::DkTiledCacheOp) {
        unsafe { sys::dkCmdBufTiledCacheOp(self.raw, op) };
    }

    /// Clears a color target with a raw 16-byte value.
    pub fn clear_color(&mut self, target_id: u32, clear_mask: u32, data: &[u8; 16]) {
        // SAFETY: `data` has the 16 bytes that libnx reads.
        unsafe { sys::dkCmdBufClearColor(self.raw, target_id, clear_mask, data.as_ptr().cast()) };
    }

    /// Clears a color target with floating point values.
    pub fn clear_color_float(
        &mut self,
        target_id: u32,
        clear_mask: u32,
        red: f32,
        green: f32,
        blue: f32,
        alpha: f32,
    ) {
        unsafe {
            sys::deko3d_inline_dkCmdBufClearColorFloat(
                self.raw, target_id, clear_mask, red, green, blue, alpha,
            )
        };
    }

    /// Clears a color target with unsigned integer values.
    pub fn clear_color_uint(
        &mut self,
        target_id: u32,
        clear_mask: u32,
        red: u32,
        green: u32,
        blue: u32,
        alpha: u32,
    ) {
        unsafe {
            sys::deko3d_inline_dkCmdBufClearColorUint(
                self.raw, target_id, clear_mask, red, green, blue, alpha,
            )
        };
    }

    /// Clears a color target with signed integer values.
    pub fn clear_color_sint(
        &mut self,
        target_id: u32,
        clear_mask: u32,
        red: i32,
        green: i32,
        blue: i32,
        alpha: i32,
    ) {
        unsafe {
            sys::deko3d_inline_dkCmdBufClearColorSint(
                self.raw, target_id, clear_mask, red, green, blue, alpha,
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
                self.raw,
                clear_depth,
                depth_value,
                stencil_mask,
                stencil_value,
            )
        };
    }

    /// Discards a color target.
    pub fn discard_color(&mut self, target_id: u32) {
        unsafe { sys::dkCmdBufDiscardColor(self.raw, target_id) };
    }

    /// Discards the depth stencil target.
    pub fn discard_depth_stencil(&mut self) {
        unsafe { sys::dkCmdBufDiscardDepthStencil(self.raw) };
    }

    /// Resolves depth values.
    pub fn resolve_depth_values(&mut self) {
        unsafe { sys::dkCmdBufResolveDepthValues(self.raw) };
    }

    /// Draws non-indexed geometry.
    pub fn draw(
        &mut self,
        primitive: sys::DkPrimitive,
        vertex_count: u32,
        instance_count: u32,
        first_vertex: u32,
        first_instance: u32,
    ) {
        unsafe {
            sys::dkCmdBufDraw(
                self.raw,
                primitive,
                vertex_count,
                instance_count,
                first_vertex,
                first_instance,
            )
        };
    }

    /// Draws non-indexed geometry from indirect data.
    pub fn draw_indirect(&mut self, primitive: sys::DkPrimitive, indirect: u64) {
        unsafe { sys::dkCmdBufDrawIndirect(self.raw, primitive, indirect) };
    }

    /// Draws indexed geometry.
    pub fn draw_indexed(
        &mut self,
        primitive: sys::DkPrimitive,
        index_count: u32,
        instance_count: u32,
        first_index: u32,
        vertex_offset: i32,
        first_instance: u32,
    ) {
        unsafe {
            sys::dkCmdBufDrawIndexed(
                self.raw,
                primitive,
                index_count,
                instance_count,
                first_index,
                vertex_offset,
                first_instance,
            )
        };
    }

    /// Draws indexed geometry from indirect data.
    pub fn draw_indexed_indirect(&mut self, primitive: sys::DkPrimitive, indirect: u64) {
        unsafe { sys::dkCmdBufDrawIndexedIndirect(self.raw, primitive, indirect) };
    }

    /// Dispatches a compute grid.
    pub fn dispatch_compute(&mut self, groups_x: u32, groups_y: u32, groups_z: u32) {
        unsafe { sys::dkCmdBufDispatchCompute(self.raw, groups_x, groups_y, groups_z) };
    }

    /// Dispatches a compute grid from indirect data.
    pub fn dispatch_compute_indirect(&mut self, indirect: u64) {
        unsafe { sys::dkCmdBufDispatchComputeIndirect(self.raw, indirect) };
    }

    /// Pushes constants from a byte slice.
    ///
    /// # Panics
    ///
    /// Panics if `data` is longer than `u32::MAX` bytes.
    pub fn push_constants(&mut self, ubo_address: u64, ubo_size: u32, offset: u32, data: &[u8]) {
        assert!(data.len() <= u32::MAX as usize, "push constants are too large");
        unsafe {
            sys::dkCmdBufPushConstants(
                self.raw,
                ubo_address,
                ubo_size,
                offset,
                data.len() as u32,
                data.as_ptr().cast(),
            )
        };
    }

    /// Pushes data to a GPU address.
    ///
    /// # Panics
    ///
    /// Panics if `data` is longer than `u32::MAX` bytes.
    pub fn push_data(&mut self, address: u64, data: &[u8]) {
        assert!(data.len() <= u32::MAX as usize, "push data is too large");
        unsafe {
            sys::dkCmdBufPushData(self.raw, address, data.as_ptr().cast(), data.len() as u32)
        };
    }

    /// Copies a buffer.
    pub fn copy_buffer(&mut self, src: u64, dst: u64, size: u32) {
        unsafe { sys::dkCmdBufCopyBuffer(self.raw, src, dst, size) };
    }

    /// Copies an image region to another image region.
    pub fn copy_image(
        &mut self,
        src_view: &ImageView,
        src_rect: &DkImageRect,
        dst_view: &ImageView,
        dst_rect: &DkImageRect,
        flags: u32,
    ) {
        unsafe {
            sys::dkCmdBufCopyImage(
                self.raw,
                src_view.raw(),
                src_rect,
                dst_view.raw(),
                dst_rect,
                flags,
            )
        };
    }

    /// Blits an image region to another image region.
    pub fn blit_image(
        &mut self,
        src_view: &ImageView,
        src_rect: &DkImageRect,
        dst_view: &ImageView,
        dst_rect: &DkImageRect,
        flags: u32,
        factor: u32,
    ) {
        unsafe {
            sys::dkCmdBufBlitImage(
                self.raw,
                src_view.raw(),
                src_rect,
                dst_view.raw(),
                dst_rect,
                flags,
                factor,
            )
        };
    }

    /// Resolves a multisample image into another image.
    pub fn resolve_image(&mut self, src_view: &ImageView, dst_view: &ImageView) {
        unsafe { sys::dkCmdBufResolveImage(self.raw, src_view.raw(), dst_view.raw()) };
    }

    /// Copies a buffer to an image region.
    pub fn copy_buffer_to_image(
        &mut self,
        src: &DkCopyBuf,
        dst_view: &ImageView,
        dst_rect: &DkImageRect,
        flags: u32,
    ) {
        unsafe {
            sys::dkCmdBufCopyBufferToImage(self.raw, src, dst_view.raw(), dst_rect, flags)
        };
    }

    /// Copies an image region to a buffer.
    pub fn copy_image_to_buffer(
        &mut self,
        src_view: &ImageView,
        src_rect: &DkImageRect,
        dst: &DkCopyBuf,
        flags: u32,
    ) {
        unsafe {
            sys::dkCmdBufCopyImageToBuffer(self.raw, src_view.raw(), src_rect, dst, flags)
        };
    }

    /// Reports a hardware counter to a GPU address.
    pub fn report_counter(&mut self, counter: sys::DkCounter, address: u64) {
        unsafe { sys::dkCmdBufReportCounter(self.raw, counter, address) };
    }

    /// Reports a value to a GPU address.
    pub fn report_value(&mut self, value: u32, address: u64) {
        unsafe { sys::dkCmdBufReportValue(self.raw, value, address) };
    }

    /// Resets a hardware counter.
    pub fn reset_counter(&mut self, counter: sys::DkCounter) {
        unsafe { sys::dkCmdBufResetCounter(self.raw, counter) };
    }
}

impl Drop for CmdBuf {
    fn drop(&mut self) {
        // SAFETY: this value owns the command buffer handle.
        unsafe { sys::dkCmdBufDestroy(self.raw) };
    }
}
