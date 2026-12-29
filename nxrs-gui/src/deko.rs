//! deko3d rendering backend for the UI.
//!
//! Shapes and text are turned into triangles in one vertex buffer per frame.
//! Text is rasterized into a glyph atlas image, and the GPU draws the whole
//! frame with a swapchain and a fence.
//!
//! The shader only reads one channel as a coverage mask, so a picture is kept
//! in the same atlas as four planes (alpha, red, green, blue). It is drawn by
//! darkening what is behind it by the alpha plane, then adding each color.

use crate::canvas::{DrawTarget, Glyph, Rect, Text};
use crate::frame::Ui;
use crate::image::Image as Picture;
use crate::theme::Theme;
use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use core::mem;
use nxrs_deko3d::*;

/// Screen width in pixels.
pub const WIDTH: u32 = 1280;
/// Screen height in pixels.
pub const HEIGHT: u32 = 720;

const FB_NUM: usize = 2;
const VERTEX_MEM_SIZE: u32 = 4 * 1024 * 1024;
const MAX_VERTICES: usize = VERTEX_MEM_SIZE as usize / mem::size_of::<Vertex>();
const CMD_MEM_SIZE: u32 = 128 * 1024;
const CODE_MEM_SIZE: u32 = 32 * 1024;
const ATLAS_SIZE: u32 = 2048;
const SHADER_ALIGN: u32 = 0x100;
const MEMBLOCK_ALIGN: u64 = 4096;
const DESC_STRIDE: u32 = 256;
// Four planes of this size still fit the atlas several times.
const MAX_PICTURE_SIDE: u32 = 512;

const VERTEX_SHADER: &[u8] = include_bytes!("../shaders/ui_vsh.dksh");
const FRAGMENT_SHADER: &[u8] = include_bytes!("../shaders/ui_fsh.dksh");

#[repr(C)]
#[derive(Clone, Copy)]
struct Vertex {
    x: f32,
    y: f32,
    r: f32,
    g: f32,
    b: f32,
    a: f32,
    u: f32,
    v: f32,
}

struct Batch {
    first: u32,
    count: u32,
    scissor: DkScissor,
    additive: bool,
}

#[derive(Clone, Copy)]
struct AtlasEntry {
    x: u32,
    y: u32,
    w: u32,
    h: u32,
}

fn align_up(value: u64, align: u64) -> u64 {
    (value + align - 1) & !(align - 1)
}

pub(crate) fn rgba(color: u32, alpha: u32) -> (f32, f32, f32, f32) {
    (
        ((color >> 16) & 0xff) as f32 / 255.0,
        ((color >> 8) & 0xff) as f32 / 255.0,
        (color & 0xff) as f32 / 255.0,
        (alpha.min(255) as f32) / 255.0,
    )
}

/// The GPU objects and buffers used to draw the UI.
///
/// Create one with [`DekoRenderer::new`] and call [`DekoRenderer::draw`]
/// once per frame. Do not keep a `Console` alive at the same time, because
/// both use the default window.
pub struct DekoRenderer {
    queue: Queue,
    swapchain: Swapchain,
    views: Vec<ImageView>,
    cmdbuf: CmdBuf,
    _cmd_mem: MemBlock,
    frame_fence: Fence,
    vertex_mem: MemBlock,
    vertices: Vec<Vertex>,
    batches: Vec<Batch>,
    batch_clip: Option<(Rect, bool)>,
    atlas_mem: MemBlock,
    atlas_mem_size: u32,
    _atlas_view: ImageView,
    atlas: BTreeMap<(char, u32), AtlasEntry>,
    // Keyed by image id and drawn size.
    pictures: BTreeMap<(u32, u32, u32), AtlasEntry>,
    atlas_x: u32,
    atlas_y: u32,
    atlas_row_h: u32,
    atlas_dirty: bool,
    desc_mem: MemBlock,
    _code_mem: MemBlock,
    vertex_shader: Shader,
    fragment_shader: Shader,
    rasterizer: DkRasterizerState,
    color_state: DkColorState,
    color_write: DkColorWriteState,
    blend_state: DkBlendState,
    add_state: DkBlendState,
    attribs: [DkVtxAttribState; 3],
    vtx_buffer_state: [DkVtxBufferState; 1],
    viewport: DkViewport,
    texture_handle: u32,
}

