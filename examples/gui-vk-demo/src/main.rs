//! Temporary demo: nxrs-gui drawn with Vulkan (switch-mesa NVK).
//!
//! Build with `NVK_SDK=/path/to/stage-vk cargo nxrs build gui-vk-demo`.

#![no_std]
#![no_main]

extern crate alloc;

use alloc::vec;
use core::ffi::{c_char, c_void};
use core::mem::zeroed;
use core::ptr::{null, null_mut};
use core::sync::atomic::{AtomicPtr, Ordering};
use nxrs::applet;
use nxrs::hid::TouchScreen;
use nxrs::pad::{Buttons, Pad};
use nxrs::pl::{Pl, SharedFontType};
use nxrs_gui::theme::DARK;
use nxrs_gui::{Item, Key, Mesh, Tab, Text, Ui, VkRenderer, VkTarget};

const WIDTH: u32 = 1280;
const HEIGHT: u32 = 720;
const FORMAT_RGBA8_UNORM: u32 = 37;
const LAYOUT_UNDEFINED: u32 = 0;
const LAYOUT_PRESENT: u32 = 1_000_001_002;
const STAGE_TOP_OF_PIPE: u32 = 0x1;
const STAGE_ALL_COMMANDS: u32 = 0x10000;
const STAGE_COLOR_ATTACHMENT_OUTPUT: u32 = 0x400;
const ACCESS_COLOR_ATTACHMENT_WRITE: u32 = 0x400;
const API_VERSION_1_2: u32 = 4_202_496;

#[repr(C)]
struct Extent2D {
    w: u32,
    h: u32,
}

#[repr(C)]
struct ApplicationInfo {
    s: u32,
    next: *const c_void,
    name: *const c_char,
    app_version: u32,
    engine: *const c_char,
    engine_version: u32,
    api: u32,
}

#[repr(C)]
struct InstanceCreateInfo {
    s: u32,
    next: *const c_void,
    flags: u32,
    app: *const ApplicationInfo,
    layer_count: u32,
    layers: *const *const c_char,
    ext_count: u32,
    exts: *const *const c_char,
}

#[repr(C)]
struct DeviceQueueCreateInfo {
    s: u32,
    next: *const c_void,
    flags: u32,
    family: u32,
    count: u32,
    prio: *const f32,
}

#[repr(C)]
struct DeviceCreateInfo {
    s: u32,
    next: *const c_void,
    flags: u32,
    q_count: u32,
    q: *const DeviceQueueCreateInfo,
    layer_count: u32,
    layers: *const *const c_char,
    ext_count: u32,
    exts: *const *const c_char,
    features: *const c_void,
}

#[repr(C)]
struct ViSurfaceCreateInfo {
    s: u32,
    next: *const c_void,
    flags: u32,
    window: *mut c_void,
}

#[repr(C)]
struct SurfaceCapabilities {
    min_images: u32,
    max_images: u32,
    current: Extent2D,
    min_extent: Extent2D,
    max_extent: Extent2D,
    max_layers: u32,
    supported_transforms: u32,
    current_transform: u32,
    supported_composite: u32,
    supported_usage: u32,
}

#[repr(C)]
struct SwapchainCreateInfo {
    s: u32,
    next: *const c_void,
    flags: u32,
    surface: u64,
    min_images: u32,
    format: u32,
    color_space: u32,
    extent: Extent2D,
    layers: u32,
    usage: u32,
    sharing: u32,
    queue_count: u32,
    queues: *const u32,
    pre_transform: u32,
    composite: u32,
    present_mode: u32,
    clipped: u32,
    old: u64,
}

#[repr(C)]
struct MemoryType {
    flags: u32,
    heap: u32,
}

#[repr(C)]
struct MemoryHeap {
    size: u64,
    flags: u32,
}

#[repr(C)]
struct PhysicalDeviceMemoryProperties {
    type_count: u32,
    types: [MemoryType; 32],
    heap_count: u32,
    heaps: [MemoryHeap; 16],
}

#[repr(C)]
struct CommandPoolCreateInfo {
    s: u32,
    next: *const c_void,
    flags: u32,
    family: u32,
}

