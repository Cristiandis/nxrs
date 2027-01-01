//! Vulkan backend that draws a [`Mesh`] over an application's own swapchain.
//!
//! It owns no window, queue or swapchain. The application records it into its
//! own command buffer, so it can sit on top of another renderer.

use crate::mesh::{ATLAS_SIZE, MAX_VERTICES, Mesh, Vertex};
use alloc::vec::Vec;
use core::ffi::{CStr, c_char, c_void};
use core::mem::{size_of, transmute_copy, zeroed};
use core::ptr::{null, null_mut};

type Handle = *mut c_void;

const VERT: &[u8] = include_bytes!("../shaders/vk_ui_vert.spv");
const FRAG: &[u8] = include_bytes!("../shaders/vk_ui_frag.spv");
const PRESENT_SRC: u32 = 1_000_001_002;
const ATLAS_BYTES: u64 = (ATLAS_SIZE * ATLAS_SIZE * 4) as u64;
const VERTEX_BYTES: u64 = (MAX_VERTICES * size_of::<Vertex>()) as u64;

/// What the renderer needs from the application.
pub struct VkTarget<'a> {
    /// The `VkDevice`.
    pub device: Handle,
    /// `vkGetDeviceProcAddr`.
    pub get_proc: unsafe extern "C" fn(Handle, *const c_char) -> usize,
    /// A host-visible, host-coherent memory type index.
    pub host_memory_type: u32,
    /// Swapchain `VkFormat`.
    pub format: u32,
    /// Swapchain size.
    pub width: u32,
    /// Swapchain size.
    pub height: u32,
    /// Swapchain images, created with color attachment usage.
    pub images: &'a [u64],
}

