//! Image layout, image, view, and descriptor wrappers.

use crate::device::Device;
use crate::enums::{DsSource, ImageFormat, ImageSwizzle, ImageType, MsMode};
use crate::error::{Error, Result};
use crate::flags::define_flags;
use crate::memory::{MemBlock, MemBlockInner};
use alloc::rc::Rc;
use core::mem;
use deko3d_sys as sys;

define_flags! {
    /// How an image is stored and what it is used for.
    pub struct ImageFlags {
        /// The GPU's native storage order (the default).
        BLOCK_LINEAR = sys::DkImageFlags_BlockLinear;
        /// Rows are stored one after another.
        PITCH_LINEAR = sys::DkImageFlags_PitchLinear;
        /// Uses the tile size in `pitch_stride`.
        CUSTOM_TILE_SIZE = sys::DkImageFlags_CustomTileSize;
        /// Lets the GPU compress the image.
        HW_COMPRESSION = sys::DkImageFlags_HwCompression;
        /// Allows fast clears of `Z16` images.
        Z16_ENABLE_ZBC = sys::DkImageFlags_Z16EnableZbc;
        /// The image is a render target.
        USAGE_RENDER = sys::DkImageFlags_UsageRender;
        /// Shaders load from and store to the image.
        USAGE_LOAD_STORE = sys::DkImageFlags_UsageLoadStore;
        /// The image is shown on the screen.
        USAGE_PRESENT = sys::DkImageFlags_UsagePresent;
        /// The image is copied with the 2D engine.
        USAGE_2D_ENGINE = sys::DkImageFlags_Usage2DEngine;
        /// The image is used by the video hardware.
        USAGE_VIDEO = sys::DkImageFlags_UsageVideo;
    }
}

/// Layout configuration for an image.
#[derive(Copy, Clone, Debug)]
pub struct ImageLayoutConfig {
    /// Image type. Defaults to [`ImageType::D2`].
    pub image_type: ImageType,
    /// Image flags. Defaults to none.
    pub flags: ImageFlags,
    /// Image format.
    pub format: ImageFormat,
    /// Multisample mode. Defaults to [`MsMode::X1`].
    pub ms_mode: MsMode,
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// Depth in layers.
    pub depth: u32,
    /// Number of mip levels.
    pub mip_levels: u32,
    /// Pitch stride for pitch linear images, or tile size for block linear
    /// images.
    pub pitch_stride: u32,
}

impl ImageLayoutConfig {
    /// Creates a 2D image layout with one mip level.
    pub const fn new(width: u32, height: u32, format: ImageFormat) -> Self {
        Self {
            image_type: ImageType::D2,
            flags: ImageFlags::BLOCK_LINEAR,
            format,
            ms_mode: MsMode::X1,
            width,
            height,
            depth: 0,
            mip_levels: 1,
            pitch_stride: 0,
        }
    }

    /// Sets the image flags.
    pub const fn with_flags(mut self, flags: ImageFlags) -> Self {
        self.flags = flags;
        self
    }

    /// Sets the image type.
    pub const fn with_type(mut self, image_type: ImageType) -> Self {
        self.image_type = image_type;
        self
    }

    /// Sets the multisample mode.
    pub const fn with_ms_mode(mut self, ms_mode: MsMode) -> Self {
        self.ms_mode = ms_mode;
        self
    }

    /// Sets the depth.
    pub const fn with_depth(mut self, depth: u32) -> Self {
        self.depth = depth;
        self
    }

    /// Sets the mip level count.
    pub const fn with_mip_levels(mut self, mip_levels: u32) -> Self {
        self.mip_levels = mip_levels;
        self
    }
}

/// An image layout.
pub struct ImageLayout {
    raw: sys::DkImageLayout,
    config: ImageLayoutConfig,
}

impl ImageLayout {
    /// Initializes an image layout.
    ///
    /// Calls `dkImageLayoutMakerDefaults` and
    /// `dkImageLayoutInitialize`.
    ///
    /// # Panics
    ///
    /// Panics if the width, height, or number of mip levels is 0, or if there
    /// are more mip levels than the image can have.
    pub fn new(device: &Device, config: ImageLayoutConfig) -> Self {
        let longest = config.width.max(config.height).max(config.depth);
        assert!(config.width > 0 && config.height > 0, "the image is empty");
        assert!(
            (1..=32 - longest.leading_zeros()).contains(&config.mip_levels),
            "invalid number of mip levels"
        );
        let mut maker: sys::DkImageLayoutMaker = unsafe { mem::zeroed() };
        unsafe { sys::deko3d_inline_dkImageLayoutMakerDefaults(&mut maker, device.raw()) };
        maker.type_ = config.image_type.raw();
        maker.flags = config.flags.bits();
        maker.format = config.format.raw();
        maker.msMode = config.ms_mode.raw();
        maker.dimensions[0] = config.width;
        maker.dimensions[1] = config.height;
        maker.dimensions[2] = config.depth;
        maker.mipLevels = config.mip_levels;
        // `pitchStride` and `tileSize` share a union; this writes the pitch
        // stride member.
        maker.__bindgen_anon_1.pitchStride = config.pitch_stride;
        let mut raw: sys::DkImageLayout = unsafe { mem::zeroed() };
        unsafe { sys::dkImageLayoutInitialize(&mut raw, &maker) };
        Self { raw, config }
    }