#[repr(C)]
struct CommandBufferAllocateInfo {
    s: u32,
    next: *const c_void,
    pool: u64,
    level: u32,
    count: u32,
}

#[repr(C)]
struct CommandBufferBeginInfo {
    s: u32,
    next: *const c_void,
    flags: u32,
    inheritance: *const c_void,
}

#[repr(C)]
struct SemaphoreCreateInfo {
    s: u32,
    next: *const c_void,
    flags: u32,
}

#[repr(C)]
struct SubmitInfo {
    s: u32,
    next: *const c_void,
    wait_count: u32,
    waits: *const u64,
    stages: *const u32,
    cmd_count: u32,
    cmds: *const *mut c_void,
    signal_count: u32,
    signals: *const u64,
}

#[repr(C)]
struct PresentInfo {
    s: u32,
    next: *const c_void,
    wait_count: u32,
    waits: *const u64,
    sc_count: u32,
    scs: *const u64,
    indices: *const u32,
    results: *mut u32,
}

#[repr(C)]
struct ImageSubresourceRange {
    aspect: u32,
    base_mip: u32,
    level_count: u32,
    base_layer: u32,
    layer_count: u32,
}

#[repr(C)]
struct ImageMemoryBarrier {
    s: u32,
    next: *const c_void,
    src_access: u32,
    dst_access: u32,
    old_layout: u32,
    new_layout: u32,
    src_family: u32,
    dst_family: u32,
    image: u64,
    range: ImageSubresourceRange,
}

unsafe extern "C" {
    fn vkCreateInstance(
        info: *const InstanceCreateInfo,
        alloc: *const c_void,
        out: *mut *mut c_void,
    ) -> i32;
    fn vkEnumeratePhysicalDevices(
        inst: *mut c_void,
        count: *mut u32,
        devices: *mut *mut c_void,
    ) -> i32;
    fn vkGetPhysicalDeviceMemoryProperties(
        pdev: *mut c_void,
        out: *mut PhysicalDeviceMemoryProperties,
    );
    fn vkGetPhysicalDeviceSurfaceCapabilitiesKHR(
        pdev: *mut c_void,
        surface: u64,
        out: *mut SurfaceCapabilities,
    ) -> i32;
    fn vkCreateDevice(
        pdev: *mut c_void,
        info: *const DeviceCreateInfo,
        alloc: *const c_void,
        out: *mut *mut c_void,
    ) -> i32;
    fn vkGetDeviceQueue(dev: *mut c_void, family: u32, index: u32, out: *mut *mut c_void);
    fn vkCreateViSurfaceNN(
        inst: *mut c_void,
        info: *const ViSurfaceCreateInfo,
        alloc: *const c_void,
        out: *mut u64,
    ) -> i32;
    fn vkCreateSwapchainKHR(
        dev: *mut c_void,
        info: *const SwapchainCreateInfo,
        alloc: *const c_void,
        out: *mut u64,
    ) -> i32;
    fn vkGetSwapchainImagesKHR(dev: *mut c_void, sc: u64, count: *mut u32, images: *mut u64)
    -> i32;
    fn vkCreateCommandPool(
        dev: *mut c_void,
        info: *const CommandPoolCreateInfo,
        alloc: *const c_void,
        out: *mut u64,
    ) -> i32;
    fn vkAllocateCommandBuffers(
        dev: *mut c_void,
        info: *const CommandBufferAllocateInfo,
        out: *mut *mut c_void,
    ) -> i32;
    fn vkCreateSemaphore(
        dev: *mut c_void,
        info: *const SemaphoreCreateInfo,
        alloc: *const c_void,
        out: *mut u64,
    ) -> i32;
    fn vkAcquireNextImageKHR(
        dev: *mut c_void,
        sc: u64,
        timeout: u64,
        sem: u64,
        fence: u64,
        index: *mut u32,
    ) -> i32;
    fn vkBeginCommandBuffer(cmd: *mut c_void, info: *const CommandBufferBeginInfo) -> i32;
    fn vkEndCommandBuffer(cmd: *mut c_void) -> i32;
    fn vkCmdPipelineBarrier(
        cmd: *mut c_void,
        src_stage: u32,
        dst_stage: u32,
        flags: u32,
        mem_count: u32,
        mems: *const c_void,
        buf_count: u32,
        bufs: *const c_void,
        img_count: u32,
        imgs: *const ImageMemoryBarrier,
    );
    fn vkQueueSubmit(queue: *mut c_void, count: u32, submits: *const SubmitInfo, fence: u64)
    -> i32;
    fn vkQueuePresentKHR(queue: *mut c_void, info: *const PresentInfo) -> i32;
    fn vkGetDeviceProcAddr(dev: *mut c_void, name: *const c_char) -> usize;
    fn vkDeviceWaitIdle(dev: *mut c_void) -> i32;
    fn vkDestroySemaphore(dev: *mut c_void, sem: u64, alloc: *const c_void);
    fn vkDestroyCommandPool(dev: *mut c_void, pool: u64, alloc: *const c_void);
    fn vkDestroySwapchainKHR(dev: *mut c_void, sc: u64, alloc: *const c_void);
    fn vkDestroySurfaceKHR(inst: *mut c_void, surface: u64, alloc: *const c_void);
    fn vkDestroyDevice(dev: *mut c_void, alloc: *const c_void);
    fn vkDestroyInstance(inst: *mut c_void, alloc: *const c_void);
    fn nwindowGetDefault() -> *mut c_void;
    fn fopen(path: *const c_char, mode: *const c_char) -> *mut c_void;
    fn fwrite(ptr: *const c_void, size: usize, nmemb: usize, stream: *mut c_void) -> usize;
    fn fflush(stream: *mut c_void) -> i32;
}

