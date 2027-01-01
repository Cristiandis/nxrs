//! Display framebuffer wrapper from `switch/display/framebuffer.h` and
//! `native_window.h`.
//!
//! [`Framebuffer`] uses the default libnx window. libnx creates and closes
//! that window during process startup and shutdown, so this module does not
//! own the window.
//!
//! Only one thing can draw to the window at a time: a [`Framebuffer`], a
//! [`Console`](crate::console::Console), a deko3d swapchain, or your own code
//! through [`DefaultWindow`].
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::display::{Framebuffer, PixelFormat};
//!
//! let mut fb = Framebuffer::new(1280, 720, PixelFormat::RGBA8888, 2)?;
//! fb.make_linear()?;
//! let mut frame = fb.begin();
//! frame.data().fill(0);
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use core::mem;
use nxrs_sys as sys;

/// Pixel formats supported by libnx framebuffers.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum PixelFormat {
    /// 32-bit RGBA, 8 bits per channel.
    RGBA8888,
    /// 32-bit RGBX, 8 bits per channel.
    RGBX8888,
    /// 16-bit RGB, 5-6-5 bits per channel.
    RGB565,
    /// 32-bit BGRA, 8 bits per channel.
    BGRA8888,
    /// 16-bit RGBA, 4 bits per channel.
    RGBA4444,
}

impl PixelFormat {
    fn raw(self) -> u32 {
        match self {
            PixelFormat::RGBA8888 => sys::PIXEL_FORMAT_RGBA_8888,
            PixelFormat::RGBX8888 => sys::PIXEL_FORMAT_RGBX_8888,
            PixelFormat::RGB565 => sys::PIXEL_FORMAT_RGB_565,
            PixelFormat::BGRA8888 => sys::PIXEL_FORMAT_BGRA_8888,
            PixelFormat::RGBA4444 => sys::PIXEL_FORMAT_RGBA_4444,
        }
    }
}

static WINDOW: Guard = Guard::new();

/// The right to draw to the default window.
///
/// The screen has one window and each way of drawing needs it for itself.
/// [`Framebuffer`] and [`Console`](crate::console::Console) claim it for you.
/// Claim it yourself only to queue your own graphic buffers.
pub struct DefaultWindow {
    _private: (),
}

impl DefaultWindow {
    /// Claims the window. Returns `None` while something else uses it.
    pub fn claim() -> Option<Self> {
        WINDOW.acquire().then_some(Self { _private: () })
    }
}

impl Drop for DefaultWindow {
    fn drop(&mut self) {
        WINDOW.release();
    }
}

/// Returns `true` when the default window is a valid libnx window.
pub fn default_window_is_valid() -> bool {
    // SAFETY: `nwindowIsValid` only checks the pointer value.
    unsafe { sys::nwindowIsValid(sys::nwindowGetDefault()) }
}

/// Sets the dimensions of the default window.
///
/// Calls `nwindowSetDimensions`. Do not call this while buffers are
/// registered with the window.
pub fn set_default_dimensions(width: u32, height: u32) -> crate::Result<()> {
    let res = unsafe { sys::nwindowSetDimensions(sys::nwindowGetDefault(), width, height) };
    crate::result::check(res)
}

/// Returns the dimensions reported by the default window.
pub fn default_window_dimensions() -> crate::Result<(u32, u32)> {
    let mut width = 0;
    let mut height = 0;
    // SAFETY: both outputs are writable.
    let res = unsafe {
        let win = sys::nwindowGetDefault();
        sys::nwindowGetDimensions(win, &mut width, &mut height)
    };
    crate::result::check(res)?;
    Ok((width, height))
}

/// Sets the swap interval of the default window.
pub fn set_default_swap_interval(interval: u32) -> crate::Result<()> {
    let res = unsafe { sys::nwindowSetSwapInterval(sys::nwindowGetDefault(), interval) };
    crate::result::check(res)
}

