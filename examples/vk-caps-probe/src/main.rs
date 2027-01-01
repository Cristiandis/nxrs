//! Probe the Switch Vulkan device (switch-mesa NVK) capabilities.
//!
//! Build with `NVK_SDK=/path/to/stage-vk cargo nxrs build vk-caps-probe`.
//! Results are written to `sdmc:/vk-caps-probe.log`.

#![no_std]
#![no_main]

extern crate alloc;
extern crate nxrs;
use nxrs_gui::theme::DARK;

use alloc::string::String;
use core::ffi::{CStr, c_char, c_void};
use core::fmt::Write as _;
use core::mem::{transmute_copy, zeroed};
use core::ptr::{null, null_mut};
use core::sync::atomic::{AtomicPtr, Ordering};

const API_VERSION_1_2: u32 = 4_202_496;
const S_TYPE_PHYSICAL_DEVICE_FEATURES_2: u32 = 1_000_059_000;
const S_TYPE_PHYSICAL_DEVICE_PROPERTIES_2: u32 = 1_000_059_001;
const S_TYPE_PHYSICAL_DEVICE_SUBGROUP_PROPERTIES: u32 = 1_000_094_000;
const S_TYPE_PHYSICAL_DEVICE_VULKAN_1_2_FEATURES: u32 = 51;
const S_TYPE_PHYSICAL_DEVICE_MAINTENANCE_3_PROPERTIES: u32 = 1_000_168_000;
const S_TYPE_PHYSICAL_DEVICE_FLOAT_CONTROLS_PROPERTIES: u32 = 1_000_197_000;

const FORMAT_FEATURE_SAMPLED_IMAGE: u32 = 1;
const FORMAT_FEATURE_STORAGE_IMAGE: u32 = 2;
const FORMAT_FEATURE_STORAGE_IMAGE_ATOMIC: u32 = 4;
const FORMAT_FEATURE_COLOR_ATTACHMENT: u32 = 128;
const FORMAT_FEATURE_TRANSFER_SRC: u32 = 16384;

unsafe extern "C" {
    fn vkCreateInstance(
        create_info: *const InstanceCreateInfo,
        allocator: *const c_void,
        instance: *mut *mut c_void,
    ) -> i32;
    fn vkGetInstanceProcAddr(instance: *mut c_void, name: *const c_char) -> usize;
    fn fopen(path: *const c_char, mode: *const c_char) -> *mut c_void;
    fn fwrite(ptr: *const c_void, size: usize, nmemb: usize, stream: *mut c_void) -> usize;
    fn fflush(stream: *mut c_void) -> i32;
}

static LOG_FILE: AtomicPtr<c_void> = AtomicPtr::new(null_mut());