static LOG_FILE: AtomicPtr<c_void> = AtomicPtr::new(null_mut());

fn log(s: &str) {
    unsafe {
        let mut f = LOG_FILE.load(Ordering::Relaxed);
        if f.is_null() {
            f = fopen(c"sdmc:/gui-vk-demo.log".as_ptr(), c"w".as_ptr());
            LOG_FILE.store(f, Ordering::Relaxed);
        }
        if !f.is_null() {
            fwrite(s.as_ptr().cast(), 1, s.len(), f);
            fflush(f);
        }
    }
}

const KEYS: [(Buttons, Key); 6] = [
    (Buttons::UP.union(Buttons::STICK_L_UP), Key::Up),
    (Buttons::DOWN.union(Buttons::STICK_L_DOWN), Key::Down),
    (Buttons::LEFT.union(Buttons::STICK_L_LEFT), Key::Left),
    (Buttons::RIGHT.union(Buttons::STICK_L_RIGHT), Key::Right),
    (Buttons::A, Key::A),
    (Buttons::B, Key::B),
];

fn make_ui() -> Ui {
    let items = vec![
        Item::header("Rendered with NVK"),
        Item::primary_button(1, "Primary button"),
        Item::toggle(2, "Toggle me", true),
        Item::selector(
            3,
            "Language",
            ["Automatic", "English", "Italiano", "Français"],
            0,
        ),
        Item::slider(4, "Volume", 40),
        Item::progress(6, "Progress", 65),
        Item::Spinner,
        Item::text_input(5, "Name", "")
            .with_placeholder("Enter your name")
            .with_max_len(32),
        Item::label("Press + to exit."),
    ];
    Ui::new("nxrs-gui Vulkan demo", vec![Tab::new("Vulkan", items)])
}