macro_rules! infos {
    ($($name:ident { $($field:ident: $type:ty),* })*) => {
        $(#[repr(C)] struct $name { $($field: $type),* })*
    };
}

infos! {
    BufferInfo { s: u32, next: *const c_void, flags: u32, size: u64, usage: u32, sharing: u32, families: u32, family: *const u32 }
    ImageInfo { s: u32, next: *const c_void, flags: u32, kind: u32, format: u32, extent: [u32; 3], mips: u32, layers: u32, samples: u32, tiling: u32, usage: u32, sharing: u32, families: u32, family: *const u32, layout: u32 }
    Requirements { size: u64, align: u64, types: u32 }
    AllocateInfo { s: u32, next: *const c_void, size: u64, kind: u32 }
    ViewInfo { s: u32, next: *const c_void, flags: u32, image: u64, kind: u32, format: u32, swizzle: [u32; 4], range: [u32; 5] }
    SamplerInfo { s: u32, next: *const c_void, flags: u32, filters: [u32; 3], wrap: [u32; 3], bias: f32, aniso: u32, max_aniso: f32, compare: u32, op: u32, lod: [f32; 2], border: u32, unnormalized: u32 }
    ShaderInfo { s: u32, next: *const c_void, flags: u32, size: usize, code: *const u32 }
    Binding { binding: u32, kind: u32, count: u32, stages: u32, samplers: *const u64 }
    SetLayoutInfo { s: u32, next: *const c_void, flags: u32, count: u32, bindings: *const Binding }
    LayoutInfo { s: u32, next: *const c_void, flags: u32, sets: u32, layouts: *const u64, pushes: u32, push: *const c_void }
    PoolSize { kind: u32, count: u32 }
    PoolInfo { s: u32, next: *const c_void, flags: u32, max: u32, count: u32, sizes: *const PoolSize }
    SetInfo { s: u32, next: *const c_void, pool: u64, count: u32, layouts: *const u64 }
    TextureInfo { sampler: u64, view: u64, layout: u32 }
    WriteInfo { s: u32, next: *const c_void, set: u64, binding: u32, element: u32, count: u32, kind: u32, image: *const TextureInfo, buffer: *const c_void, texel: *const c_void }
    Attachment { flags: u32, format: u32, samples: u32, load: u32, store: u32, stencil_load: u32, stencil_store: u32, initial: u32, last: u32 }
    Reference { attachment: u32, layout: u32 }
    Subpass { flags: u32, bind: u32, inputs: u32, input: *const c_void, colors: u32, color: *const Reference, resolve: *const c_void, depth: *const c_void, preserves: u32, preserve: *const u32 }
    Dependency { src: u32, dst: u32, src_stage: u32, dst_stage: u32, src_access: u32, dst_access: u32, flags: u32 }
    PassInfo { s: u32, next: *const c_void, flags: u32, attachments: u32, attachment: *const Attachment, subpasses: u32, subpass: *const Subpass, dependencies: u32, dependency: *const Dependency }
    FramebufferInfo { s: u32, next: *const c_void, flags: u32, pass: u64, count: u32, views: *const u64, width: u32, height: u32, layers: u32 }
    StageInfo { s: u32, next: *const c_void, flags: u32, stage: u32, module: u64, name: *const c_char, special: *const c_void }
    VertexBinding { binding: u32, stride: u32, rate: u32 }
    Attribute { location: u32, binding: u32, format: u32, offset: u32 }
    VertexInfo { s: u32, next: *const c_void, flags: u32, bindings: u32, binding: *const VertexBinding, attributes: u32, attribute: *const Attribute }
    AssemblyInfo { s: u32, next: *const c_void, flags: u32, topology: u32, restart: u32 }
    ViewportInfo { s: u32, next: *const c_void, flags: u32, viewports: u32, viewport: *const c_void, scissors: u32, scissor: *const c_void }
    RasterInfo { s: u32, next: *const c_void, flags: u32, clamp: u32, discard: u32, polygon: u32, cull: u32, front: u32, bias: u32, constant: f32, bias_clamp: f32, slope: f32, line: f32 }
    MultisampleInfo { s: u32, next: *const c_void, flags: u32, samples: u32, shading: u32, min: f32, mask: *const u32, coverage: u32, one: u32 }
    BlendAttachment { enable: u32, src: u32, dst: u32, op: u32, src_alpha: u32, dst_alpha: u32, alpha_op: u32, mask: u32 }
    BlendInfo { s: u32, next: *const c_void, flags: u32, logic: u32, logic_op: u32, count: u32, attachment: *const BlendAttachment, constants: [f32; 4] }
    DynamicInfo { s: u32, next: *const c_void, flags: u32, count: u32, states: *const u32 }
    PipelineInfo { s: u32, next: *const c_void, flags: u32, stages: u32, stage: *const StageInfo, vertex: *const VertexInfo, assembly: *const AssemblyInfo, tessellation: *const c_void, viewport: *const ViewportInfo, raster: *const RasterInfo, multisample: *const MultisampleInfo, depth: *const c_void, blend: *const BlendInfo, dynamic: *const DynamicInfo, layout: u64, pass: u64, subpass: u32, base: u64, base_index: i32 }
    PassBegin { s: u32, next: *const c_void, pass: u64, framebuffer: u64, area: [u32; 4], clears: u32, clear: *const c_void }
    Barrier { s: u32, next: *const c_void, src: u32, dst: u32, old: u32, new: u32, src_family: u32, dst_family: u32, image: u64, range: [u32; 5] }
    Copy { offset: u64, row: u32, height: u32, layers: [u32; 4], at: [i32; 3], extent: [u32; 3] }
}

macro_rules! functions {
    ($($field:ident = $name:literal ($($arg:ty),*) $(-> $out:ty)?;)*) => {
        struct Functions { $($field: unsafe extern "C" fn($($arg),*) $(-> $out)?,)* }

        impl Functions {
            unsafe fn load(target: &VkTarget) -> Option<Self> {
                Some(Self { $($field: {
                    let name: &CStr = $name;
                    let address = unsafe { (target.get_proc)(target.device, name.as_ptr()) };
                    if address == 0 {
                        return None;
                    }
                    // SAFETY: a non-null entry point with this signature.
                    unsafe { transmute_copy(&address) }
                },)* })
            }
        }
    };
}

functions! {
    create_buffer = c"vkCreateBuffer"(Handle, *const BufferInfo, *const c_void, *mut u64) -> i32;
    buffer_needs = c"vkGetBufferMemoryRequirements"(Handle, u64, *mut Requirements);
    create_image = c"vkCreateImage"(Handle, *const ImageInfo, *const c_void, *mut u64) -> i32;
    image_needs = c"vkGetImageMemoryRequirements"(Handle, u64, *mut Requirements);
    allocate = c"vkAllocateMemory"(Handle, *const AllocateInfo, *const c_void, *mut u64) -> i32;
    bind_buffer = c"vkBindBufferMemory"(Handle, u64, u64, u64) -> i32;
    bind_image = c"vkBindImageMemory"(Handle, u64, u64, u64) -> i32;
    map = c"vkMapMemory"(Handle, u64, u64, u64, u32, *mut *mut c_void) -> i32;
    create_view = c"vkCreateImageView"(Handle, *const ViewInfo, *const c_void, *mut u64) -> i32;
    create_sampler = c"vkCreateSampler"(Handle, *const SamplerInfo, *const c_void, *mut u64) -> i32;
    create_shader = c"vkCreateShaderModule"(Handle, *const ShaderInfo, *const c_void, *mut u64) -> i32;
    create_set_layout = c"vkCreateDescriptorSetLayout"(Handle, *const SetLayoutInfo, *const c_void, *mut u64) -> i32;
    create_layout = c"vkCreatePipelineLayout"(Handle, *const LayoutInfo, *const c_void, *mut u64) -> i32;
    create_pool = c"vkCreateDescriptorPool"(Handle, *const PoolInfo, *const c_void, *mut u64) -> i32;
    allocate_sets = c"vkAllocateDescriptorSets"(Handle, *const SetInfo, *mut u64) -> i32;
    write_sets = c"vkUpdateDescriptorSets"(Handle, u32, *const WriteInfo, u32, *const c_void);
    create_pass = c"vkCreateRenderPass"(Handle, *const PassInfo, *const c_void, *mut u64) -> i32;
    create_framebuffer = c"vkCreateFramebuffer"(Handle, *const FramebufferInfo, *const c_void, *mut u64) -> i32;
    create_pipeline = c"vkCreateGraphicsPipelines"(Handle, u64, u32, *const PipelineInfo, *const c_void, *mut u64) -> i32;
    barrier = c"vkCmdPipelineBarrier"(Handle, u32, u32, u32, u32, *const c_void, u32, *const c_void, u32, *const Barrier);
    copy = c"vkCmdCopyBufferToImage"(Handle, u64, u64, u32, u32, *const Copy);
    begin_pass = c"vkCmdBeginRenderPass"(Handle, *const PassBegin, u32);
    end_pass = c"vkCmdEndRenderPass"(Handle);
    bind_pipeline = c"vkCmdBindPipeline"(Handle, u32, u64);
    bind_sets = c"vkCmdBindDescriptorSets"(Handle, u32, u64, u32, u32, *const u64, u32, *const u32);
    bind_vertices = c"vkCmdBindVertexBuffers"(Handle, u32, u32, *const u64, *const u64);
    set_viewport = c"vkCmdSetViewport"(Handle, u32, u32, *const [f32; 6]);
    set_scissor = c"vkCmdSetScissor"(Handle, u32, u32, *const [u32; 4]);
    draw = c"vkCmdDraw"(Handle, u32, u32, u32, u32);
}

// Destroy calls all share one shape.
type Destroy = unsafe extern "C" fn(Handle, u64, *const c_void);

/// GPU objects for one swapchain.
pub struct VkRenderer {
    device: Handle,
    vk: Functions,
    width: u32,
    height: u32,
    vertices: u64,
    staging: u64,
    mapped_vertices: *mut u8,
    mapped_staging: *mut u8,
    image: u64,
    sampler: u64,
    set_layout: u64,
    layout: u64,
    pool: u64,
    set: u64,
    pass: u64,
    pipeline: u64,
    views: Vec<u64>,
    framebuffers: Vec<u64>,
    atlas_view: u64,
    memories: Vec<u64>,
    batches: Vec<crate::mesh::Batch>,
    version: u32,
    dirty: bool,
    get_proc: unsafe extern "C" fn(Handle, *const c_char) -> usize,
}

fn ok(result: i32) -> Option<()> {
    (result == 0).then_some(())
}

impl VkRenderer {
    /// Creates everything for `target`. `None` if the driver refuses.
    ///
    /// # Safety
    /// The handles in `target` must be valid until [`Self::destroy`].
    pub unsafe fn new(target: &VkTarget) -> Option<Self> {
        // SAFETY: the caller's handles.
        let vk = unsafe { Functions::load(target)? };
        let mut this = Self {
            device: target.device,
            vk,
            width: target.width,
            height: target.height,
            vertices: 0,
            staging: 0,
            mapped_vertices: null_mut(),
            mapped_staging: null_mut(),
            image: 0,
            sampler: 0,
            set_layout: 0,
            layout: 0,
            pool: 0,
            set: 0,
            pass: 0,
            pipeline: 0,
            views: Vec::new(),
            framebuffers: Vec::new(),
            atlas_view: 0,
            memories: Vec::new(),
            batches: Vec::new(),
            version: 0,
            dirty: false,
            get_proc: target.get_proc,
        };
        // SAFETY: as above.
        if unsafe { this.fill(target) }.is_some() {
            Some(this)
        } else {
            // SAFETY: nothing was submitted.
            unsafe { this.destroy() };
            None
        }
    }

    unsafe fn memory(&mut self, size: u64, kind: u32) -> Option<u64> {
        let info = AllocateInfo {
            s: 5,
            next: null(),
            size,
            kind,
        };
        let mut memory = 0;
        ok(unsafe { (self.vk.allocate)(self.device, &info, null(), &mut memory) })?;
        self.memories.push(memory);
        Some(memory)
    }

    unsafe fn host_buffer(&mut self, size: u64, usage: u32, kind: u32) -> Option<(u64, *mut u8)> {
        let d = self.device;
        unsafe {
            let info = BufferInfo {
                s: 12,
                next: null(),
                flags: 0,
                size,
                usage,
                sharing: 0,
                families: 0,
                family: null(),
            };
            let mut buffer = 0;
            ok((self.vk.create_buffer)(d, &info, null(), &mut buffer))?;
            let mut needs: Requirements = zeroed();
            (self.vk.buffer_needs)(d, buffer, &mut needs);
            let memory = self.memory(needs.size, kind)?;
            ok((self.vk.bind_buffer)(d, buffer, memory, 0))?;
            let mut mapped = null_mut();
            ok((self.vk.map)(d, memory, 0, size, 0, &mut mapped))?;
            Some((buffer, mapped.cast()))
        }
    }

    unsafe fn view(&self, image: u64, format: u32) -> Option<u64> {
        let info = ViewInfo {
            s: 15,
            next: null(),
            flags: 0,
            image,
            kind: 1,
            format,
            swizzle: [0; 4],
            range: [1, 0, 1, 0, 1],
        };
        let mut view = 0;
        ok(unsafe { (self.vk.create_view)(self.device, &info, null(), &mut view) })?;
        Some(view)
    }

    unsafe fn fill(&mut self, target: &VkTarget) -> Option<()> {
        let d = self.device;
        let kind = target.host_memory_type;
        unsafe {
            (self.vertices, self.mapped_vertices) = self.host_buffer(VERTEX_BYTES, 0x80, kind)?;
            (self.staging, self.mapped_staging) = self.host_buffer(ATLAS_BYTES, 1, kind)?;

            let info = ImageInfo {
                s: 14,
                next: null(),
                flags: 0,
                kind: 1,
                format: 37,
                extent: [ATLAS_SIZE, ATLAS_SIZE, 1],
                mips: 1,
                layers: 1,
                samples: 1,
                tiling: 0,
                usage: 2 | 4,
                sharing: 0,
                families: 0,
                family: null(),
                layout: 0,
            };
            ok((self.vk.create_image)(d, &info, null(), &mut self.image))?;
            let mut needs: Requirements = zeroed();
            (self.vk.image_needs)(d, self.image, &mut needs);
            let memory = self.memory(needs.size, needs.types.trailing_zeros())?;
            ok((self.vk.bind_image)(d, self.image, memory, 0))?;
            self.atlas_view = self.view(self.image, 37)?;

            let sampler = SamplerInfo {
                s: 31,
                next: null(),
                flags: 0,
                filters: [0; 3],
                wrap: [2; 3],
                bias: 0.0,
                aniso: 0,
                max_aniso: 1.0,
                compare: 0,
                op: 0,
                lod: [0.0; 2],
                border: 0,
                unnormalized: 0,
            };
            ok((self.vk.create_sampler)(
                d,
                &sampler,
                null(),
                &mut self.sampler,
            ))?;
            let binding = Binding {
                binding: 0,
                kind: 1,
                count: 1,
                stages: 0x10,
                samplers: null(),
            };
            let info = SetLayoutInfo {
                s: 32,
                next: null(),
                flags: 0,
                count: 1,
                bindings: &binding,
            };
            ok((self.vk.create_set_layout)(
                d,
                &info,
                null(),
                &mut self.set_layout,
            ))?;
            let info = LayoutInfo {
                s: 30,
                next: null(),
                flags: 0,
                sets: 1,
                layouts: &self.set_layout,
                pushes: 0,
                push: null(),
            };
            ok((self.vk.create_layout)(d, &info, null(), &mut self.layout))?;
            let size = PoolSize { kind: 1, count: 1 };
            let info = PoolInfo {
                s: 33,
                next: null(),
                flags: 0,
                max: 1,
                count: 1,
                sizes: &size,
            };
            ok((self.vk.create_pool)(d, &info, null(), &mut self.pool))?;
            let info = SetInfo {
                s: 34,
                next: null(),
                pool: self.pool,
                count: 1,
                layouts: &self.set_layout,
            };
            ok((self.vk.allocate_sets)(d, &info, &mut self.set))?;
            let texture = TextureInfo {
                sampler: self.sampler,
                view: self.atlas_view,
                layout: 5,
            };
            let write = WriteInfo {
                s: 35,
                next: null(),
                set: self.set,
                binding: 0,
                element: 0,
                count: 1,
                kind: 1,
                image: &texture,
                buffer: null(),
                texel: null(),
            };
            (self.vk.write_sets)(d, 1, &write, 0, null());

            // Keeps what is already in the image and hands it back ready to present.
            let attachment = Attachment {
                flags: 0,
                format: target.format,
                samples: 1,
                load: 0,
                store: 0,
                stencil_load: 2,
                stencil_store: 1,
                initial: PRESENT_SRC,
                last: PRESENT_SRC,
            };
            let reference = Reference {
                attachment: 0,
                layout: 2,
            };
            let subpass = Subpass {
                flags: 0,
                bind: 0,
                inputs: 0,
                input: null(),
                colors: 1,
                color: &reference,
                resolve: null(),
                depth: null(),
                preserves: 0,
                preserve: null(),
            };
            let dependency = Dependency {
                src: u32::MAX,
                dst: 0,
                src_stage: 0x10000,
                dst_stage: 0x400,
                src_access: 0x10000,
                dst_access: 0x180,
                flags: 0,
            };
            let info = PassInfo {
                s: 38,
                next: null(),
                flags: 0,
                attachments: 1,
                attachment: &attachment,
                subpasses: 1,
                subpass: &subpass,
                dependencies: 1,
                dependency: &dependency,
            };
            ok((self.vk.create_pass)(d, &info, null(), &mut self.pass))?;
            for &image in target.images {
                let view = self.view(image, target.format)?;
                self.views.push(view);
                let info = FramebufferInfo {
                    s: 37,
                    next: null(),
                    flags: 0,
                    pass: self.pass,
                    count: 1,
                    views: &view,
                    width: self.width,
                    height: self.height,
                    layers: 1,
                };
                let mut framebuffer = 0;
                ok((self.vk.create_framebuffer)(
                    d,
                    &info,
                    null(),
                    &mut framebuffer,
                ))?;
                self.framebuffers.push(framebuffer);
            }
            self.pipeline()
        }
    }

    unsafe fn shader(&self, spirv: &[u8]) -> Option<u64> {
        // SPIR-V must be handed over as aligned words.
        let words: Vec<u32> = spirv
            .chunks_exact(4)
            .map(|w| u32::from_le_bytes([w[0], w[1], w[2], w[3]]))
            .collect();
        let info = ShaderInfo {
            s: 16,
            next: null(),
            flags: 0,
            size: spirv.len(),
            code: words.as_ptr(),
        };
        let mut module = 0;
        ok(unsafe { (self.vk.create_shader)(self.device, &info, null(), &mut module) })?;
        Some(module)
    }

    unsafe fn pipeline(&mut self) -> Option<()> {
        unsafe {
            let modules = [self.shader(VERT)?, self.shader(FRAG)?];
            let stages = [(1, modules[0]), (0x10, modules[1])].map(|(stage, module)| StageInfo {
                s: 18,
                next: null(),
                flags: 0,
                stage,
                module,
                name: c"main".as_ptr(),
                special: null(),
            });
            let binding = VertexBinding {
                binding: 0,
                stride: size_of::<Vertex>() as u32,
                rate: 0,
            };
            let attributes =
                [(0, 103, 0), (1, 109, 8), (2, 103, 24)].map(|(location, format, offset)| {
                    Attribute {
                        location,
                        binding: 0,
                        format,
                        offset,
                    }
                });
            let vertex = VertexInfo {
                s: 19,
                next: null(),
                flags: 0,
                bindings: 1,
                binding: &binding,
                attributes: 3,
                attribute: attributes.as_ptr(),
            };
            let assembly = AssemblyInfo {
                s: 20,
                next: null(),
                flags: 0,
                topology: 3,
                restart: 0,
            };
            let viewport = ViewportInfo {
                s: 22,
                next: null(),
                flags: 0,
                viewports: 1,
                viewport: null(),
                scissors: 1,
                scissor: null(),
            };
            let raster = RasterInfo {
                s: 23,
                next: null(),
                flags: 0,
                clamp: 0,
                discard: 0,
                polygon: 0,
                cull: 0,
                front: 0,
                bias: 0,
                constant: 0.0,
                bias_clamp: 0.0,
                slope: 0.0,
                line: 1.0,
            };
            let multisample = MultisampleInfo {
                s: 24,
                next: null(),
                flags: 0,
                samples: 1,
                shading: 0,
                min: 0.0,
                mask: null(),
                coverage: 0,
                one: 0,
            };
            // Premultiplied alpha.
            let attachment = BlendAttachment {
                enable: 1,
                src: 1,
                dst: 7,
                op: 0,
                src_alpha: 1,
                dst_alpha: 7,
                alpha_op: 0,
                mask: 0xf,
            };
            let blend = BlendInfo {
                s: 26,
                next: null(),
                flags: 0,
                logic: 0,
                logic_op: 0,
                count: 1,
                attachment: &attachment,
                constants: [0.0; 4],
            };
            let states = [0u32, 1];
            let dynamic = DynamicInfo {
                s: 27,
                next: null(),
                flags: 0,
                count: 2,
                states: states.as_ptr(),
            };
            let info = PipelineInfo {
                s: 28,
                next: null(),
                flags: 0,
                stages: 2,
                stage: stages.as_ptr(),
                vertex: &vertex,
                assembly: &assembly,
                tessellation: null(),
                viewport: &viewport,
                raster: &raster,
                multisample: &multisample,
                depth: null(),
                blend: &blend,
                dynamic: &dynamic,
                layout: self.layout,
                pass: self.pass,
                subpass: 0,
                base: 0,
                base_index: -1,
            };
            let result =
                (self.vk.create_pipeline)(self.device, 0, 1, &info, null(), &mut self.pipeline);
            for module in modules {
                self.drop_one(c"vkDestroyShaderModule", module);
            }
            ok(result)
        }
    }

    /// Copies a new frame to GPU memory. Call only when the mesh changed.
    ///
    /// # Safety
    /// Every command buffer recorded earlier must have finished executing.
    pub unsafe fn upload(&mut self, mesh: &Mesh) {
        // SAFETY: both buffers are mapped with these sizes.
        unsafe {
            let bytes = mesh.vertices.len() * size_of::<Vertex>();
            core::ptr::copy_nonoverlapping(
                mesh.vertices.as_ptr().cast(),
                self.mapped_vertices,
                bytes,
            );
            if self.version != mesh.version {
                core::ptr::copy_nonoverlapping(
                    mesh.atlas.as_ptr(),
                    self.mapped_staging,
                    mesh.atlas.len(),
                );
                self.version = mesh.version;
                self.dirty = true;
            }
        }
        self.batches.clone_from(&mesh.batches);
    }

    /// Records the last uploaded frame on top of swapchain image `index`,
    /// which must be in `PRESENT_SRC` layout and stays in it.
    ///
    /// # Safety
    /// `command` must be recording, outside a render pass, on a graphics queue.
    pub unsafe fn record(&mut self, command: Handle, index: usize) {
        let Some(&framebuffer) = self.framebuffers.get(index) else {
            return;
        };
        let vk = &self.vk;
        // SAFETY: handles are alive and the caller guarantees the state.
        unsafe {
            if self.dirty {
                let mut barrier = Barrier {
                    s: 45,
                    next: null(),
                    src: 0,
                    dst: 0x1000,
                    old: 0,
                    new: 7,
                    src_family: u32::MAX,
                    dst_family: u32::MAX,
                    image: self.image,
                    range: [1, 0, 1, 0, 1],
                };
                // Waits for earlier frames that sampled the old atlas.
                (vk.barrier)(command, 0x80, 0x1000, 0, 0, null(), 0, null(), 1, &barrier);
                let copy = Copy {
                    offset: 0,
                    row: 0,
                    height: 0,
                    layers: [1, 0, 0, 1],
                    at: [0; 3],
                    extent: [ATLAS_SIZE, ATLAS_SIZE, 1],
                };
                (vk.copy)(command, self.staging, self.image, 7, 1, &copy);
                (barrier.src, barrier.dst, barrier.old, barrier.new) = (0x1000, 0x20, 7, 5);
                (vk.barrier)(command, 0x1000, 0x80, 0, 0, null(), 0, null(), 1, &barrier);
                self.dirty = false;
            }
            let begin = PassBegin {
                s: 43,
                next: null(),
                pass: self.pass,
                framebuffer,
                area: [0, 0, self.width, self.height],
                clears: 0,
                clear: null(),
            };
            (vk.begin_pass)(command, &begin, 0);
            (vk.bind_pipeline)(command, 0, self.pipeline);
            (vk.bind_sets)(command, 0, self.layout, 0, 1, &self.set, 0, null());
            (vk.bind_vertices)(command, 0, 1, &self.vertices, &0);
            let (sx, sy) = (self.width as f32 / 1280.0, self.height as f32 / 720.0);
            (vk.set_viewport)(
                command,
                0,
                1,
                &[0.0, 0.0, self.width as f32, self.height as f32, 0.0, 1.0],
            );
            for batch in &self.batches {
                let c = batch.clip;
                let (x0, y0) = (c.x.clamp(0, 1280) as f32, c.y.clamp(0, 720) as f32);
                let (x1, y1) = (
                    (c.x + c.w).clamp(0, 1280) as f32,
                    (c.y + c.h).clamp(0, 720) as f32,
                );
                let scissor = [
                    (x0 * sx) as u32,
                    (y0 * sy) as u32,
                    ((x1 - x0).max(0.0) * sx) as u32,
                    ((y1 - y0).max(0.0) * sy) as u32,
                ];
                (vk.set_scissor)(command, 0, 1, &scissor);
                (vk.draw)(command, batch.count, 1, batch.first, 0);
            }
            (vk.end_pass)(command);
        }
    }

    unsafe fn drop_one(&self, name: &CStr, handle: u64) {
        // SAFETY: every `vkDestroy*` and `vkFreeMemory` has this signature.
        unsafe {
            let address = (self.get_proc)(self.device, name.as_ptr());
            if address != 0 && handle != 0 {
                let destroy: Destroy = transmute_copy(&address);
                destroy(self.device, handle, null());
            }
        }
    }

    /// Frees all GPU objects.
    ///
    /// # Safety
    /// The GPU must be done with every recorded command buffer.
    pub unsafe fn destroy(&mut self) {
        // SAFETY: each handle is ours and is taken only once.
        unsafe {
            for handle in core::mem::take(&mut self.framebuffers) {
                self.drop_one(c"vkDestroyFramebuffer", handle);
            }
            for handle in core::mem::take(&mut self.views) {
                self.drop_one(c"vkDestroyImageView", handle);
            }
            for (name, handle) in [
                (c"vkDestroyPipeline", self.pipeline),
                (c"vkDestroyRenderPass", self.pass),
                (c"vkDestroyDescriptorPool", self.pool),
                (c"vkDestroyPipelineLayout", self.layout),
                (c"vkDestroyDescriptorSetLayout", self.set_layout),
                (c"vkDestroySampler", self.sampler),
                (c"vkDestroyImageView", self.atlas_view),
                (c"vkDestroyImage", self.image),
                (c"vkDestroyBuffer", self.vertices),
                (c"vkDestroyBuffer", self.staging),
            ] {
                self.drop_one(name, handle);
            }
            for handle in core::mem::take(&mut self.memories) {
                self.drop_one(c"vkFreeMemory", handle);
            }
        }
    }
}