impl DekoRenderer {
    /// Creates the device, swapchain, shaders, atlas, and command buffer.
    pub fn new() -> nxrs_deko3d::Result<Self> {
        let device = Device::new()?;

        let image_config = ImageLayoutConfig::new(WIDTH, HEIGHT)
            .with_format(RGBA8_UNORM)
            .with_flags(IMAGE_USAGE_RENDER | IMAGE_USAGE_PRESENT | IMAGE_HW_COMPRESSION);
        let layout = ImageLayout::new(&device, image_config);
        let image_size = layout.size();
        let image_align = (layout.alignment() as u64).max(MEMBLOCK_ALIGN);
        let stride = align_up(image_size, image_align) as u32;
        let mem = MemBlock::new(
            &device,
            stride * FB_NUM as u32,
            MemBlockFlags::GPU_CACHED | MemBlockFlags::IMAGE,
        )?;
        let mut images = Vec::with_capacity(FB_NUM);
        for i in 0..FB_NUM {
            images.push(Image::new(&layout, &mem, stride * i as u32)?);
        }
        let mut swapchain = Swapchain::new(&device, &images)?;
        swapchain.set_crop(0, 0, WIDTH as i32, HEIGHT as i32);
        swapchain.set_swap_interval(1);
        let views: Vec<ImageView> = images.iter().map(ImageView::new).collect();

        let vertex_offset = 0u32;
        let fragment_offset =
            align_up(VERTEX_SHADER.len() as u64, SHADER_ALIGN as u64) as u32;
        let used = fragment_offset + FRAGMENT_SHADER.len() as u32;
        let mut code_mem = MemBlock::new(
            &device,
            CODE_MEM_SIZE,
            MemBlockFlags::CPU_UNCACHED | MemBlockFlags::GPU_CACHED | MemBlockFlags::CODE,
        )?;
        {
            let bytes = code_mem.cpu_slice().ok_or(Error::CreationFailed)?;
            bytes[vertex_offset as usize..vertex_offset as usize + VERTEX_SHADER.len()]
                .copy_from_slice(VERTEX_SHADER);
            bytes[fragment_offset as usize..fragment_offset as usize + FRAGMENT_SHADER.len()]
                .copy_from_slice(FRAGMENT_SHADER);
        }
        code_mem.flush_cpu_cache(0, align_up(used as u64, SHADER_ALIGN as u64) as u32)?;
        let vertex_shader = Shader::new(&code_mem, vertex_offset);
        let fragment_shader = Shader::new(&code_mem, fragment_offset);

        let vertex_mem = MemBlock::new(
            &device,
            VERTEX_MEM_SIZE,
            MemBlockFlags::CPU_CACHED | MemBlockFlags::GPU_UNCACHED,
        )?;

        let mut atlas_config = ImageLayoutConfig::new(ATLAS_SIZE, ATLAS_SIZE)
            .with_format(R8_UNORM)
            .with_flags(IMAGE_PITCH_LINEAR);
        atlas_config.pitch_stride = ATLAS_SIZE;
        let atlas_layout = ImageLayout::new(&device, atlas_config);
        let atlas_align = (atlas_layout.alignment() as u64).max(MEMBLOCK_ALIGN);
        let atlas_mem_size = align_up(atlas_layout.size(), atlas_align) as u32;
        let mut atlas_mem = MemBlock::new(
            &device,
            atlas_mem_size,
            MemBlockFlags::CPU_CACHED | MemBlockFlags::GPU_CACHED | MemBlockFlags::IMAGE,
        )?;
        let atlas_image = Image::new(&atlas_layout, &atlas_mem, 0)?;
        {
            // The white pixel at (0, 0) is used by solid shapes.
            let bytes = atlas_mem.cpu_slice().ok_or(Error::CreationFailed)?;
            bytes[0] = 0xff;
        }
        atlas_mem.flush_cpu_cache(0, atlas_mem_size)?;
        let mut atlas_view = ImageView::new(&atlas_image);
        atlas_view.set_swizzle(SWIZZLE_RED, SWIZZLE_RED, SWIZZLE_RED, SWIZZLE_RED);

        let mut sampler = Sampler::new();
        sampler.set_filter(FILTER_NEAREST, FILTER_NEAREST, MIP_FILTER_NONE);
        sampler.set_wrap_mode(WRAP_CLAMP_TO_EDGE, WRAP_CLAMP_TO_EDGE, WRAP_CLAMP_TO_EDGE);
        sampler.set_lod_clamp(0.0, 1.0);
        let image_desc = ImageDescriptor::new(&atlas_view, false, false);
        let sampler_desc = SamplerDescriptor::new(&sampler);
        let desc_mem_size = align_up((DESC_STRIDE * 2) as u64, MEMBLOCK_ALIGN) as u32;
        let desc_mem = {
            let mut desc_mem = MemBlock::new(
                &device,
                desc_mem_size,
                MemBlockFlags::CPU_CACHED | MemBlockFlags::GPU_CACHED,
            )?;
            {
                let bytes = desc_mem.cpu_slice().ok_or(Error::CreationFailed)?;
                let img = image_desc.as_bytes();
                let smp = sampler_desc.as_bytes();
                if img.len() > DESC_STRIDE as usize || smp.len() > DESC_STRIDE as usize {
                    return Err(Error::BadInput);
                }
                bytes[..img.len()].copy_from_slice(img);
                let base = DESC_STRIDE as usize;
                bytes[base..base + smp.len()].copy_from_slice(smp);
            }
            desc_mem.flush_cpu_cache(0, desc_mem_size)?;
            desc_mem
        };
        let texture_handle = make_texture_handle(0, 0);

        let cmd_mem = MemBlock::new(
            &device,
            CMD_MEM_SIZE,
            MemBlockFlags::CPU_UNCACHED | MemBlockFlags::GPU_CACHED,
        )?;
        let mut cmdbuf = CmdBuf::new(&device)?;
        cmdbuf.add_memory(&cmd_mem, 0, CMD_MEM_SIZE);
        let queue = Queue::new(&device, QueueFlags::GRAPHICS)?;

        let mut rasterizer = rasterizer_state_defaults();
        rasterizer.set_cullMode(FACE_NONE);
        let mut color_state = color_state_defaults();
        color_state_set_blend_enable(&mut color_state, 0, true);
        let mut color_write = color_write_state_defaults();
        color_write_state_set_mask(&mut color_write, 0, COLOR_MASK_RGBA);
        let mut blend_state = blend_state_defaults();
        blend_state_set_ops(&mut blend_state, BLEND_OP_ADD, BLEND_OP_ADD);
        blend_state_set_factors(
            &mut blend_state,
            BLEND_FACTOR_SRC_ALPHA,
            BLEND_FACTOR_INV_SRC_ALPHA,
            BLEND_FACTOR_ONE,
            BLEND_FACTOR_INV_SRC_ALPHA,
        );

        let mut add_state = blend_state_defaults();
        blend_state_set_ops(&mut add_state, BLEND_OP_ADD, BLEND_OP_ADD);
        blend_state_set_factors(
            &mut add_state,
            BLEND_FACTOR_SRC_ALPHA,
            BLEND_FACTOR_ONE,
            BLEND_FACTOR_ZERO,
            BLEND_FACTOR_ONE,
        );

        let attribs = [
            vtx_attrib_state(0, 0, ATTRIB_SIZE_2X32, ATTRIB_TYPE_FLOAT),
            vtx_attrib_state(0, 8, ATTRIB_SIZE_4X32, ATTRIB_TYPE_FLOAT),
            vtx_attrib_state(0, 24, ATTRIB_SIZE_2X32, ATTRIB_TYPE_FLOAT),
        ];
        let vtx_buffer_state = [DkVtxBufferState {
            stride: mem::size_of::<Vertex>() as u32,
            divisor: 0,
        }];
        let viewport = DkViewport {
            x: 0.0,
            y: 0.0,
            width: WIDTH as f32,
            height: HEIGHT as f32,
            near: 0.0,
            far: 1.0,
        };

        Ok(Self {
            queue,
            swapchain,
            views,
            cmdbuf,
            _cmd_mem: cmd_mem,
            frame_fence: Fence::new(),
            vertex_mem,
            vertices: Vec::new(),
            batches: Vec::new(),
            batch_clip: None,
            atlas_mem,
            atlas_mem_size,
            _atlas_view: atlas_view,
            atlas: BTreeMap::new(),
            pictures: BTreeMap::new(),
            atlas_x: 1,
            atlas_y: 0,
            atlas_row_h: 1,
            atlas_dirty: false,
            desc_mem,
            _code_mem: code_mem,
            vertex_shader,
            fragment_shader,
            rasterizer,
            color_state,
            color_write,
            blend_state,
            add_state,
            attribs,
            vtx_buffer_state,
            viewport,
            texture_handle,
        })
    }