fn run() -> Option<()> {
    log("start\n");
    let pl = Pl::open().ok()??;
    log("pl ok\n");
    let font = pl.shared_font(SharedFontType::Standard).ok()?;
    log("font ok\n");
    let mut text = Text::new(font.data())?;
    log("text ok\n");
    let mut ui = make_ui();
    let theme = DARK;
    let mut pad = Pad::new_default();
    let touch = TouchScreen::new();
    let mut touch_prev = false;
    let mut touch_start = (0i32, 0i32);
    let mut touch_moved = false;
    let mut touch_item: Option<usize> = None;
    let mut touch_is_slider = false;
    let mut mesh = Mesh::default();
    let mut tick = 0u32;

    unsafe {
        let app = ApplicationInfo {
            s: 0,
            next: null(),
            name: c"nxrs-gui vk".as_ptr(),
            app_version: 0,
            engine: null(),
            engine_version: 0,
            api: API_VERSION_1_2,
        };
        let exts = [c"VK_KHR_surface".as_ptr(), c"VK_NN_vi_surface".as_ptr()];
        let ici = InstanceCreateInfo {
            s: 1,
            next: null(),
            flags: 0,
            app: &app,
            layer_count: 0,
            layers: null(),
            ext_count: exts.len() as u32,
            exts: exts.as_ptr(),
        };
        log("creating instance\n");
        let mut inst: *mut c_void = null_mut();
        let r = vkCreateInstance(&ici, null(), &mut inst);
        log("instance result\n");
        if r != 0 {
            log("vkCreateInstance failed\n");
            return None;
        }

        let mut pdev: *mut c_void = null_mut();
        let mut count = 1u32;
        log("enumerating devices\n");
        if vkEnumeratePhysicalDevices(inst, &mut count, &mut pdev) != 0
            || count == 0
            || pdev.is_null()
        {
            log("no physical device\n");
            vkDestroyInstance(inst, null());
            return None;
        }
        log("physical device ok\n");

        let mut mem: PhysicalDeviceMemoryProperties = zeroed();
        vkGetPhysicalDeviceMemoryProperties(pdev, &mut mem);
        let mut host_type = u32::MAX;
        for i in 0..mem.type_count {
            if mem.types[i as usize].flags & 0x6 == 0x6 {
                host_type = i;
                break;
            }
        }
        if host_type == u32::MAX {
            log("no host memory type\n");
            vkDestroyInstance(inst, null());
            return None;
        }
        log("memory type ok\n");

        let prio = 1.0f32;
        let qci = DeviceQueueCreateInfo {
            s: 2,
            next: null(),
            flags: 0,
            family: 0,
            count: 1,
            prio: &prio,
        };
        let dev_exts = [c"VK_KHR_swapchain".as_ptr()];
        let dci = DeviceCreateInfo {
            s: 3,
            next: null(),
            flags: 0,
            q_count: 1,
            q: &qci,
            layer_count: 0,
            layers: null(),
            ext_count: 1,
            exts: dev_exts.as_ptr(),
            features: null(),
        };
        let mut dev: *mut c_void = null_mut();
        log("creating device\n");
        if vkCreateDevice(pdev, &dci, null(), &mut dev) != 0 {
            log("vkCreateDevice failed\n");
            vkDestroyInstance(inst, null());
            return None;
        }
        log("device ok\n");

        let mut queue: *mut c_void = null_mut();
        vkGetDeviceQueue(dev, 0, 0, &mut queue);

        let vci = ViSurfaceCreateInfo {
            s: 1_000_062_000,
            next: null(),
            flags: 0,
            window: nwindowGetDefault(),
        };
        let mut surface = 0u64;
        log("creating surface\n");
        if vkCreateViSurfaceNN(inst, &vci, null(), &mut surface) != 0 {
            log("vkCreateViSurfaceNN failed\n");
            vkDestroyDevice(dev, null());
            vkDestroyInstance(inst, null());
            return None;
        }
        log("surface ok\n");

        let mut caps: SurfaceCapabilities = zeroed();
        let _ = vkGetPhysicalDeviceSurfaceCapabilitiesKHR(pdev, surface, &mut caps);
        let min_images = if caps.max_images > 0 && caps.min_images + 1 <= caps.max_images {
            caps.min_images + 1
        } else {
            caps.min_images
        };
        let sci = SwapchainCreateInfo {
            s: 1_000_001_000,
            next: null(),
            flags: 0,
            surface,
            min_images,
            format: FORMAT_RGBA8_UNORM,
            color_space: 0,
            extent: Extent2D {
                w: WIDTH,
                h: HEIGHT,
            },
            layers: 1,
            usage: 0x10 | 0x2,
            sharing: 0,
            queue_count: 0,
            queues: null(),
            pre_transform: 1,
            composite: 1,
            present_mode: 2,
            clipped: 1,
            old: 0,
        };
        let mut swapchain = 0u64;
        log("creating swapchain\n");
        if vkCreateSwapchainKHR(dev, &sci, null(), &mut swapchain) != 0 {
            log("vkCreateSwapchainKHR failed\n");
            vkDestroySurfaceKHR(inst, surface, null());
            vkDestroyDevice(dev, null());
            vkDestroyInstance(inst, null());
            return None;
        }

        log("swapchain ok\n");
        let mut nimg = 0u32;
        vkGetSwapchainImagesKHR(dev, swapchain, &mut nimg, null_mut());
        if nimg == 0 {
            log("no swapchain images\n");
            vkDestroySwapchainKHR(dev, swapchain, null());
            vkDestroySurfaceKHR(inst, surface, null());
            vkDestroyDevice(dev, null());
            vkDestroyInstance(inst, null());
            return None;
        }
        let mut images = vec![0u64; nimg as usize];
        vkGetSwapchainImagesKHR(dev, swapchain, &mut nimg, images.as_mut_ptr());
        log("images ok\n");

        let cpi = CommandPoolCreateInfo {
            s: 39,
            next: null(),
            flags: 0,
            family: 0,
        };
        let mut pool = 0u64;
        log("creating command pool\n");
        if vkCreateCommandPool(dev, &cpi, null(), &mut pool) != 0 {
            log("vkCreateCommandPool failed\n");
            vkDestroySwapchainKHR(dev, swapchain, null());
            vkDestroySurfaceKHR(inst, surface, null());
            vkDestroyDevice(dev, null());
            vkDestroyInstance(inst, null());
            return None;
        }
        let cai = CommandBufferAllocateInfo {
            s: 40,
            next: null(),
            pool,
            level: 0,
            count: 1,
        };
        let mut cmd: *mut c_void = null_mut();
        if vkAllocateCommandBuffers(dev, &cai, &mut cmd) != 0 {
            log("vkAllocateCommandBuffers failed\n");
            vkDestroyCommandPool(dev, pool, null());
            vkDestroySwapchainKHR(dev, swapchain, null());
            vkDestroySurfaceKHR(inst, surface, null());
            vkDestroyDevice(dev, null());
            vkDestroyInstance(inst, null());
            return None;
        }

        let semi = SemaphoreCreateInfo {
            s: 9,
            next: null(),
            flags: 0,
        };
        let mut acquired = 0u64;
        let mut rendered = 0u64;
        vkCreateSemaphore(dev, &semi, null(), &mut acquired);
        vkCreateSemaphore(dev, &semi, null(), &mut rendered);

        let target = VkTarget {
            device: dev,
            get_proc: vkGetDeviceProcAddr,
            host_memory_type: host_type,
            format: FORMAT_RGBA8_UNORM,
            width: WIDTH,
            height: HEIGHT,
            images: &images,
        };
        log("creating renderer\n");
        let mut renderer = match VkRenderer::new(&target) {
            Some(r) => r,
            None => {
                log("VkRenderer::new failed\n");
                vkDestroySemaphore(dev, acquired, null());
                vkDestroySemaphore(dev, rendered, null());
                vkDestroyCommandPool(dev, pool, null());
                vkDestroySwapchainKHR(dev, swapchain, null());
                vkDestroySurfaceKHR(inst, surface, null());
                vkDestroyDevice(dev, null());
                vkDestroyInstance(inst, null());
                return None;
            }
        };
        let mut ready = vec![false; images.len()];
        log("renderer ok, entering loop\n");

        while applet::main_loop() {
            pad.update();
            if pad.pressed_down(Buttons::PLUS) {
                break;
            }
            let down = pad.buttons_down();
            for (mask, key) in KEYS {
                if down.intersects(mask) {
                    let _ = ui.input(key);
                }
            }

            // Touch input, same handling as the deko3d presenter.
            let touch_point = touch.first_touch();
            if let Some(point) = touch_point {
                let (x, y) = (point.x, point.y);
                if !touch_prev {
                    touch_prev = true;
                    touch_start = (x, y);
                    touch_moved = false;
                    touch_item = ui.item_index_at(x, y);
                    touch_is_slider = touch_item.map(|i| ui.is_slider(i)).unwrap_or(false);
                } else {
                    let dx = x - touch_start.0;
                    let dy = y - touch_start.1;
                    if !touch_moved && (dx.abs() > 10 || dy.abs() > 10) {
                        touch_moved = true;
                    }
                    if touch_moved {
                        if touch_is_slider {
                            if let Some(idx) = touch_item {
                                let _ = ui.drag_slider(idx, x);
                            }
                        } else {
                            ui.scroll_by(-dy);
                        }
                        touch_start = (x, y);
                    }
                }
            } else if touch_prev {
                touch_prev = false;
                if !touch_moved {
                    let _ = ui.touch(touch_start.0, touch_start.1);
                }
            }

            mesh.build(&mut text, |canvas| ui.draw(canvas, &theme, tick));
            renderer.upload(&mesh);

            let mut index = 0u32;
            if vkAcquireNextImageKHR(dev, swapchain, u64::MAX, acquired, 0, &mut index) != 0 {
                break;
            }
            if index as usize >= images.len() {
                break;
            }

            let begin = CommandBufferBeginInfo {
                s: 42,
                next: null(),
                flags: 1,
                inheritance: null(),
            };
            vkBeginCommandBuffer(cmd, &begin);
            if !ready[index as usize] {
                let barrier = ImageMemoryBarrier {
                    s: 45,
                    next: null(),
                    src_access: 0,
                    dst_access: ACCESS_COLOR_ATTACHMENT_WRITE,
                    old_layout: LAYOUT_UNDEFINED,
                    new_layout: LAYOUT_PRESENT,
                    src_family: u32::MAX,
                    dst_family: u32::MAX,
                    image: images[index as usize],
                    range: ImageSubresourceRange {
                        aspect: 1,
                        base_mip: 0,
                        level_count: 1,
                        base_layer: 0,
                        layer_count: 1,
                    },
                };
                vkCmdPipelineBarrier(
                    cmd,
                    STAGE_TOP_OF_PIPE,
                    STAGE_COLOR_ATTACHMENT_OUTPUT,
                    0,
                    0,
                    null(),
                    0,
                    null(),
                    1,
                    &barrier,
                );
                ready[index as usize] = true;
            }
            renderer.record(cmd, index as usize);
            vkEndCommandBuffer(cmd);

            let stage = STAGE_ALL_COMMANDS;
            let submit = SubmitInfo {
                s: 4,
                next: null(),
                wait_count: 1,
                waits: &acquired,
                stages: &stage,
                cmd_count: 1,
                cmds: &cmd,
                signal_count: 1,
                signals: &rendered,
            };
            if vkQueueSubmit(queue, 1, &submit, 0) != 0 {
                break;
            }
            let present = PresentInfo {
                s: 1_000_001_001,
                next: null(),
                wait_count: 1,
                waits: &rendered,
                sc_count: 1,
                scs: &swapchain,
                indices: &index,
                results: null_mut(),
            };
            let _ = vkQueuePresentKHR(queue, &present);
            vkDeviceWaitIdle(dev);
            tick = tick.wrapping_add(1);
        }

        log("loop ended\n");
        vkDeviceWaitIdle(dev);
        renderer.destroy();
        vkDestroySemaphore(dev, acquired, null());
        vkDestroySemaphore(dev, rendered, null());
        vkDestroyCommandPool(dev, pool, null());
        vkDestroySwapchainKHR(dev, swapchain, null());
        vkDestroySurfaceKHR(inst, surface, null());
        vkDestroyDevice(dev, null());
        vkDestroyInstance(inst, null());
    }
    Some(())
}

#[unsafe(no_mangle)]
pub extern "C" fn main(_argc: i32, _argv: *const *const u8) -> i32 {
    if run().is_some() { 0 } else { 1 }
}
