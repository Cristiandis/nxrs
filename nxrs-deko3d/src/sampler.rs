//! Sampler wrapper.

use core::mem;
use deko3d_sys as sys;

/// Texture sampler state.
pub struct Sampler {
    raw: sys::DkSampler,
}

impl Sampler {
    /// Creates a sampler with the deko3d default settings.
    ///
    /// Calls `dkSamplerDefaults`.
    pub fn new() -> Self {
        let mut raw: sys::DkSampler = unsafe { mem::zeroed() };
        unsafe { sys::deko3d_inline_dkSamplerDefaults(&mut raw) };
        Self { raw }
    }

    /// Sets the minification, magnification, and mipmap filters.
    pub fn set_filter(
        &mut self,
        min: sys::DkFilter,
        mag: sys::DkFilter,
        mip: sys::DkMipFilter,
    ) {
        self.raw.minFilter = min;
        self.raw.magFilter = mag;
        self.raw.mipFilter = mip;
    }

    /// Sets the wrap mode for the U, V, and P axes.
    pub fn set_wrap_mode(
        &mut self,
        u: sys::DkWrapMode,
        v: sys::DkWrapMode,
        p: sys::DkWrapMode,
    ) {
        self.raw.wrapMode = [u, v, p];
    }

    /// Sets the minimum and maximum level of detail clamp.
    pub fn set_lod_clamp(&mut self, min: f32, max: f32) {
        self.raw.lodClampMin = min;
        self.raw.lodClampMax = max;
    }

    /// Sets the level of detail bias.
    pub fn set_lod_bias(&mut self, bias: f32) {
        self.raw.lodBias = bias;
    }

    /// Sets the level of detail snap.
    pub fn set_lod_snap(&mut self, snap: f32) {
        self.raw.lodSnap = snap;
    }

    /// Enables or disables depth comparison and sets the compare operation.
    pub fn set_depth_compare(&mut self, enable: bool, op: sys::DkCompareOp) {
        self.raw.compareEnable = enable;
        self.raw.compareOp = op;
    }

    /// Sets the border color as four floating point values.
    pub fn set_border_color(&mut self, color: [f32; 4]) {
        for (slot, value) in self.raw.borderColor.iter_mut().zip(color) {
            slot.value_f = value;
        }
    }

    /// Sets the border color as four unsigned integer values.
    pub fn set_border_color_u32(&mut self, color: [u32; 4]) {
        for (slot, value) in self.raw.borderColor.iter_mut().zip(color) {
            slot.value_ui = value;
        }
    }

    /// Sets the border color as four signed integer values.
    pub fn set_border_color_i32(&mut self, color: [i32; 4]) {
        for (slot, value) in self.raw.borderColor.iter_mut().zip(color) {
            slot.value_i = value;
        }
    }

    /// Sets the maximum anisotropy.
    pub fn set_max_anisotropy(&mut self, max: f32) {
        self.raw.maxAnisotropy = max;
    }

    /// Sets the reduction mode.
    pub fn set_reduction_mode(&mut self, mode: sys::DkSamplerReduction) {
        self.raw.reductionMode = mode;
    }

    pub(crate) fn raw(&self) -> &sys::DkSampler {
        &self.raw
    }
}

impl Default for Sampler {
    fn default() -> Self {
        Self::new()
    }
}