fn log(s: &str) {
    unsafe {
        let mut f = LOG_FILE.load(Ordering::Relaxed);
        if f.is_null() {
            f = fopen(c"sdmc:/vk-caps-probe.log".as_ptr(), c"w".as_ptr());
            LOG_FILE.store(f, Ordering::Relaxed);
        }
        if !f.is_null() {
            fwrite(s.as_ptr().cast(), 1, s.len(), f);
            fflush(f);
        }
    }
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
struct Features2 {
    s: u32,
    next: *mut c_void,
    features: [u32; 55],
}

#[repr(C)]
struct Vk12Features {
    s: u32,
    next: *mut c_void,
    fields: [u32; 48],
}

// Layout matches VkPhysicalDeviceProperties (824 bytes on 64-bit).
#[repr(C)]
struct Props {
    api_version: u32,
    driver_version: u32,
    vendor_id: u32,
    device_id: u32,
    device_type: u32,
    name: [u8; 256],
    uuid: [u8; 16],
    _pad: u32,
    limits: [u8; 504],
    sparse: [u32; 6],
}

#[repr(C)]
struct SubgroupProps {
    s: u32,
    next: *mut c_void,
    subgroup_size: u32,
    supported_stages: u32,
    supported_operations: u32,
    quad_operations_in_all_stages: u32,
}

#[repr(C)]
struct Maintenance3Props {
    s: u32,
    next: *mut c_void,
    max_per_set_descriptors: u32,
    max_memory_allocation_size: u64,
}

#[repr(C)]
struct Props2 {
    s: u32,
    next: *mut c_void,
    props: Props,
}

#[repr(C)]
struct FloatControlsProps {
    s: u32,
    next: *mut c_void,
    denorm_behavior_independence: u32,
    rounding_mode_independence: u32,
    signed_zero_inf_nan_preserve_f16: u32,
    signed_zero_inf_nan_preserve_f32: u32,
    signed_zero_inf_nan_preserve_f64: u32,
    denorm_preserve_f16: u32,
    denorm_preserve_f32: u32,
    denorm_preserve_f64: u32,
    denorm_flush_to_zero_f16: u32,
    denorm_flush_to_zero_f32: u32,
    denorm_flush_to_zero_f64: u32,
    rounding_mode_rte_f16: u32,
    rounding_mode_rte_f32: u32,
    rounding_mode_rte_f64: u32,
    rounding_mode_rtz_f16: u32,
    rounding_mode_rtz_f32: u32,
    rounding_mode_rtz_f64: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct MemoryType {
    property_flags: u32,
    heap_index: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct MemoryHeap {
    size: u64,
    flags: u32,
    _pad: u32,
}

#[repr(C)]
struct MemoryProperties {
    memory_type_count: u32,
    memory_types: [MemoryType; 32],
    memory_heap_count: u32,
    memory_heaps: [MemoryHeap; 16],
}

#[repr(C)]
struct FormatProperties {
    linear: u32,
    optimal: u32,
    buffer: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct QueueFamilyProperties {
    queue_flags: u32,
    queue_count: u32,
    timestamp_valid_bits: u32,
    min_image_transfer_granularity: [u32; 3],
}

type PfnFeatures2 = extern "C" fn(*mut c_void, *mut Features2);
type PfnProperties2 = extern "C" fn(*mut c_void, *mut Props2);
type PfnFormatProperties = extern "C" fn(*mut c_void, u32, *mut FormatProperties);
type PfnMemoryProperties = extern "C" fn(*mut c_void, *mut MemoryProperties);
type PfnEnumeratePhysicalDevices = extern "C" fn(*mut c_void, *mut u32, *mut *mut c_void) -> i32;
type PfnQueueFamilyProperties = extern "C" fn(*mut c_void, *mut u32, *mut QueueFamilyProperties);
type PfnDestroyInstance = extern "C" fn(*mut c_void, *const c_void);

unsafe fn load<T: Copy>(instance: *mut c_void, name: &CStr) -> Option<T> {
    let p = unsafe { vkGetInstanceProcAddr(instance, name.as_ptr()) };
    if p == 0 {
        None
    } else {
        Some(unsafe { transmute_copy(&p) })
    }
}

fn lim_u32(limits: &[u8; 504], off: usize) -> u32 {
    unsafe { (limits.as_ptr().add(off) as *const u32).read_unaligned() }
}

fn lim_f32(limits: &[u8; 504], off: usize) -> f32 {
    unsafe { (limits.as_ptr().add(off) as *const f32).read_unaligned() }
}

fn format_name(f: u32) -> Option<&'static str> {
    match f {
        1 => Some("R4G4_UNORM_PACK8"),
        2 => Some("R4G4B4A4_UNORM_PACK16"),
        3 => Some("B4G4R4A4_UNORM_PACK16"),
        4 => Some("R5G6B5_UNORM_PACK16"),
        5 => Some("B5G6R5_UNORM_PACK16"),
        6 => Some("R5G5B5A1_UNORM_PACK16"),
        7 => Some("B5G5R5A1_UNORM_PACK16"),
        8 => Some("A1R5G5B5_UNORM_PACK16"),
        9 => Some("R8_UNORM"),
        10 => Some("R8_SNORM"),
        11 => Some("R8_USCALED"),
        12 => Some("R8_SSCALED"),
        13 => Some("R8_UINT"),
        14 => Some("R8_SINT"),
        15 => Some("R8_SRGB"),
        16 => Some("R8G8_UNORM"),
        17 => Some("R8G8_SNORM"),
        18 => Some("R8G8_USCALED"),
        19 => Some("R8G8_SSCALED"),
        20 => Some("R8G8_UINT"),
        21 => Some("R8G8_SINT"),
        22 => Some("R8G8_SRGB"),
        23 => Some("R8G8B8_UNORM"),
        24 => Some("R8G8B8_SNORM"),
        25 => Some("R8G8B8_USCALED"),
        26 => Some("R8G8B8_SSCALED"),
        27 => Some("R8G8B8_UINT"),
        28 => Some("R8G8B8_SINT"),
        29 => Some("R8G8B8_SRGB"),
        30 => Some("B8G8R8_UNORM"),
        31 => Some("B8G8R8_SNORM"),
        32 => Some("B8G8R8_USCALED"),
        33 => Some("B8G8R8_SSCALED"),
        34 => Some("B8G8R8_UINT"),
        35 => Some("B8G8R8_SINT"),
        36 => Some("B8G8R8_SRGB"),
        37 => Some("R8G8B8A8_UNORM"),
        38 => Some("R8G8B8A8_SNORM"),
        39 => Some("R8G8B8A8_USCALED"),
        40 => Some("R8G8B8A8_SSCALED"),
        41 => Some("R8G8B8A8_UINT"),
        42 => Some("R8G8B8A8_SINT"),
        43 => Some("R8G8B8A8_SRGB"),
        44 => Some("B8G8R8A8_UNORM"),
        45 => Some("B8G8R8A8_SNORM"),
        46 => Some("B8G8R8A8_USCALED"),
        47 => Some("B8G8R8A8_SSCALED"),
        48 => Some("B8G8R8A8_UINT"),
        49 => Some("B8G8R8A8_SINT"),
        50 => Some("B8G8R8A8_SRGB"),
        51 => Some("A8B8G8R8_UNORM_PACK32"),
        52 => Some("A8B8G8R8_SNORM_PACK32"),
        53 => Some("A8B8G8R8_USCALED_PACK32"),
        54 => Some("A8B8G8R8_SSCALED_PACK32"),
        55 => Some("A8B8G8R8_UINT_PACK32"),
        56 => Some("A8B8G8R8_SINT_PACK32"),
        57 => Some("A8B8G8R8_SRGB_PACK32"),
        58 => Some("A2R10G10B10_UNORM_PACK32"),
        59 => Some("A2R10G10B10_SNORM_PACK32"),
        60 => Some("A2R10G10B10_USCALED_PACK32"),
        61 => Some("A2R10G10B10_SSCALED_PACK32"),
        62 => Some("A2R10G10B10_UINT_PACK32"),
        63 => Some("A2R10G10B10_SINT_PACK32"),
        64 => Some("A2B10G10R10_UNORM_PACK32"),
        65 => Some("A2B10G10R10_SNORM_PACK32"),
        66 => Some("A2B10G10R10_USCALED_PACK32"),
        67 => Some("A2B10G10R10_SSCALED_PACK32"),
        68 => Some("A2B10G10R10_UINT_PACK32"),
        69 => Some("A2B10G10R10_SINT_PACK32"),
        70 => Some("R16_UNORM"),
        71 => Some("R16_SNORM"),
        72 => Some("R16_USCALED"),
        73 => Some("R16_SSCALED"),
        74 => Some("R16_UINT"),
        75 => Some("R16_SINT"),
        76 => Some("R16_SFLOAT"),
        77 => Some("R16G16_UNORM"),
        78 => Some("R16G16_SNORM"),
        79 => Some("R16G16_USCALED"),
        80 => Some("R16G16_SSCALED"),
        81 => Some("R16G16_UINT"),
        82 => Some("R16G16_SINT"),
        83 => Some("R16G16_SFLOAT"),
        84 => Some("R16G16B16_UNORM"),
        85 => Some("R16G16B16_SNORM"),
        86 => Some("R16G16B16_USCALED"),
        87 => Some("R16G16B16_SSCALED"),
        88 => Some("R16G16B16_UINT"),
        89 => Some("R16G16B16_SINT"),
        90 => Some("R16G16B16_SFLOAT"),
        91 => Some("R16G16B16A16_UNORM"),
        92 => Some("R16G16B16A16_SNORM"),
        93 => Some("R16G16B16A16_USCALED"),
        94 => Some("R16G16B16A16_SSCALED"),
        95 => Some("R16G16B16A16_UINT"),
        96 => Some("R16G16B16A16_SINT"),
        97 => Some("R16G16B16A16_SFLOAT"),
        98 => Some("R32_UINT"),
        99 => Some("R32_SINT"),
        100 => Some("R32_SFLOAT"),
        101 => Some("R32G32_UINT"),
        102 => Some("R32G32_SINT"),
        103 => Some("R32G32_SFLOAT"),
        104 => Some("R32G32B32_UINT"),
        105 => Some("R32G32B32_SINT"),
        106 => Some("R32G32B32_SFLOAT"),
        107 => Some("R32G32B32A32_UINT"),
        108 => Some("R32G32B32A32_SINT"),
        109 => Some("R32G32B32A32_SFLOAT"),
        110 => Some("R64_UINT"),
        111 => Some("R64_SINT"),
        112 => Some("R64_SFLOAT"),
        113 => Some("R64G64_UINT"),
        114 => Some("R64G64_SINT"),
        115 => Some("R64G64_SFLOAT"),
        116 => Some("R64G64B64_UINT"),
        117 => Some("R64G64B64_SINT"),
        118 => Some("R64G64B64_SFLOAT"),
        119 => Some("R64G64B64A64_UINT"),
        120 => Some("R64G64B64A64_SINT"),
        121 => Some("R64G64B64A64_SFLOAT"),
        122 => Some("B10G11R11_UFLOAT_PACK32"),
        123 => Some("E5B9G9R9_UFLOAT_PACK32"),
        124 => Some("D16_UNORM"),
        125 => Some("X8_D24_UNORM_PACK32"),
        126 => Some("D32_SFLOAT"),
        127 => Some("S8_UINT"),
        128 => Some("D16_UNORM_S8_UINT"),
        129 => Some("D24_UNORM_S8_UINT"),
        130 => Some("D32_SFLOAT_S8_UINT"),
        131 => Some("BC1_RGB_UNORM_BLOCK"),
        132 => Some("BC1_RGB_SRGB_BLOCK"),
        133 => Some("BC1_RGBA_UNORM_BLOCK"),
        134 => Some("BC1_RGBA_SRGB_BLOCK"),
        135 => Some("BC2_UNORM_BLOCK"),
        136 => Some("BC2_SRGB_BLOCK"),
        137 => Some("BC3_UNORM_BLOCK"),
        138 => Some("BC3_SRGB_BLOCK"),
        139 => Some("BC4_UNORM_BLOCK"),
        140 => Some("BC4_SNORM_BLOCK"),
        141 => Some("BC5_UNORM_BLOCK"),
        142 => Some("BC5_SNORM_BLOCK"),
        143 => Some("BC6H_UFLOAT_BLOCK"),
        144 => Some("BC6H_SFLOAT_BLOCK"),
        145 => Some("BC7_UNORM_BLOCK"),
        146 => Some("BC7_SRGB_BLOCK"),
        147 => Some("ETC2_R8G8B8_UNORM_BLOCK"),
        148 => Some("ETC2_R8G8B8_SRGB_BLOCK"),
        149 => Some("ETC2_R8G8B8A1_UNORM_BLOCK"),
        150 => Some("ETC2_R8G8B8A1_SRGB_BLOCK"),
        151 => Some("ETC2_R8G8B8A8_UNORM_BLOCK"),
        152 => Some("ETC2_R8G8B8A8_SRGB_BLOCK"),
        153 => Some("EAC_R11_UNORM_BLOCK"),
        154 => Some("EAC_R11_SNORM_BLOCK"),
        155 => Some("EAC_R11G11_UNORM_BLOCK"),
        156 => Some("EAC_R11G11_SNORM_BLOCK"),
        _ => None,
    }
}

fn run() -> Option<()> {
    let _ = DARK;
    let mut out = String::new();

    let app_name = c"vk-caps-probe";
    let app = ApplicationInfo {
        s: 0,
        next: null(),
        name: app_name.as_ptr(),
        app_version: 1,
        engine: app_name.as_ptr(),
        engine_version: 1,
        api: API_VERSION_1_2,
    };
    let ci = InstanceCreateInfo {
        s: 1,
        next: null(),
        flags: 0,
        app: &app,
        layer_count: 0,
        layers: null(),
        ext_count: 0,
        exts: null(),
    };
    let mut inst: *mut c_void = null_mut();
    let r = unsafe { vkCreateInstance(&ci, null(), &mut inst) };
    if r != 0 || inst.is_null() {
        let _ = writeln!(out, "vkCreateInstance failed: {}", r);
        log(&out);
        return None;
    }
    log("instance ok\n");

    let enumerate: PfnEnumeratePhysicalDevices =
        unsafe { load(inst, c"vkEnumeratePhysicalDevices") }?;
    let feats2_fn: PfnFeatures2 =
        match unsafe { load(inst, c"vkGetPhysicalDeviceFeatures2") } {
            Some(f) => f,
            None => {
                log("vkGetPhysicalDeviceFeatures2 not found\n");
                return None;
            }
        };
    let props2_fn: PfnProperties2 =
        match unsafe { load(inst, c"vkGetPhysicalDeviceProperties2") } {
            Some(f) => f,
            None => {
                log("vkGetPhysicalDeviceProperties2 not found\n");
                return None;
            }
        };
    let format_fn: PfnFormatProperties =
        unsafe { load(inst, c"vkGetPhysicalDeviceFormatProperties") }?;
    let memory_fn: PfnMemoryProperties =
        unsafe { load(inst, c"vkGetPhysicalDeviceMemoryProperties") }?;
    let queue_fn: PfnQueueFamilyProperties =
        unsafe { load(inst, c"vkGetPhysicalDeviceQueueFamilyProperties") }?;
    let destroy_fn: PfnDestroyInstance =
        unsafe { load(inst, c"vkDestroyInstance") }?;

    let mut count = 1u32;
    let mut pdev: *mut c_void = null_mut();
    if unsafe { enumerate(inst, &mut count, &mut pdev) } != 0
        || count == 0
        || pdev.is_null()
    {
        log("no physical device\n");
        return None;
    }

    // Features 2 with Vulkan 1.2 features chained.
    let mut vk12: Vk12Features = unsafe { zeroed() };
    vk12.s = S_TYPE_PHYSICAL_DEVICE_VULKAN_1_2_FEATURES;
    vk12.next = null_mut();
    let mut f2: Features2 = unsafe { zeroed() };
    f2.s = S_TYPE_PHYSICAL_DEVICE_FEATURES_2;
    f2.next = (&mut vk12 as *mut Vk12Features).cast();
    unsafe { feats2_fn(pdev, &mut f2) };

    let base = &f2.features;
    let _ = writeln!(out, "== Features ==");
    let _ = writeln!(
        out,
        "features2.shaderStorageImageWriteWithoutFormat = {} (base VkPhysicalDeviceFeatures)",
        base[32]
    );
    let _ = writeln!(out, "features.shaderStorageImageReadWithoutFormat = {}", base[31]);
    let _ = writeln!(out, "features.shaderStorageImageExtendedFormats = {}", base[29]);
    let _ = writeln!(out, "features.shaderStorageImageMultisample = {}", base[30]);
    let _ = writeln!(out, "features.fragmentStoresAndAtomics = {}", base[26]);
    let _ = writeln!(out, "features.vertexPipelineStoresAndAtomics = {}", base[25]);
    let _ = writeln!(out, "features.shaderImageGatherExtended = {}", base[28]);
    let _ = writeln!(out, "features.shaderInt16 = {}", base[41]);
    let _ = writeln!(out, "features.shaderInt64 = {}", base[40]);
    let _ = writeln!(out, "features.shaderFloat64 = {}", base[39]);
    let f = &vk12.fields;
    let _ = writeln!(out, "== Vulkan 1.2 features ==");
    let _ = writeln!(out, "vulkan12.shaderFloat16 = {}", f[7]);
    let _ = writeln!(out, "vulkan12.storageBuffer8BitAccess = {}", f[2]);
    let _ = writeln!(out, "vulkan12.uniformAndStorageBuffer8BitAccess = {}", f[3]);
    let _ = writeln!(out, "vulkan12.storagePushConstant8 = {}", f[4]);
    let _ = writeln!(out, "vulkan12.shaderInt8 = {}", f[8]);
    let _ = writeln!(out, "vulkan12.hostQueryReset = {}", f[36]);
    let _ = writeln!(out, "vulkan12.timelineSemaphore = {}", f[37]);
    let _ = writeln!(out, "vulkan12.bufferDeviceAddress = {}", f[38]);
    let _ = writeln!(out, "vulkan12.vulkanMemoryModel = {}", f[41]);
    log(&out);
    out.clear();

    // Properties 2 with subgroup and maintenance3 chained.
    let mut sub: SubgroupProps = unsafe { zeroed() };
    sub.s = S_TYPE_PHYSICAL_DEVICE_SUBGROUP_PROPERTIES;
    let mut maint: Maintenance3Props = unsafe { zeroed() };
    maint.s = S_TYPE_PHYSICAL_DEVICE_MAINTENANCE_3_PROPERTIES;
    let mut float_controls: FloatControlsProps = unsafe { zeroed() };
    float_controls.s = S_TYPE_PHYSICAL_DEVICE_FLOAT_CONTROLS_PROPERTIES;
    float_controls.next = null_mut();
    maint.next = (&mut float_controls as *mut FloatControlsProps).cast();
    sub.next = (&mut maint as *mut Maintenance3Props).cast();

    let mut p2: Props2 = unsafe { zeroed() };
    p2.s = S_TYPE_PHYSICAL_DEVICE_PROPERTIES_2;
    p2.next = (&mut sub as *mut SubgroupProps).cast();
    unsafe { props2_fn(pdev, &mut p2) };

    let name_end = p2.props.name.iter().position(|&b| b == 0).unwrap_or(256);
    let name = core::str::from_utf8(&p2.props.name[..name_end]).unwrap_or("<invalid>");
    let _ = writeln!(out, "== Device ==");
    let _ = writeln!(out, "deviceName = {}", name);
    let _ = writeln!(
        out,
        "apiVersion = {}.{}.{}  driverVersion = {:#x}  vendorID = {:#x}  deviceID = {:#x}  type = {}",
        (p2.props.api_version >> 22) & 0x7f,
        (p2.props.api_version >> 12) & 0x3ff,
        p2.props.api_version & 0xfff,
        p2.props.driver_version,
        p2.props.vendor_id,
        p2.props.device_id,
        p2.props.device_type
    );
    let _ = writeln!(
        out,
        "subgroupSize = {}  supportedStages = {:#x}  supportedOperations = {:#x}  quadOperationsInAllStages = {}",
        sub.subgroup_size,
        sub.supported_stages,
        sub.supported_operations,
        sub.quad_operations_in_all_stages
    );
    let _ = writeln!(
        out,
        "subgroup compute supported = {}  basic = {}  ballot = {}  shuffle = {}",
        (sub.supported_stages & 32) != 0,
        (sub.supported_operations & 1) != 0,
        (sub.supported_operations & 8) != 0,
        (sub.supported_operations & 16) != 0
    );
    let _ = writeln!(
        out,
        "maxPerSetDescriptors = {}  maxMemoryAllocationSize = {} bytes ({} MiB)",
        maint.max_per_set_descriptors,
        maint.max_memory_allocation_size,
        maint.max_memory_allocation_size / (1024 * 1024)
    );

    let lim = &p2.props.limits;
    let _ = writeln!(out, "== Float controls ==");
    let _ = writeln!(out, "floatControls.denormBehaviorIndependence = {}", float_controls.denorm_behavior_independence);
    let _ = writeln!(out, "floatControls.roundingModeIndependence = {}", float_controls.rounding_mode_independence);
    let _ = writeln!(out, "floatControls.shaderDenormPreserveFloat32 = {}", float_controls.denorm_preserve_f32);
    let _ = writeln!(out, "floatControls.shaderDenormFlushToZeroFloat32 = {}", float_controls.denorm_flush_to_zero_f32);
    let _ = writeln!(out, "floatControls.shaderDenormFlushToZeroFloat16 = {}", float_controls.denorm_flush_to_zero_f16);
    let _ = writeln!(out, "floatControls.shaderRoundingModeRTEFloat32 = {}", float_controls.rounding_mode_rte_f32);
    let _ = writeln!(out, "floatControls.shaderRoundingModeRTZFloat32 = {}", float_controls.rounding_mode_rtz_f32);
    let _ = writeln!(out, "== Limits ==");
    let _ = writeln!(out, "maxImageDimension2D = {}", lim_u32(lim, 4));
    let _ = writeln!(out, "maxImageDimension3D = {}", lim_u32(lim, 8));
    let _ = writeln!(out, "maxStorageBufferRange = {}", lim_u32(lim, 28));
    let _ = writeln!(out, "maxUniformBufferRange = {}", lim_u32(lim, 24));
    let _ = writeln!(out, "maxMemoryAllocationCount = {}", lim_u32(lim, 36));
    let _ = writeln!(out, "maxBoundDescriptorSets = {}", lim_u32(lim, 64));
    let _ = writeln!(out, "maxPerStageStorageBuffers = {}", lim_u32(lim, 76));
    let _ = writeln!(out, "maxPerStageStorageImages = {}", lim_u32(lim, 84));
    let _ = writeln!(out, "maxComputeSharedMemorySize = {}", lim_u32(lim, 216));
    let _ = writeln!(out, "maxComputeWorkGroupInvocations = {}", lim_u32(lim, 232));
    let _ = writeln!(out, "maxComputeWorkGroupSize = {} x {} x {}", lim_u32(lim, 236), lim_u32(lim, 240), lim_u32(lim, 244));
    let _ = writeln!(out, "maxViewports = {}", lim_u32(lim, 276));
    let _ = writeln!(out, "minStorageBufferOffsetAlignment = {}", lim_u32(lim, 328));
    let _ = writeln!(
        out,
        "maxFramebufferWidth = {}  maxFramebufferHeight = {}",
        lim_u32(lim, 364),
        lim_u32(lim, 368)
    );
    let _ = writeln!(out, "maxColorAttachments = {}", lim_u32(lim, 392));
    let _ = writeln!(out, "timestampPeriod = {} ns", lim_f32(lim, 424));

    // Queue families.
    let mut qcount = 0u32;
    unsafe { queue_fn(pdev, &mut qcount, null_mut()) };
    let mut qs = [QueueFamilyProperties {
        queue_flags: 0,
        queue_count: 0,
        timestamp_valid_bits: 0,
        min_image_transfer_granularity: [0; 3],
    }; 8];
    let qn = core::cmp::min(qcount, 8);
    if qn > 0 {
        let mut qcap = qn;
        unsafe { queue_fn(pdev, &mut qcap, qs.as_mut_ptr()) };
    }
    let _ = writeln!(out, "queueFamilies = {}", qcount);
    for (i, q) in qs.iter().enumerate().take(qn as usize) {
        let _ = writeln!(
            out,
            "  queue[{}]: flags = {:#x} count = {} timestampValidBits = {}",
            i, q.queue_flags, q.queue_count, q.timestamp_valid_bits
        );
    }

    // Memory.
    let mut mem: MemoryProperties = unsafe { zeroed() };
    unsafe { memory_fn(pdev, &mut mem) };
    let _ = writeln!(out, "== Memory ==");
    let _ = writeln!(
        out,
        "memoryTypeCount = {}  memoryHeapCount = {}",
        mem.memory_type_count, mem.memory_heap_count
    );
    for i in 0..core::cmp::min(mem.memory_type_count, 32) as usize {
        let t = mem.memory_types[i];
        let _ = writeln!(
            out,
            "  type[{}]: flags = {:#x} heap = {}",
            i, t.property_flags, t.heap_index
        );
    }
    for i in 0..core::cmp::min(mem.memory_heap_count, 16) as usize {
        let h = mem.memory_heaps[i];
        let _ = writeln!(
            out,
            "  heap[{}]: size = {} bytes ({} MiB) flags = {:#x}",
            i,
            h.size,
            h.size / (1024 * 1024),
            h.flags
        );
    }
    log(&out);
    out.clear();

    // Storage image formats.
    let _ = writeln!(out, "== Storage image formats (optimal tiling) ==");
    let mut nstorage = 0u32;
    for fmt in 1u32..=200 {
        let mut fp: FormatProperties = unsafe { zeroed() };
        unsafe { format_fn(pdev, fmt, &mut fp) };
        if fp.optimal & FORMAT_FEATURE_STORAGE_IMAGE != 0 {
            nstorage += 1;
            let _ = writeln!(
                out,
                "  [{}] {}: optimal={:#x} storage=yes atomic={} sampled={} colorAttach={} transferSrc={} linear={:#x}",
                fmt,
                format_name(fmt).unwrap_or("unknown"),
                fp.optimal,
                (fp.optimal & FORMAT_FEATURE_STORAGE_IMAGE_ATOMIC) != 0,
                (fp.optimal & FORMAT_FEATURE_SAMPLED_IMAGE) != 0,
                (fp.optimal & FORMAT_FEATURE_COLOR_ATTACHMENT) != 0,
                (fp.optimal & FORMAT_FEATURE_TRANSFER_SRC) != 0,
                fp.linear
            );
        }
    }
    let _ = writeln!(out, "storage image format count = {}", nstorage);
    log(&out);

    unsafe { destroy_fn(inst, null()) };
    Some(())
}

#[unsafe(no_mangle)]
pub extern "C" fn main(_argc: i32, _argv: *const *const u8) -> i32 {
    log("vk-caps-probe start\n");
    match run() {
        Some(()) => {
            log("done\n");
            0
        }
        None => {
            log("probe failed before completion (see log)\n");
            1
        }
    }
}
