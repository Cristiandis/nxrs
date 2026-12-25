//! Main deko3d triangle demo.

use crate::api_tour;
use crate::shaders;
use nxrs::{applet, pad::{Buttons, Pad}};
use nxrs_deko3d::*;

const WIDTH: u32 = 1280;
const HEIGHT: u32 = 720;
const FB_NUM: usize = 2;
const CMD_MEM_SIZE: u32 = 16 * 1024;

pub(crate) fn run() -> Result<()> {
    api_tour::run()?;

    let flags = DeviceFlags::from_raw(
        DeviceFlags::DEPTH_ZERO_TO_ONE.bits() | DeviceFlags::ORIGIN_UPPER_LEFT.bits(),
    );
    let device = Device::with_flags(flags)?;

    let image_config = ImageLayoutConfig::new(WIDTH, HEIGHT)
        .with_format(RGBA8_UNORM)
        .with_flags(IMAGE_USAGE_RENDER | IMAGE_USAGE_PRESENT | IMAGE_HW_COMPRESSION);
    let layout = ImageLayout::new(&device, image_config);
    let image_size = layout.size();
    let image_align = layout.alignment() as u64;
    let stride = ((image_size + image_align - 1) / image_align * image_align) as u32;
    let image_mem = MemBlock::new(
        &device,
        stride * FB_NUM as u32,
        MemBlockFlags::GPU_CACHED | MemBlockFlags::IMAGE,
    )?;
    let mut images = alloc::vec::Vec::with_capacity(FB_NUM);
    for i in 0..FB_NUM {
        images.push(Image::new(&layout, &image_mem, stride * i as u32)?);
    }

    let mut swapchain = Swapchain::new(&device, &images)?;
    swapchain.set_crop(0, 0, WIDTH as i32, HEIGHT as i32);
    swapchain.set_swap_interval(1);

    let (code_mem, vertex_offset, fragment_offset) = shaders::load_code_mem(&device)?;
    let vertex_shader = Shader::new(&code_mem, vertex_offset);
    let fragment_shader = Shader::new(&code_mem, fragment_offset);

    let cmd_mem = MemBlock::new(
        &device,
        CMD_MEM_SIZE,
        MemBlockFlags::CPU_UNCACHED | MemBlockFlags::GPU_CACHED,
    )?;
    let mut cmdbuf = CmdBuf::new(&device)?;
    cmdbuf.add_memory(&cmd_mem, 0, CMD_MEM_SIZE);

    let config = QueueConfig::new(QueueFlags::GRAPHICS);
    let mut queue = Queue::with_config(&device, config)?;

    let viewport = DkViewport {
        x: 0.0,
        y: 0.0,
        width: WIDTH as f32,
        height: HEIGHT as f32,
        near: 0.0,
        far: 1.0,
    };
    let scissor = DkScissor {
        x: 0,
        y: 0,
        width: WIDTH,
        height: HEIGHT,
    };
    let rasterizer = rasterizer_state_defaults();
    let mut color_state = color_state_defaults();
    color_state_set_blend_enable(&mut color_state, 0, false);
    let mut color_write = color_write_state_defaults();
    color_write_state_set_mask(&mut color_write, 0, COLOR_MASK_RGBA);

    let mut pad = Pad::new_default();
    let frame_fence = Fence::new();
    let mut frame = 0u32;

    while applet::main_loop() {
        pad.update();
        if pad.pressed_down(Buttons::PLUS) {
            break;
        }

        let slot = if frame == 0 {
            let (slot, fence) = swapchain.acquire_image();
            queue.wait_fence(&fence);
            slot
        } else {
            queue.acquire_image(&swapchain)
        };
        if slot < 0 || slot as usize >= FB_NUM {
            continue;
        }
        let target = ImageView::new(&images[slot as usize]);

        cmdbuf.clear();
        cmdbuf.bind_render_target(&target, None);
        cmdbuf.set_viewports(0, &[viewport]);
        cmdbuf.set_scissors(0, &[scissor]);
        cmdbuf.clear_color_float(0, COLOR_MASK_RGBA, 0.06, 0.08, 0.12, 1.0);
        cmdbuf.bind_shaders(STAGE_FLAG_GRAPHICS_MASK, &[&vertex_shader, &fragment_shader]);
        cmdbuf.bind_rasterizer_state(&rasterizer);
        cmdbuf.bind_color_state(&color_state);
        cmdbuf.bind_color_write_state(&color_write);
        cmdbuf.draw(PRIMITIVE_TRIANGLES, 3, 1, 0, 0);
        let list = cmdbuf.finish_list();
        queue.submit_commands(list);
        queue.present_image(&swapchain, slot);
        queue.signal_fence(&frame_fence, true);
        queue.flush();
        frame_fence.wait(-1)?;
        frame += 1;
    }

    queue.wait_idle();
    Ok(())
}