    // Reserves a `w` by `h` area of the atlas.
    fn atlas_alloc(&mut self, w: u32, h: u32) -> Option<(u32, u32)> {
        if w > ATLAS_SIZE || h > ATLAS_SIZE {
            return None;
        }
        if self.atlas_x + w > ATLAS_SIZE {
            self.atlas_x = 0;
            self.atlas_y += self.atlas_row_h;
            self.atlas_row_h = 0;
        }
        if self.atlas_y + h > ATLAS_SIZE {
            // The atlas is full: discard its contents and start over so that
            // new characters keep being rasterized instead of disappearing.
            self.atlas.clear();
            self.pictures.clear();
            let bytes = self.atlas_mem.cpu_slice()?;
            bytes.fill(0);
            // Solid shapes need their white pixel back.
            bytes[0] = 0xff;
            self.atlas_x = 1;
            self.atlas_y = 0;
            self.atlas_row_h = 1;
            if self.atlas_x + w > ATLAS_SIZE {
                self.atlas_x = 0;
                self.atlas_y += self.atlas_row_h;
                self.atlas_row_h = 0;
            }
            if self.atlas_y + h > ATLAS_SIZE {
                return None;
            }
        }
        let origin = (self.atlas_x, self.atlas_y);
        self.atlas_x += w;
        self.atlas_row_h = self.atlas_row_h.max(h);
        self.atlas_dirty = true;
        Some(origin)
    }