    /// Returns the image size in bytes.
    pub fn size(&self) -> u64 {
        unsafe { sys::dkImageLayoutGetSize(&self.raw) }
    }

    /// Returns the image alignment in bytes.
    pub fn alignment(&self) -> u32 {
        unsafe { sys::dkImageLayoutGetAlignment(&self.raw) }
    }
}

pub(crate) struct ImageInner {
    raw: sys::DkImage,
    mem: Rc<MemBlockInner>,
    config: ImageLayoutConfig,
}

impl ImageInner {
    /// Returns the number of array layers, or the depth of a 3D image.
    fn layers(&self) -> u32 {
        match self.config.image_type {
            ImageType::Cubemap => 6,
            ImageType::CubemapArray => 6 * self.config.depth.max(1),
            ImageType::D1Array | ImageType::D2Array | ImageType::D2MsArray | ImageType::D3 => {
                self.config.depth.max(1)
            }
            _ => 1,
        }
    }
}

/// An image placed in a memory block.
///
/// The image keeps its memory block alive and has a stable heap address for
/// views and swapchains.
#[derive(Clone)]
pub struct Image {
    inner: Rc<ImageInner>,
}

impl Image {
    /// Places an image in `mem` at `offset` using `layout`.
    ///
    /// Calls `dkImageInitialize`.
    pub fn new(layout: &ImageLayout, mem: &MemBlock, offset: u32) -> Result<Self> {
        let size = layout.size();
        let align = layout.alignment();
        if align == 0 || offset % align != 0 {
            return Err(Error::MisalignedData);
        }
        let end = (offset as u64).checked_add(size).ok_or(Error::BadInput)?;
        if end > mem.size() as u64 {
            return Err(Error::BadInput);
        }
        let mut raw: sys::DkImage = unsafe { mem::zeroed() };
        // SAFETY: `layout`, `mem`, and `offset` are valid.
        unsafe { sys::dkImageInitialize(&mut raw, &layout.raw, mem.raw(), offset) };
        Ok(Self {
            inner: Rc::new(ImageInner {
                raw,
                mem: mem.keepalive(),
                config: layout.config,
            }),
        })
    }

    /// Returns the GPU address of the image.
    pub fn gpu_addr(&self) -> u64 {
        unsafe { sys::dkImageGetGpuAddr(&self.inner.raw) }
    }

    pub(crate) fn raw(&self) -> &sys::DkImage {
        &self.inner.raw
    }

    pub(crate) fn mem(&self) -> &Rc<MemBlockInner> {
        &self.inner.mem
    }

    fn keepalive(&self) -> Rc<ImageInner> {
        Rc::clone(&self.inner)
    }
}

/// A view that describes how a shader or render target accesses an image.
///
/// The view keeps its image alive.
pub struct ImageView {
    raw: sys::DkImageView,
    image: Rc<ImageInner>,
}

impl ImageView {
    /// Creates a view with the default settings for `image`.
    ///
    /// Calls `dkImageViewDefaults`.
    pub fn new(image: &Image) -> Self {
        let mut raw: sys::DkImageView = unsafe { mem::zeroed() };
        unsafe { sys::deko3d_inline_dkImageViewDefaults(&mut raw, image.raw()) };
        Self {
            raw,
            image: image.keepalive(),
        }
    }

    /// Overrides the image type.
    pub fn set_type(&mut self, image_type: ImageType) {
        self.raw.type_ = image_type.raw();
    }

    /// Overrides the image format.
    ///
    /// # Panics
    ///
    /// Panics if the blocks of `format` have another size than those of the
    /// image, because the GPU would then access memory outside the image.
    pub fn set_format(&mut self, format: ImageFormat) {
        assert_eq!(
            format.block(),
            self.image.config.format.block(),
            "the formats have different block sizes"
        );
        self.raw.format = format.raw();
    }

    /// Sets the channel swizzle for the four components.
    pub fn set_swizzle(
        &mut self,
        x: ImageSwizzle,
        y: ImageSwizzle,
        z: ImageSwizzle,
        w: ImageSwizzle,
    ) {
        self.raw.swizzle = [x.raw(), y.raw(), z.raw(), w.raw()];
    }

