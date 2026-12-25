//! Image layout, image, view, and descriptor wrappers.

use crate::device::Device;
use crate::error::{Error, Result};
use crate::memory::{MemBlock, MemBlockInner};
use alloc::rc::Rc;
use core::mem;
use deko3d_sys as sys;

/// Layout configuration for an image.
#[derive(Copy, Clone, Debug)]
pub struct ImageLayoutConfig {
    /// Image type. Defaults to `DkImageType_2D`.
    pub image_type: sys::DkImageType,
    /// Image flags. Defaults to 0.
    pub flags: u32,
    /// Image format. Defaults to `DkImageFormat_None`.
    pub format: sys::DkImageFormat,
    /// Multisample mode. Defaults to `DkMsMode_1x`.
    pub ms_mode: sys::DkMsMode,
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
    pub const fn new(width: u32, height: u32) -> Self {
        Self {
            image_type: sys::DkImageType_DkImageType_2D,
            flags: 0,
            format: sys::DkImageFormat_DkImageFormat_None,
            ms_mode: sys::DkMsMode_DkMsMode_1x,
            width,
            height,
            depth: 0,
            mip_levels: 1,
            pitch_stride: 0,
        }
    }

    /// Sets the image format.
    pub const fn with_format(mut self, format: sys::DkImageFormat) -> Self {
        self.format = format;
        self
    }

    /// Sets the image flags.
    pub const fn with_flags(mut self, flags: u32) -> Self {
        self.flags = flags;
        self
    }

    /// Sets the image type.
    pub const fn with_type(mut self, image_type: sys::DkImageType) -> Self {
        self.image_type = image_type;
        self
    }

    /// Sets the multisample mode.
    pub const fn with_ms_mode(mut self, ms_mode: sys::DkMsMode) -> Self {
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
}

impl ImageLayout {
    /// Initializes an image layout.
    ///
    /// Calls `dkImageLayoutMakerDefaults` and
    /// `dkImageLayoutInitialize`.
    pub fn new(device: &Device, config: ImageLayoutConfig) -> Self {
        let mut maker: sys::DkImageLayoutMaker = unsafe { mem::zeroed() };
        unsafe { sys::deko3d_inline_dkImageLayoutMakerDefaults(&mut maker, device.raw()) };
        maker.type_ = config.image_type;
        maker.flags = config.flags;
        maker.format = config.format;
        maker.msMode = config.ms_mode;
        maker.dimensions[0] = config.width;
        maker.dimensions[1] = config.height;
        maker.dimensions[2] = config.depth;
        maker.mipLevels = config.mip_levels;
        // `pitchStride` and `tileSize` share a union; this writes the pitch
        // stride member.
        maker.__bindgen_anon_1.pitchStride = config.pitch_stride;
        let mut raw: sys::DkImageLayout = unsafe { mem::zeroed() };
        unsafe { sys::dkImageLayoutInitialize(&mut raw, &maker) };
        Self { raw }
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
    _mem: Rc<MemBlockInner>,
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
        let end = (offset as u64)
            .checked_add(size)
            .ok_or(Error::BadInput)?;
        if end > mem.size() as u64 {
            return Err(Error::BadInput);
        }
        let mut raw: sys::DkImage = unsafe { mem::zeroed() };
        // SAFETY: `layout`, `mem`, and `offset` are valid.
        unsafe { sys::dkImageInitialize(&mut raw, &layout.raw, mem.raw(), offset) };
        Ok(Self {
            inner: Rc::new(ImageInner {
                raw,
                _mem: mem.keepalive(),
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

    fn keepalive(&self) -> Rc<ImageInner> {
        Rc::clone(&self.inner)
    }
}

/// A view that describes how a shader or render target accesses an image.
///
/// The view keeps its image alive.
pub struct ImageView {
    raw: sys::DkImageView,
    _image: Rc<ImageInner>,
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
            _image: image.keepalive(),
        }
    }

    /// Overrides the image type. `DkImageType_None` keeps the image type.
    pub fn set_type(&mut self, image_type: sys::DkImageType) {
        self.raw.type_ = image_type;
    }

    /// Overrides the image format. `DkImageFormat_None` keeps the image
    /// format.
    pub fn set_format(&mut self, format: sys::DkImageFormat) {
        self.raw.format = format;
    }

    /// Sets the channel swizzle for the four components.
    pub fn set_swizzle(
        &mut self,
        x: sys::DkImageSwizzle,
        y: sys::DkImageSwizzle,
        z: sys::DkImageSwizzle,
        w: sys::DkImageSwizzle,
    ) {
        self.raw.swizzle = [x, y, z, w];
    }

    /// Sets the depth or stencil source.
    pub fn set_ds_source(&mut self, source: sys::DkDsSource) {
        self.raw.dsSource = source;
    }

    /// Selects a range of array layers. A count of zero keeps all layers.
    pub fn set_layers(&mut self, offset: u16, count: u16) {
        self.raw.layerOffset = offset;
        self.raw.layerCount = count;
    }

    /// Selects a range of mip levels. A count of zero keeps all levels.
    pub fn set_mip_levels(&mut self, offset: u8, count: u8) {
        self.raw.mipLevelOffset = offset;
        self.raw.mipLevelCount = count;
    }

    pub(crate) fn raw(&self) -> &sys::DkImageView {
        &self.raw
    }
}

/// An image descriptor that can be copied into descriptor memory.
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