    // The four planes of `picture` scaled to `w` by `h`, laid out 2 by 2.
    // The returned size is that of one plane.
    fn atlas_picture(&mut self, picture: &Picture, w: u32, h: u32) -> Option<AtlasEntry> {
        let key = (picture.id(), w, h);
        if let Some(entry) = self.pictures.get(&key) {
            return Some(*entry);
        }
        let (ax, ay) = self.atlas_alloc(w * 2, h * 2)?;
        let bytes = self.atlas_mem.cpu_slice()?;
        for y in 0..h {
            for x in 0..w {
                let [r, g, b, a] = picture.sample(x, y, w, h);
                for (plane, value) in [a, r, g, b].into_iter().enumerate() {
                    let px = ax + x + (plane as u32 % 2) * w;
                    let py = ay + y + (plane as u32 / 2) * h;
                    bytes[(py * ATLAS_SIZE + px) as usize] = value;
                }
            }
        }
        let entry = AtlasEntry { x: ax, y: ay, w, h };
        self.pictures.insert(key, entry);
        Some(entry)
    }

    /// Draws an atlas glyph and returns its position, adding it when needed.
    fn atlas_glyph(&mut self, key: (char, u32), g: &Glyph) -> Option<AtlasEntry> {
        if let Some(entry) = self.atlas.get(&key) {
            return Some(*entry);
        }
        let w = g.w.max(1) as u32;
        let h = (g.coverage.len() as u32) / w;
        if h == 0 {
            return None;
        }
        let (ax, ay) = self.atlas_alloc(w, h)?;
        {
            let bytes = self.atlas_mem.cpu_slice()?;
            for row in 0..h {
                let src = (row * w) as usize;
                let dst = ((ay + row) * ATLAS_SIZE + ax) as usize;
                let len = w as usize;
                if src + len > g.coverage.len() || dst + len > bytes.len() {
                    return None;
                }
                bytes[dst..dst + len].copy_from_slice(&g.coverage[src..src + len]);
            }
        }
        let entry = AtlasEntry { x: ax, y: ay, w, h };
        self.atlas.insert(key, entry);
        Some(entry)
    }

