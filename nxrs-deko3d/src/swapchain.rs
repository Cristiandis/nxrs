//! Swapchain wrapper.

use crate::device::{Device, DeviceInner, Fence};
use crate::error::{Error, Result};
use crate::image::Image;
use alloc::rc::Rc;
use alloc::vec::Vec;
use core::mem;
use deko3d_sys as sys;
use nxrs::display::DefaultWindow;

/// A swapchain that presents images to the default libnx window.
///
/// The swapchain keeps the device and its images alive.
pub struct Swapchain {
    raw: sys::DkSwapchain,
    _device: Rc<DeviceInner>,
    images: Vec<Image>,
    // Dropped after `Drop` has destroyed the swapchain.
    _window: DefaultWindow,
}

impl Swapchain {
    /// Creates a swapchain for the default window.
    ///
    /// Calls `dkSwapchainMakerDefaults` and `dkSwapchainCreate`.
    ///
    /// # Errors
    ///
    /// Returns [`Error::WindowInUse`] while something else draws to the
    /// window, such as a `Console`.
    ///
    /// # Panics
    ///
    /// Panics if `images` is empty or has more than 8 entries.
    pub fn new(device: &Device, images: &[Image]) -> Result<Self> {
        assert!(!images.is_empty(), "a swapchain needs at least one image");
        assert!(images.len() <= 8, "too many swapchain images");
        let window = DefaultWindow::claim().ok_or(Error::WindowInUse)?;
        let mut ptrs = [core::ptr::null(); 8];
        for (slot, image) in ptrs.iter_mut().zip(images) {
            *slot = image.raw() as *const sys::DkImage;
        }
        let mut maker: sys::DkSwapchainMaker = unsafe { mem::zeroed() };
        // SAFETY: the default window is valid during the process lifetime and
        // `maker` is writable. deko3d copies the image pointers during
        // creation, and this value keeps the images alive.
        let raw = unsafe {
            sys::deko3d_inline_dkSwapchainMakerDefaults(
                &mut maker,
                device.raw(),
                nxrs_sys::nwindowGetDefault().cast(),
                ptrs.as_ptr(),
                images.len() as u32,
            );
            sys::dkSwapchainCreate(&maker)
        };
        if raw.is_null() {
            return Err(Error::CreationFailed);
        }
        Ok(Self {
            raw,
            _device: device.keepalive(),
            images: images.to_vec(),
            _window: window,
        })
    }

    /// Acquires an image from the swapchain and returns its slot and fence.
    ///
    /// Calls `dkSwapchainAcquireImage`.
    pub fn acquire_image(&mut self) -> (i32, Fence) {
        let mut slot = 0;
        let fence = Fence::new();
        // SAFETY: both out values are writable and the swapchain is live; the
        // fence has a stable heap address.
        unsafe {
            sys::dkSwapchainAcquireImage(self.raw, &mut slot, fence.signal_ptr(&self._device))
        };
        (slot, fence)
    }

    /// Sets the crop rectangle.
    pub fn set_crop(&mut self, left: i32, top: i32, right: i32, bottom: i32) {
        unsafe { sys::dkSwapchainSetCrop(self.raw, left, top, right, bottom) };
    }

    /// Sets the swap interval.
    pub fn set_swap_interval(&mut self, interval: u32) {
        unsafe { sys::dkSwapchainSetSwapInterval(self.raw, interval) };
    }

    /// Returns how many images the swapchain has.
    pub fn image_count(&self) -> usize {
        self.images.len()
    }

    pub(crate) fn raw(&self) -> sys::DkSwapchain {
        self.raw
    }
}

impl Drop for Swapchain {
    fn drop(&mut self) {
        // SAFETY: this value owns the swapchain handle; the device and images
        // are dropped after this method returns.
        unsafe { sys::dkSwapchainDestroy(self.raw) };
    }
}