/// Sets the crop of the default window.
///
/// Calls `nwindowSetCrop`. Pass zeros to disable the crop.
pub fn set_default_crop(left: i32, top: i32, right: i32, bottom: i32) -> crate::Result<()> {
    let res = unsafe {
        sys::nwindowSetCrop(
            sys::nwindowGetDefault(),
            left as sys::s32,
            top as sys::s32,
            right as sys::s32,
            bottom as sys::s32,
        )
    };
    crate::result::check(res)
}

/// Sets the transform of the default window.
pub fn set_default_transform(transform: u32) -> crate::Result<()> {
    let res = unsafe { sys::nwindowSetTransform(sys::nwindowGetDefault(), transform) };
    crate::result::check(res)
}

/// A framebuffer registered with the default window.
///
/// `Drop` closes the framebuffer with `framebufferClose`.
pub struct Framebuffer {
    raw: sys::Framebuffer,
    width: u32,
    height: u32,
    // Dropped after `Drop` has closed the framebuffer.
    _window: DefaultWindow,
}

impl Framebuffer {
    /// Creates a framebuffer on the default window.
    ///
    /// `num_buffers` must be 1, 2, or 3. Calls `framebufferCreate`.
    ///
    /// # Errors
    ///
    /// Returns libnx's `AlreadyInitialized` error while something else uses
    /// the window. See [`DefaultWindow`].
    ///
    /// # Panics
    ///
    /// Panics if `num_buffers` is not 1, 2, or 3.
    pub fn new(
        width: u32,
        height: u32,
        format: PixelFormat,
        num_buffers: u32,
    ) -> crate::Result<Self> {
        assert!(
            (1..=3).contains(&num_buffers),
            "framebuffer needs 1, 2, or 3 buffers"
        );
        let window = DefaultWindow::claim().ok_or(crate::Error::ALREADY_INITIALIZED)?;
        // SAFETY: zero is a valid value for this plain struct.
        let mut raw: sys::Framebuffer = unsafe { mem::zeroed() };
        // SAFETY: `raw` is writable and the default window always exists.
        let res = unsafe {
            sys::framebufferCreate(
                &mut raw,
                sys::nwindowGetDefault(),
                width,
                height,
                format.raw(),
                num_buffers,
            )
        };
        crate::result::check(res)?;
        Ok(Self {
            raw,
            width,
            height,
            _window: window,
        })
    }

    /// Enables linear framebuffer mode by allocating a shadow buffer.
    pub fn make_linear(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::framebufferMakeLinear(&mut self.raw) };
        crate::result::check(res)
    }

    /// Returns the requested width and height in pixels.
    pub fn dimensions(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    /// Begins a frame and returns a guard for the framebuffer memory.
    ///
    /// The guard calls `framebufferEnd` in `Drop`, so each frame is always
    /// finished.
    pub fn begin(&mut self) -> Frame<'_> {
        let mut stride = 0;
        let ptr = unsafe { sys::framebufferBegin(&mut self.raw, &mut stride) };
        let len = if ptr.is_null() {
            0
        } else if self.raw.buf_linear.is_null() {
            self.raw.fb_size as usize
        } else {
            // The linear shadow buffer is smaller than one block-linear
            // buffer: libnx allocates `stride * height`, with the height
            // rounded up to 8 rows.
            stride as usize * ((self.height as usize + 7) & !7)
        };
        Frame {
            fb: &mut self.raw,
            ptr: ptr.cast::<u8>(),
            len,
            stride,
            width: self.width,
            height: self.height,
        }
    }
}

impl Drop for Framebuffer {
    fn drop(&mut self) {
        unsafe {
            sys::framebufferClose(&mut self.raw);
        }
    }
}

/// A writable frame buffer returned by [`Framebuffer::begin`].
///
/// `Drop` calls `framebufferEnd` and presents the frame.
pub struct Frame<'a> {
    fb: &'a mut sys::Framebuffer,
    ptr: *mut u8,
    len: usize,
    stride: u32,
    width: u32,
    height: u32,
}