    fn ensure_batch(&mut self, clip: Rect, additive: bool) {
        if self.batch_clip == Some((clip, additive)) {
            return;
        }
        let x0 = clip.x.clamp(0, WIDTH as i32);
        let y0 = clip.y.clamp(0, HEIGHT as i32);
        let x1 = (clip.x + clip.w).clamp(0, WIDTH as i32);
        let y1 = (clip.y + clip.h).clamp(0, HEIGHT as i32);
        self.batches.push(Batch {
            first: self.vertices.len() as u32,
            count: 0,
            scissor: DkScissor {
                x: x0 as u32,
                y: y0 as u32,
                width: (x1 - x0).max(0) as u32,
                height: (y1 - y0).max(0) as u32,
            },
            additive,
        });
        self.batch_clip = Some((clip, additive));
    }

    fn push(&mut self, clip: Rect, additive: bool, v: Vertex) {
        self.ensure_batch(clip, additive);
        if self.vertices.len() >= MAX_VERTICES {
            return;
        }
        if let Some(batch) = self.batches.last_mut() {
            batch.count += 1;
        }
        self.vertices.push(v);
    }

    /// Draws `ui` into the next swapchain image and presents it.
    pub fn draw(
        &mut self,
        ui: &mut Ui,
        theme: &Theme,
        tick: u32,
        text: &mut Text,
    ) -> nxrs_deko3d::Result<()> {
        self.vertices.clear();
        self.batches.clear();
        self.batch_clip = None;
        {
            let mut canvas = DekoCanvas {
                renderer: self,
                text,
                clip: crate::layout::SCREEN,
                additive: false,
            };
            ui.draw(&mut canvas, theme, tick);
        }

        let used = self.vertices.len() * mem::size_of::<Vertex>();
        if used > 0 {
            let bytes = self.vertex_mem.cpu_slice().ok_or(Error::CreationFailed)?;
            let src = unsafe {
                core::slice::from_raw_parts(self.vertices.as_ptr().cast::<u8>(), used)
            };
            bytes[..used].copy_from_slice(src);
            let flush = (align_up(used as u64, 64) as u32).min(VERTEX_MEM_SIZE);
            self.vertex_mem.flush_cpu_cache(0, flush)?;
        }
        let atlas_dirty = self.atlas_dirty;
        if atlas_dirty {
            self.atlas_mem.flush_cpu_cache(0, self.atlas_mem_size)?;
            self.atlas_dirty = false;
        }

        let slot = self.queue.acquire_image(&self.swapchain);
        if slot < 0 || slot as usize >= self.views.len() {
            return Ok(());
        }
        let (r, g, b, _) = rgba(theme.background, 255);

        self.cmdbuf.clear();
        self.cmdbuf.bind_render_target(&self.views[slot as usize], None);
        self.cmdbuf.set_viewports(0, &[self.viewport]);
        self.cmdbuf.clear_color_float(0, COLOR_MASK_RGBA, r, g, b, 1.0);
        self.cmdbuf
            .bind_shaders(STAGE_FLAG_GRAPHICS_MASK, &[&self.vertex_shader, &self.fragment_shader]);
        self.cmdbuf.bind_rasterizer_state(&self.rasterizer);
        self.cmdbuf.bind_color_state(&self.color_state);
        self.cmdbuf.bind_color_write_state(&self.color_write);
        self.cmdbuf.bind_blend_state(0, &self.blend_state);
        self.cmdbuf.bind_vtx_attrib_state(&self.attribs);
        self.cmdbuf.bind_vtx_buffer_state(&self.vtx_buffer_state);
        self.cmdbuf.bind_vtx_buffer(0, self.vertex_mem.gpu_addr(), VERTEX_MEM_SIZE);
        self.cmdbuf.bind_image_descriptor_set(self.desc_mem.gpu_addr(), 1);
        self.cmdbuf
            .bind_sampler_descriptor_set(self.desc_mem.gpu_addr() + DESC_STRIDE as u64, 1);
        self.cmdbuf.bind_texture(STAGE_FRAGMENT, 0, self.texture_handle);
        if atlas_dirty {
            self.cmdbuf
                .barrier(BARRIER_FULL, INVALIDATE_IMAGE | INVALIDATE_L2_CACHE);
        }
        if used > 0 {
            for batch in &self.batches {
                if batch.count == 0 {
                    continue;
                }
                let blend = if batch.additive { &self.add_state } else { &self.blend_state };
                self.cmdbuf.bind_blend_state(0, blend);
                self.cmdbuf.set_scissors(0, &[batch.scissor]);
                self.cmdbuf
                    .draw(PRIMITIVE_TRIANGLES, batch.count, 1, batch.first, 0);
            }
        }
        let list = self.cmdbuf.finish_list();
        self.queue.submit_commands(list);
        self.queue.present_image(&self.swapchain, slot);
        self.queue.signal_fence(&self.frame_fence, true);
        self.queue.flush();
        self.frame_fence.wait(-1)?;
        Ok(())
    }
}