    /// Sets the depth or stencil source.
    pub fn set_ds_source(&mut self, source: DsSource) {
        self.raw.dsSource = source.raw();
    }

    /// Selects a range of array layers. A count of zero keeps all layers.
    ///
    /// # Panics
    ///
    /// Panics if the range is outside the image.
    pub fn set_layers(&mut self, offset: u16, count: u16) {
        assert!(
            u32::from(offset) + u32::from(count.max(1)) <= self.image.layers(),
            "the layers are outside the image"
        );
        self.raw.layerOffset = offset;
        self.raw.layerCount = count;
    }

    /// Selects a range of mip levels. A count of zero keeps all levels.
    ///
    /// # Panics
    ///
    /// Panics if the range is outside the image.
    pub fn set_mip_levels(&mut self, offset: u8, count: u8) {
        assert!(
            u32::from(offset) + u32::from(count.max(1)) <= self.image.config.mip_levels,
            "the mip levels are outside the image"
        );
        self.raw.mipLevelOffset = offset;
        self.raw.mipLevelCount = count;
    }

    pub(crate) fn raw(&self) -> &sys::DkImageView {
        &self.raw
    }

    pub(crate) fn mem(&self) -> &Rc<MemBlockInner> {
        &self.image.mem
    }

    pub(crate) fn format(&self) -> ImageFormat {
        self.image.config.format
    }

    /// Checks that a copy stays inside the selected mip level and layers.
    #[track_caller]
    pub(crate) fn check_rect(&self, rect: &sys::DkImageRect) {
        let config = &self.image.config;
        let level = u32::from(self.raw.mipLevelOffset);
        let size = |value: u32| (value >> level).max(1);
        let depth = if matches!(config.image_type, ImageType::D3) {
            size(config.depth)
        } else {
            self.image.layers() - u32::from(self.raw.layerOffset)
        };
        let fits = |start: u32, len: u32, limit: u32| {
            len > 0 && start.checked_add(len).is_some_and(|end| end <= limit)
        };
        assert!(
            fits(rect.x, rect.width, size(config.width))
                && fits(rect.y, rect.height, size(config.height))
                && fits(rect.z, rect.depth, depth),
            "the rectangle is outside the image"
        );
    }
}

/// An image descriptor that can be copied into descriptor memory.
///
/// A descriptor does not keep its image alive. Call
/// [`CmdBuf::keep_image_alive`](crate::CmdBuf::keep_image_alive) for images
/// that shaders only reach through descriptors, or keep the image yourself
/// until the GPU is done.
pub struct ImageDescriptor {
    raw: sys::DkImageDescriptor,
}

impl ImageDescriptor {
    /// Initializes an image descriptor from a view.
    ///
    /// Calls `dkImageDescriptorInitialize`.
    pub fn new(view: &ImageView, uses_load_or_store: bool, decay_ms: bool) -> Self {
        let mut raw: sys::DkImageDescriptor = unsafe { mem::zeroed() };
        unsafe {
            sys::dkImageDescriptorInitialize(&mut raw, view.raw(), uses_load_or_store, decay_ms)
        };
        Self { raw }
    }

    /// Returns the descriptor bytes.
    pub fn as_bytes(&self) -> &[u8] {
        &self.raw._storage
    }
}

/// A sampler descriptor that can be copied into descriptor memory.
pub struct SamplerDescriptor {
    raw: sys::DkSamplerDescriptor,
}

impl SamplerDescriptor {
    /// Initializes a sampler descriptor from a sampler.
    ///
    /// Calls `dkSamplerDescriptorInitialize`.
    pub fn new(sampler: &crate::sampler::Sampler) -> Self {
        let mut raw: sys::DkSamplerDescriptor = unsafe { mem::zeroed() };
        unsafe { sys::dkSamplerDescriptorInitialize(&mut raw, sampler.raw()) };
        Self { raw }
    }

    /// Returns the descriptor bytes.
    pub fn as_bytes(&self) -> &[u8] {
        &self.raw._storage
    }
}

/// Creates a combined image and sampler resource handle.
pub fn make_texture_handle(image_id: u32, sampler_id: u32) -> u32 {
    unsafe { sys::deko3d_inline_dkMakeTextureHandle(image_id, sampler_id) }
}

/// Creates an image resource handle.
pub fn make_image_handle(id: u32) -> u32 {
    unsafe { sys::deko3d_inline_dkMakeImageHandle(id) }
}

/// Creates a sampler resource handle.
pub fn make_sampler_handle(id: u32) -> u32 {
    unsafe { sys::deko3d_inline_dkMakeSamplerHandle(id) }
}
