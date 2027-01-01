//! Calls every public wrapper method in `nxrs-deko3d`.
//!
//! The recorded advanced command list is intentionally not submitted. It
//! checks that every wrapper can be called with valid resources without
//! running experimental GPU commands in the visible demo.

use crate::shaders;
use nxrs_deko3d::*;

const CMD_MEM_SIZE: u32 = 64 * 1024;

pub(crate) fn run() -> Result<()> {
    let device = Device::new()?;
    let _ = device.current_timestamp();
    let _ = device.current_timestamp_ns();
    let _ = Device::ns_to_timestamp(Device::timestamp_to_ns(1));

    let device_flags = DeviceFlags::from_raw(DeviceFlags::DEPTH_ZERO_TO_ONE.bits())
        .union(DeviceFlags::ORIGIN_UPPER_LEFT);
    let _ = device_flags.bits();
    let mem_flags =
        MemBlockFlags::from_raw(MemBlockFlags::CPU_CACHED.bits()).union(MemBlockFlags::GPU_CACHED);
    let _ = mem_flags.bits();
    let queue_flags = QueueFlags::from_raw(QueueFlags::GRAPHICS.bits())
        | QueueFlags::from_raw(QueueFlags::COMPUTE.bits());
    let _ = queue_flags.bits();

    let mut data_mem = MemBlock::new(
        &device,
        0x5000,
        MemBlockFlags::CPU_CACHED | MemBlockFlags::GPU_CACHED | MemBlockFlags::ZERO_FILL_INIT,
    )?;
    let _ = data_mem.size();
    let _ = data_mem.gpu_addr();
    {
        let slice = data_mem.cpu_slice().ok_or(Error::CreationFailed)?;
        slice[0..4].copy_from_slice(&[1, 2, 3, 4]);
    }
    data_mem.flush_cpu_cache(0, 0x100)?;

    let variable_mem = MemBlock::new(&device, 0x1000, mem_flags)?;
    let variable = Variable::new(&variable_mem, 0);
    variable.signal(VarOp::Set, 7);
    let _ = variable.read();

    let fence = Fence::new();
    let _ = fence.wait(0);

    let (code_mem, vertex_offset, fragment_offset) = shaders::load_code_mem(&device)?;
    let vertex_shader = Shader::new(&code_mem, vertex_offset)?;
    let fragment_shader = Shader::new(&code_mem, fragment_offset)?;
    assert!(vertex_shader.is_valid());
    let _ = vertex_shader.stage();
    let _ = fragment_shader.stage();

    let image_config = ImageLayoutConfig::new(64, 64, ImageFormat::Rgba8Unorm)
        .with_flags(ImageFlags::USAGE_LOAD_STORE)
        .with_type(ImageType::D2)
        .with_ms_mode(MsMode::X1)
        .with_depth(1)
        .with_mip_levels(1);
    let layout = ImageLayout::new(&device, image_config);
    let image_size = layout.size();
    let image_align = layout.alignment();
    let image_mem = MemBlock::new(
        &device,
        shaders::align_up(image_size as u32, image_align),
        MemBlockFlags::GPU_CACHED | MemBlockFlags::IMAGE,
    )?;
    let image = Image::new(&layout, &image_mem, 0)?;
    let _ = image.gpu_addr();

    let mut view = ImageView::new(&image);
    view.set_type(ImageType::D2);
    view.set_format(ImageFormat::Rgba8Unorm);
    view.set_swizzle(
        ImageSwizzle::Red,
        ImageSwizzle::Green,
        ImageSwizzle::Blue,
        ImageSwizzle::Alpha,
    );
    view.set_ds_source(DsSource::Depth);
    view.set_layers(0, 1);
    view.set_mip_levels(0, 1);

    let image_desc = ImageDescriptor::new(&view, true, false);
    let _ = image_desc.as_bytes();

    let mut sampler = Sampler::new();
    sampler.set_filter(Filter::Linear, Filter::Linear, MipFilter::None);
    sampler.set_wrap_mode(
        WrapMode::ClampToEdge,
        WrapMode::ClampToEdge,
        WrapMode::ClampToEdge,
    );
    sampler.set_lod_clamp(0.0, 1.0);
    sampler.set_lod_bias(0.0);
    sampler.set_lod_snap(0.0);
    sampler.set_depth_compare(false, CompareOp::Always);
    sampler.set_border_color([0.0, 0.0, 0.0, 1.0]);
    sampler.set_border_color_u32([0, 0, 0, u32::MAX]);
    sampler.set_border_color_i32([0, 0, 0, i32::MAX]);
    sampler.set_max_anisotropy(1.0);
    sampler.set_reduction_mode(SamplerReduction::WeightedAverage);
    let sampler_desc = SamplerDescriptor::new(&sampler);
    let _ = sampler_desc.as_bytes();

    let texture_handle = make_texture_handle(0, 0);
    let image_handle = make_image_handle(0);
    let sampler_handle = make_sampler_handle(0);
    let _ = (sampler_handle, image_desc, sampler_desc);

    let rasterizer = RasterizerState::new();
    let color_state = ColorState::new().with_blend_enable(0, false);
    let color_write = ColorWriteState::new().with_mask(0, ColorMask::RGBA);
    let multisample = MultisampleState::new().with_locations(&[]);
    let blend_state = BlendState::new()
        .with_ops(BlendOp::Add, BlendOp::Add)
        .with_factors(
            BlendFactor::One,
            BlendFactor::Zero,
            BlendFactor::One,
            BlendFactor::Zero,
        );
    let depth_stencil = DepthStencilState::new();

    let mut queue = Queue::new(&device, queue_flags)?;
    let _ = queue.is_in_error_state();
    queue.wait_idle();

    let sub_mem = MemBlock::new(
        &device,
        8 * 1024,
        MemBlockFlags::CPU_UNCACHED | MemBlockFlags::GPU_CACHED,
    )?;
    let mut sub_cmdbuf = CmdBuf::new(&device)?;
    sub_cmdbuf.add_memory(&sub_mem, 0, 8 * 1024);
    sub_cmdbuf.set_blend_const(0.0, 0.0, 0.0, 1.0);
    let sub_list = sub_cmdbuf.finish_list();

    let cmd_mem = MemBlock::new(
        &device,
        CMD_MEM_SIZE,
        MemBlockFlags::CPU_UNCACHED | MemBlockFlags::GPU_CACHED,
    )?;
    let mut cmd = CmdBuf::new(&device)?;
    cmd.add_memory(&cmd_mem, 0, CMD_MEM_SIZE);

    let mut capture = [0u32; 256];
    let captured_words = cmd.capture_cmds(&mut capture, |cmd| {
        cmd.set_blend_const(0.0, 0.0, 0.0, 1.0);
    }) as usize;
    cmd.add_memory(&cmd_mem, 0, CMD_MEM_SIZE);
    // SAFETY: `capture` holds words captured above.
    unsafe { cmd.replay_cmds(&capture[..captured_words]) };
    cmd.clear();

    let buffer = data_mem.slice(0, 256);
    let copy_buf = CopyBuffer::from(data_mem.as_slice());
    let image_rect = ImageRect {
        x: 0,
        y: 0,
        z: 0,
        width: 64,
        height: 64,
        depth: 1,
    };
    let viewport = Viewport {
        x: 0.0,
        y: 0.0,
        width: 64.0,
        height: 64.0,
        near: 0.0,
        far: 1.0,
    };
    let scissor = Scissor {
        x: 0,
        y: 0,
        width: 64,
        height: 64,
    };
    let swizzle = ViewportSwizzle {
        x: Swizzle::PositiveX,
        y: Swizzle::PositiveY,
        z: Swizzle::PositiveZ,
        w: Swizzle::PositiveW,
    };
    let attrib = VertexAttribState::new(0, 0, VertexAttribSize::X4x32, VertexAttribType::Float);
    let vtx_buffer_state = [VertexBufferState {
        stride: 16,
        divisor: 0,
    }];

    cmd.call_list(sub_list);
    cmd.wait_fence(&fence);
    cmd.signal_fence(&fence, false);
    cmd.wait_variable(&variable, VarCompareOp::Equal, 0);
    cmd.signal_variable(&variable, VarOp::Set, 1, PipelinePos::Bottom);
    cmd.barrier(Barrier::Full, InvalidateFlags::L2_CACHE);
    cmd.bind_shaders(StageFlags::GRAPHICS, &[&vertex_shader, &fragment_shader]);
    cmd.bind_uniform_buffers(Stage::Vertex, 0, &[&buffer]);
    cmd.bind_uniform_buffer(Stage::Vertex, 0, &buffer);
    cmd.bind_storage_buffers(Stage::Vertex, 0, &[&buffer]);
    cmd.bind_storage_buffer(Stage::Vertex, 0, &buffer);
    cmd.bind_textures(Stage::Fragment, 0, &[texture_handle]);
    cmd.bind_texture(Stage::Fragment, 0, texture_handle);
    cmd.bind_images(Stage::Fragment, 0, &[image_handle]);
    cmd.bind_image(Stage::Fragment, 0, image_handle);
    cmd.bind_image_descriptor_set(&buffer, 1);
    cmd.bind_sampler_descriptor_set(&buffer, 1);
    cmd.bind_render_targets(&[&view], None);
    cmd.bind_render_target(&view, None);
    cmd.bind_rasterizer_state(&rasterizer);
    cmd.bind_multisample_state(&multisample);
    cmd.bind_color_state(&color_state);
    cmd.bind_color_write_state(&color_write);
    cmd.bind_blend_states(0, &[blend_state]);
    cmd.bind_blend_state(0, &blend_state);
    cmd.bind_depth_stencil_state(&depth_stencil);
    cmd.bind_vtx_attrib_state(&[attrib]);
    cmd.bind_vtx_buffer_state(&vtx_buffer_state);
    cmd.bind_vtx_buffers(0, &[&buffer]);
    cmd.bind_vtx_buffer(0, &buffer);
    cmd.bind_idx_buffer(IndexFormat::Uint16, &buffer);
    cmd.set_viewports(0, &[viewport]);
    cmd.set_viewport_swizzles(0, &[swizzle]);
    cmd.set_subpixel_precision_bias(0, 0);
    cmd.set_scissors(0, &[scissor]);
    cmd.set_depth_bias(0.0, 0.0, 0.0);
    cmd.set_point_size(1.0);
    cmd.set_line_width(1.0);
    cmd.set_line_stipple(false, 1, 0);
    cmd.set_polygon_stipple(&[0u32; 32]);
    cmd.set_conservative_raster_enable(false);
    cmd.set_conservative_raster_dilate(0.0);
    cmd.set_sample_mask(u32::MAX);
    cmd.set_coverage_modulation_table(&[0.0f32; 16]);
    cmd.set_depth_bounds(false, 0.0, 1.0);
    cmd.set_alpha_ref(1.0);
    cmd.set_blend_const(0.0, 0.0, 0.0, 1.0);
    cmd.set_stencil(Face::Front, 0xff, 0, 0xff);
    cmd.set_primitive_restart(false, 0xffff);
    cmd.set_patch_size(3);
    cmd.set_tess_outer_levels(1.0, 1.0, 1.0, 1.0);
    cmd.set_tess_inner_levels(1.0, 1.0);
    cmd.set_tile_size(8, 8);
    cmd.tiled_cache_op(TiledCacheOp::Flush);
    cmd.clear_color(0, ColorMask::RGBA, &[0u8; 16]);
    cmd.clear_color_float(0, ColorMask::RGBA, 0.0, 0.0, 0.0, 1.0);
    cmd.clear_color_uint(0, ColorMask::RGBA, 0, 0, 0, u32::MAX);
    cmd.clear_color_sint(0, ColorMask::RGBA, 0, 0, 0, i32::MAX);
    cmd.clear_depth_stencil(true, 1.0, 0xff, 0);
    cmd.discard_color(0);
    cmd.discard_depth_stencil();
    cmd.resolve_depth_values();
    cmd.draw(Primitive::Triangles, 3, 1, 0, 0);
    cmd.draw_indirect(Primitive::Triangles, &buffer);
    cmd.draw_indexed(Primitive::Triangles, 3, 1, 0, 0, 0);
    cmd.draw_indexed_indirect(Primitive::Triangles, &buffer);
    cmd.dispatch_compute(1, 1, 1);
    cmd.dispatch_compute_indirect(&buffer);
    cmd.push_constants(&buffer, 0, &[0u8; 16]);
    cmd.push_data(&buffer, &[0u8; 16]);
    cmd.copy_buffer(&buffer.slice(0, 16), &buffer.slice(16, 16));
    cmd.copy_image(
        &view,
        &image_rect,
        &view,
        &image_rect,
        BlitFlags::FILTER_NEAREST,
    );
    cmd.blit_image(
        &view,
        &image_rect,
        &view,
        &image_rect,
        BlitFlags::FILTER_NEAREST,
        1,
    );
    cmd.resolve_image(&view, &view);
    cmd.copy_buffer_to_image(&copy_buf, &view, &image_rect, BlitFlags::FILTER_NEAREST);
    cmd.copy_image_to_buffer(&view, &image_rect, &copy_buf, BlitFlags::FILTER_NEAREST);
    cmd.report_counter(Counter::Timestamp, &buffer);
    cmd.report_value(1, &buffer);
    cmd.reset_counter(Counter::Timestamp);

    let _list = cmd.finish_list();
    Ok(())
}