struct DekoCanvas<'a, 'f> {
    renderer: &'a mut DekoRenderer,
    text: &'a mut Text<'f>,
    clip: Rect,
    additive: bool,
}

impl DekoCanvas<'_, '_> {
    fn solid_uv() -> (f32, f32) {
        (0.5 / ATLAS_SIZE as f32, 0.5 / ATLAS_SIZE as f32)
    }

    fn push_vertex(&mut self, x: f32, y: f32, color: (f32, f32, f32, f32), uv: (f32, f32)) {
        let nx = x * (2.0 / WIDTH as f32) - 1.0;
        let ny = 1.0 - y * (2.0 / HEIGHT as f32);
        let v = Vertex {
            x: nx,
            y: ny,
            r: color.0,
            g: color.1,
            b: color.2,
            a: color.3,
            u: uv.0,
            v: uv.1,
        };
        let (clip, additive) = (self.clip, self.additive);
        self.renderer.push(clip, additive, v);
    }

    fn push_triangle(
        &mut self,
        color: (f32, f32, f32, f32),
        p: [(f32, f32); 3],
        uv: [(f32, f32); 3],
    ) {
        for i in 0..3 {
            self.push_vertex(p[i].0, p[i].1, color, uv[i]);
        }
    }

    fn push_quad(
        &mut self,
        color: (f32, f32, f32, f32),
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
        uv0: (f32, f32),
        uv1: (f32, f32),
    ) {
        let p = [(x0, y0), (x1, y0), (x1, y1), (x0, y0), (x1, y1), (x0, y1)];
        let uv = [
            uv0,
            (uv1.0, uv0.1),
            uv1,
            uv0,
            uv1,
            (uv0.0, uv1.1),
        ];
        for i in 0..6 {
            self.push_vertex(p[i].0, p[i].1, color, uv[i]);
        }
    }
}

impl DrawTarget for DekoCanvas<'_, '_> {
    fn clip(&self) -> Rect {
        self.clip
    }

    fn set_clip(&mut self, clip: Rect) {
        self.clip = clip;
    }

    fn text_width(&self, s: &str, size: u32) -> i32 {
        self.text.width(s, size)
    }

    fn round_rect(&mut self, a: Rect, r: i32, color: u32, alpha: u32) {
        if a.w <= 0 || a.h <= 0 || alpha == 0 {
            return;
        }
        let color = rgba(color, alpha);
        let (x0, y0) = (a.x as f32, a.y as f32);
        let (x1, y1) = ((a.x + a.w) as f32, (a.y + a.h) as f32);
        let (u, v) = Self::solid_uv();
        let white = (u, v);
        let r = r.min(a.w / 2).min(a.h / 2).max(0);
        if r == 0 {
            self.push_quad(color, x0, y0, x1, y1, white, white);
            return;
        }
        let r = r as f32;
        let segments = (r as usize + 1).clamp(4, 16);
        let mut ring: Vec<(f32, f32)> = Vec::with_capacity(4 * (segments + 1));
        let corners = [
            (x0 + r, y0 + r, core::f32::consts::PI, 1.5 * core::f32::consts::PI),
            (x1 - r, y0 + r, 1.5 * core::f32::consts::PI, 2.0 * core::f32::consts::PI),
            (x1 - r, y1 - r, 0.0, 0.5 * core::f32::consts::PI),
            (x0 + r, y1 - r, 0.5 * core::f32::consts::PI, core::f32::consts::PI),
        ];
        for (cx, cy, start, end) in corners {
            for i in 0..=segments {
                let t = i as f32 / segments as f32;
                let angle = start + (end - start) * t;
                let (cos, sin) = sin_cos(angle);
                ring.push((cx + r * cos, cy + r * sin));
            }
        }
        let center = ((x0 + x1) * 0.5, (y0 + y1) * 0.5);
        for i in 0..ring.len() {
            let p0 = ring[i];
            let p1 = ring[(i + 1) % ring.len()];
            self.push_triangle(color, [center, p0, p1], [white, white, white]);
        }
    }

