//! Calls every public wrapper method in `nxrs-deko3d`.
//!
//! The recorded advanced command list is intentionally not submitted. It
//! checks that every wrapper can be called with valid resources without
//! running experimental GPU commands in the visible demo.

use crate::shaders;
use deko3d_sys as sys;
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
    let mem_flags = MemBlockFlags::from_raw(MemBlockFlags::CPU_CACHED.bits())
        .union(MemBlockFlags::GPU_CACHED);
    let _ = mem_flags.bits();
    let queue_flags = QueueFlags::from_raw(QueueFlags::GRAPHICS.bits())
        | QueueFlags::from_raw(QueueFlags::COMPUTE.bits());
    let _ = queue_flags.bits();

    let mut data_mem = MemBlock::new(
        &device,
        0x4000,
        MemBlockFlags::CPU_CACHED | MemBlockFlags::GPU_CACHED | MemBlockFlags::ZERO_FILL_INIT,
    )?;
    let _ = data_mem.size();
    let data_addr = data_mem.gpu_addr();
    {
        let slice = data_mem.cpu_slice().ok_or(Error::CreationFailed)?;
        slice[0..4].copy_from_slice(&[1, 2, 3, 4]);
    }
    data_mem.flush_cpu_cache(0, 0x100)?;

    let variable_mem = MemBlock::new(&device, 0x1000, mem_flags)?;
    let variable = Variable::new(&variable_mem, 0);
    variable.signal(VAR_OP_SET, 7);
    let _ = variable.read();

    let fence = Fence::new();
    let _ = fence.wait(0);

    let (code_mem, vertex_offset, fragment_offset) = shaders::load_code_mem(&device)?;
    let vertex_shader = Shader::new(&code_mem, vertex_offset);
    let fragment_shader = Shader::new(&code_mem, fragment_offset);
    assert!(vertex_shader.is_valid());
    let _ = vertex_shader.stage();
    let _ = fragment_shader.stage();

    let image_config = ImageLayoutConfig::new(64, 64)
        .with_format(RGBA8_UNORM)
        .with_flags(IMAGE_USAGE_LOAD_STORE)
        .with_type(IMAGE_TYPE_2D)
        .with_ms_mode(sys::DkMsMode_DkMsMode_1x)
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
    view.set_type(IMAGE_TYPE_2D);
    view.set_format(RGBA8_UNORM);
    view.set_swizzle(
        sys::DkImageSwizzle_DkImageSwizzle_Red,
        sys::DkImageSwizzle_DkImageSwizzle_Green,
        sys::DkImageSwizzle_DkImageSwizzle_Blue,
        sys::DkImageSwizzle_DkImageSwizzle_Alpha,
    );
    view.set_ds_source(sys::DkDsSource_DkDsSource_Depth);
    view.set_layers(0, 1);
    view.set_mip_levels(0, 1);

    let image_desc = ImageDescriptor::new(&view, true, false);
    let _ = image_desc.as_bytes();

    let mut sampler = Sampler::new();
    sampler.set_filter(FILTER_LINEAR, FILTER_LINEAR, MIP_FILTER_NONE);
    sampler.set_wrap_mode(WRAP_CLAMP_TO_EDGE, WRAP_CLAMP_TO_EDGE, WRAP_CLAMP_TO_EDGE);
    sampler.set_lod_clamp(0.0, 1.0);
    sampler.set_lod_bias(0.0);
    sampler.set_lod_snap(0.0);
    sampler.set_depth_compare(false, COMPARE_ALWAYS);
    sampler.set_border_color([0.0, 0.0, 0.0, 1.0]);
    sampler.set_border_color_u32([0, 0, 0, u32::MAX]);
    sampler.set_border_color_i32([0, 0, 0, i32::MAX]);
    sampler.set_max_anisotropy(1.0);
    sampler.set_reduction_mode(sys::DkSamplerReduction_DkSamplerReduction_WeightedAverage);
    let sampler_desc = SamplerDescriptor::new(&sampler);
    let _ = sampler_desc.as_bytes();

    let texture_handle = make_texture_handle(0, 0);
    let image_handle = make_image_handle(0);
    let sampler_handle = make_sampler_handle(0);
    let _ = (sampler_handle, image_desc, sampler_desc);

    let rasterizer = rasterizer_state_defaults();
    let mut multisample = multisample_state_defaults();
    multisample_state_set_locations(&mut multisample, &[]);
    let mut color_state = color_state_defaults();
    color_state_set_blend_enable(&mut color_state, 0, false);
    let mut color_write = color_write_state_defaults();
    color_write_state_set_mask(&mut color_write, 0, COLOR_MASK_RGBA);
    let mut blend_state = blend_state_defaults();
    blend_state_set_ops(
        &mut blend_state,
        sys::DkBlendOp_DkBlendOp_Add,
        sys::DkBlendOp_DkBlendOp_Add,
    );
    blend_state_set_factors(
        &mut blend_state,
        sys::DkBlendFactor_DkBlendFactor_One,
        sys::DkBlendFactor_DkBlendFactor_Zero,
        sys::DkBlendFactor_DkBlendFactor_One,
        sys::DkBlendFactor_DkBlendFactor_Zero,
    );
    let depth_stencil = depth_stencil_state_defaults();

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

    let extent = DkBufExtents {
        addr: data_addr,
        size: 256,
    };
    let copy_buf = DkCopyBuf {
        addr: data_addr,
        rowLength: 64,
        imageHeight: 64,
    };
    let image_rect = DkImageRect {
        x: 0,
        y: 0,
        z: 0,
        width: 64,
        height: 64,
        depth: 1,
    };
    let viewport = DkViewport {
        x: 0.0,
        y: 0.0,
        width: 64.0,
        height: 64.0,
        near: 0.0,
        far: 1.0,
    };
    let scissor = DkScissor {
        x: 0,
        y: 0,
        width: 64,
        height: 64,
    };
    let swizzle = DkViewportSwizzle {
        x: sys::DkSwizzle_DkSwizzle_PositiveX,
        y: sys::DkSwizzle_DkSwizzle_PositiveY,
        z: sys::DkSwizzle_DkSwizzle_PositiveZ,
        w: sys::DkSwizzle_DkSwizzle_PositiveW,
    };
    let attrib = vtx_attrib_state(0, 0, ATTRIB_SIZE_4X32, ATTRIB_TYPE_FLOAT);
    let vtx_buffer_state = [DkVtxBufferState {
        stride: 16,
        divisor: 0,
    }];

    cmd.call_list(sub_list);
    cmd.wait_fence(&fence);
    cmd.signal_fence(&fence, false);
    cmd.wait_variable(&variable, VAR_COMPARE_EQUAL, 0);
    cmd.signal_variable(&variable, VAR_OP_SET, 1, sys::DkPipelinePos_DkPipelinePos_Bottom);
    cmd.barrier(BARRIER_FULL, INVALIDATE_L2_CACHE);
    cmd.bind_shaders(STAGE_FLAG_GRAPHICS_MASK, &[&vertex_shader, &fragment_shader]);
    cmd.bind_uniform_buffers(STAGE_VERTEX, 0, &[extent]);
    cmd.bind_uniform_buffer(STAGE_VERTEX, 0, data_addr, 256);
    cmd.bind_storage_buffers(STAGE_VERTEX, 0, &[extent]);
    cmd.bind_storage_buffer(STAGE_VERTEX, 0, data_addr, 256);
    cmd.bind_textures(STAGE_FRAGMENT, 0, &[texture_handle]);
    cmd.bind_texture(STAGE_FRAGMENT, 0, texture_handle);
    cmd.bind_images(STAGE_FRAGMENT, 0, &[image_handle]);
    cmd.bind_image(STAGE_FRAGMENT, 0, image_handle);
    cmd.bind_image_descriptor_set(data_addr, 1);
    cmd.bind_sampler_descriptor_set(data_addr, 1);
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
    cmd.bind_vtx_buffers(0, &[extent]);
    cmd.bind_vtx_buffer(0, data_addr, 256);
    cmd.bind_idx_buffer(sys::DkIdxFormat_DkIdxFormat_Uint16, data_addr);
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
    cmd.set_stencil(sys::DkFace_DkFace_Front, 0xff, 0, 0xff);
    cmd.set_primitive_restart(false, 0xffff);
    cmd.set_patch_size(3);
    cmd.set_tess_outer_levels(1.0, 1.0, 1.0, 1.0);
    cmd.set_tess_inner_levels(1.0, 1.0);
    cmd.set_tile_size(8, 8);
    cmd.tiled_cache_op(sys::DkTiledCacheOp_DkTiledCacheOp_Flush);
    cmd.clear_color(0, COLOR_MASK_RGBA, &[0u8; 16]);
    cmd.clear_color_float(0, COLOR_MASK_RGBA, 0.0, 0.0, 0.0, 1.0);
    cmd.clear_color_uint(0, COLOR_MASK_RGBA, 0, 0, 0, u32::MAX);
    cmd.clear_color_sint(0, COLOR_MASK_RGBA, 0, 0, 0, i32::MAX);
    cmd.clear_depth_stencil(true, 1.0, 0xff, 0);
    cmd.discard_color(0);
    cmd.discard_depth_stencil();
    cmd.resolve_depth_values();
    cmd.draw(PRIMITIVE_TRIANGLES, 3, 1, 0, 0);
    cmd.draw_indirect(PRIMITIVE_TRIANGLES, data_addr);
    cmd.draw_indexed(PRIMITIVE_TRIANGLES, 3, 1, 0, 0, 0);
    cmd.draw_indexed_indirect(PRIMITIVE_TRIANGLES, data_addr);
    cmd.dispatch_compute(1, 1, 1);
    cmd.dispatch_compute_indirect(data_addr);
    cmd.push_constants(data_addr, 256, 0, &[0u8; 16]);
    cmd.push_data(data_addr, &[0u8; 16]);
    cmd.copy_buffer(data_addr, data_addr, 16);
    cmd.copy_image(&view, &image_rect, &view, &image_rect, 0);
    cmd.blit_image(&view, &image_rect, &view, &image_rect, 0, 1);
    cmd.resolve_image(&view, &view);
    cmd.copy_buffer_to_image(&copy_buf, &view, &image_rect, 0);
    cmd.copy_image_to_buffer(&view, &image_rect, &copy_buf, 0);
    cmd.report_counter(sys::DkCounter_DkCounter_Timestamp, data_addr);
    cmd.report_value(1, data_addr);
    cmd.reset_counter(sys::DkCounter_DkCounter_Timestamp);

    let _list = cmd.finish_list();
    Ok(())
}