impl Frame<'_> {
    /// Returns the writable pixel memory of this frame.
    pub fn data(&mut self) -> &mut [u8] {
        if self.ptr.is_null() || self.len == 0 {
            return &mut [];
        }
        // SAFETY: libnx returned this pointer for the active frame, and it is
        // valid for `fb_size` bytes until `framebufferEnd` is called in `Drop`.
        unsafe { core::slice::from_raw_parts_mut(self.ptr, self.len) }
    }

    /// Returns the row stride in bytes.
    pub fn stride(&self) -> u32 {
        self.stride
    }

    /// Returns the width in pixels.
    pub fn width(&self) -> u32 {
        self.width
    }

    /// Returns the height in pixels.
    pub fn height(&self) -> u32 {
        self.height
    }
}

impl Drop for Frame<'_> {
    fn drop(&mut self) {
        // SAFETY: `framebufferBegin` returned the frame and this guard owns
        // the matching `framebufferEnd` call.
        unsafe {
            sys::framebufferEnd(self.fb);
        }
    }
}

/// Returns `true` when the default window consumer is running behind.
///
/// Calls libnx's `nwindowIsConsumerRunningBehind`.
pub fn default_window_is_consumer_running_behind() -> bool {
    unsafe { sys::nxrs_inline_nwindowIsConsumerRunningBehind(sys::nwindowGetDefault()) }
}

impl DefaultWindow {
    /// Registers a graphic buffer in `slot` on the window.
    ///
    /// Calls `nwindowConfigureBuffer`. All buffers registered with the
    /// window must have the same dimensions, format, and usage.
    pub fn configure_buffer(
        &mut self,
        slot: i32,
        buf: &mut sys::NvGraphicBuffer,
    ) -> crate::Result<()> {
        // SAFETY: the window exists and `buf` is a live graphic buffer.
        let res =
            unsafe { sys::nwindowConfigureBuffer(sys::nwindowGetDefault(), slot as sys::s32, buf) };
        crate::result::check(res)
    }

    /// Dequeues a buffer from the default window and returns its slot.
    ///
    /// Calls `nwindowDequeueBuffer`. When `fence` is `None`, libnx waits on
    /// the fence before returning, which requires `nvFenceInit` to have been
    /// called.
    pub fn dequeue_buffer(&mut self, fence: Option<&mut sys::NvMultiFence>) -> crate::Result<i32> {
        let mut slot: sys::s32 = 0;
        let fence_ptr = match fence {
            Some(f) => f as *mut sys::NvMultiFence,
            None => core::ptr::null_mut(),
        };
        // SAFETY: `slot` is writable and `fence_ptr` is null or a valid fence.
        let res =
            unsafe { sys::nwindowDequeueBuffer(sys::nwindowGetDefault(), &mut slot, fence_ptr) };
        crate::result::check(res)?;
        Ok(slot as i32)
    }

    /// Cancels a dequeued buffer on the window.
    pub fn cancel_buffer(
        &mut self,
        slot: i32,
        fence: Option<&sys::NvMultiFence>,
    ) -> crate::Result<()> {
        let fence_ptr = match fence {
            Some(f) => f as *const sys::NvMultiFence,
            None => core::ptr::null(),
        };
        // SAFETY: `fence_ptr` is null or a valid fence.
        let res = unsafe {
            sys::nwindowCancelBuffer(sys::nwindowGetDefault(), slot as sys::s32, fence_ptr)
        };
        crate::result::check(res)
    }

    /// Queues a dequeued buffer on the window for presentation.
    pub fn queue_buffer(
        &mut self,
        slot: i32,
        fence: Option<&sys::NvMultiFence>,
    ) -> crate::Result<()> {
        let fence_ptr = match fence {
            Some(f) => f as *const sys::NvMultiFence,
            None => core::ptr::null(),
        };
        // SAFETY: `fence_ptr` is null or a valid fence.
        let res = unsafe {
            sys::nwindowQueueBuffer(sys::nwindowGetDefault(), slot as sys::s32, fence_ptr)
        };
        crate::result::check(res)
    }

    /// Releases all buffers registered with the window.
    pub fn release_buffers(&mut self) -> crate::Result<()> {
        // SAFETY: the window exists, and no framebuffer uses it.
        let res = unsafe { sys::nwindowReleaseBuffers(sys::nwindowGetDefault()) };
        crate::result::check(res)
    }
}