    fn rect(&mut self, a: Rect, color: u32) {
        if a.w <= 0 || a.h <= 0 {
            return;
        }
        let color = rgba(color, 255);
        let (u, v) = Self::solid_uv();
        self.push_quad(
            color,
            a.x as f32,
            a.y as f32,
            (a.x + a.w) as f32,
            (a.y + a.h) as f32,
            (u, v),
            (u, v),
        );
    }

    fn text(&mut self, s: &str, x: i32, mid: i32, size: u32, color: u32) {
        let baseline = mid + self.text.baseline_offset(size);
        let mut pen = x;
        let (r, g, b, _) = rgba(color, 255);
        let color = (r, g, b, 1.0);
        let inv = 1.0 / ATLAS_SIZE as f32;
        for ch in s.chars() {
            let advance = self.text.advance(ch, size);
            let key = (ch, size);
            let glyph = {
                let g = self.text.glyph(ch, size);
                if g.w <= 0 || g.coverage.is_empty() {
                    None
                } else {
                    let rect = (pen + g.left, baseline + g.top);
                    self.renderer.atlas_glyph(key, g).map(|e| (rect, e))
                }
            };
            if let Some(((gx, gy), e)) = glyph {
                let uv0 = (e.x as f32 * inv, e.y as f32 * inv);
                let uv1 = ((e.x + e.w) as f32 * inv, (e.y + e.h) as f32 * inv);
                self.push_quad(
                    color,
                    gx as f32,
                    gy as f32,
                    (gx + e.w as i32) as f32,
                    (gy + e.h as i32) as f32,
                    uv0,
                    uv1,
                );
            }
            pen += advance;
        }
    }

    fn image(&mut self, image: &Picture, a: Rect) {
        if a.w <= 0 || a.h <= 0 {
            return;
        }
        // Huge pictures are stored smaller and stretched by the GPU.
        let w = (a.w as u32).min(MAX_PICTURE_SIDE);
        let h = (a.h as u32).min(MAX_PICTURE_SIDE);
        let Some(e) = self.renderer.atlas_picture(image, w, h) else { return };
        let inv = 1.0 / ATLAS_SIZE as f32;
        let (x0, y0) = (a.x as f32, a.y as f32);
        let (x1, y1) = ((a.x + a.w) as f32, (a.y + a.h) as f32);
        // Alpha first with normal blending, then the colors added on top.
        let colors = [(0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0)];
        for (plane, (r, g, b)) in colors.into_iter().enumerate() {
            let u = e.x + (plane as u32 % 2) * e.w;
            let v = e.y + (plane as u32 / 2) * e.h;
            let uv0 = (u as f32 * inv, v as f32 * inv);
            let uv1 = ((u + e.w) as f32 * inv, (v + e.h) as f32 * inv);
            self.additive = plane > 0;
            self.push_quad((r, g, b, 1.0), x0, y0, x1, y1, uv0, uv1);
        }
        self.additive = false;
    }
}

// Small sine and cosine so nxrs-gui does not need a math crate.
pub(crate) fn sin_cos(x: f32) -> (f32, f32) {
    let tau = core::f32::consts::TAU;
    let mut x = x % tau;
    if x > core::f32::consts::PI {
        x -= tau;
    } else if x < -core::f32::consts::PI {
        x += tau;
    }
    let x2 = x * x;
    let sin = x
        * (1.0
            - x2 / 6.0 * (1.0 - x2 / 20.0 * (1.0 - x2 / 42.0 * (1.0 - x2 / 72.0 * (1.0 - x2 / 110.0)))));
    let cos = 1.0
        - x2 / 2.0
            * (1.0
                - x2 / 12.0 * (1.0 - x2 / 30.0 * (1.0 - x2 / 56.0 * (1.0 - x2 / 90.0))));
    (cos, sin)
}
