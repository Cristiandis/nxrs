//! Fixed function pipeline state.
//!
//! Each type starts with the deko3d defaults. Setters return the state, so
//! they can be chained:
//!
//! ```rust,ignore
//! use nxrs_deko3d::{BlendFactor, BlendOp, BlendState};
//!
//! let alpha = BlendState::new()
//!     .with_ops(BlendOp::Add, BlendOp::Add)
//!     .with_factors(
//!         BlendFactor::SrcAlpha,
//!         BlendFactor::InvSrcAlpha,
//!         BlendFactor::One,
//!         BlendFactor::InvSrcAlpha,
//!     );
//! # let _ = alpha;
//! ```

use crate::enums::*;
use crate::flags::define_flags;
use deko3d_sys as sys;

pub use deko3d_sys::{
    DkImageRect as ImageRect, DkSampleLocation as SampleLocation, DkScissor as Scissor,
    DkViewport as Viewport, DkVtxBufferState as VertexBufferState,
};

define_flags! {
    /// Which color channels are written.
    pub struct ColorMask {
        /// Red.
        R = sys::DkColorMask_R;
        /// Green.
        G = sys::DkColorMask_G;
        /// Blue.
        B = sys::DkColorMask_B;
        /// Alpha.
        A = sys::DkColorMask_A;
        /// Red, green and blue.
        RGB = sys::DkColorMask_RGB;
        /// All channels.
        RGBA = sys::DkColorMask_RGBA;
    }
}

/// How triangles become pixels.
#[derive(Copy, Clone)]
#[repr(transparent)]
pub struct RasterizerState(pub(crate) sys::DkRasterizerState);

impl Default for RasterizerState {
    fn default() -> Self {
        Self::new()
    }
}

impl RasterizerState {
    /// Creates a state with the deko3d defaults.
    pub fn new() -> Self {
        // SAFETY: zero is a valid value for this plain struct.
        let mut raw = unsafe { core::mem::zeroed() };
        // SAFETY: `raw` is writable.
        unsafe { sys::deko3d_inline_dkRasterizerStateDefaults(&mut raw) };
        Self(raw)
    }

    /// Selects the polygon modes that are smoothed: bit 0 is points, bit 1 is
    /// lines and bit 2 is filled polygons.
    pub fn with_polygon_smooth_mask(mut self, mask: u32) -> Self {
        self.0.set_polygonSmoothEnableMask(mask & 7);
        self
    }

    /// Selects the polygon modes that use depth bias: bit 0 is points, bit 1
    /// is lines and bit 2 is filled polygons.
    pub fn with_depth_bias_mask(mut self, mask: u32) -> Self {
        self.0.set_depthBiasEnableMask(mask & 7);
        self
    }

    /// Turns rasterizer on or off.
    pub fn with_rasterizer_enable(mut self, value: bool) -> Self {
        self.0.set_rasterizerEnable(value.into());
        self
    }

    /// Turns depth clamp on or off.
    pub fn with_depth_clamp_enable(mut self, value: bool) -> Self {
        self.0.set_depthClampEnable(value.into());
        self
    }

    /// Turns fill rectangle on or off.
    pub fn with_fill_rectangle_enable(mut self, value: bool) -> Self {
        self.0.set_fillRectangleEnable(value.into());
        self
    }

    /// Sets the polygon mode front.
    pub fn with_polygon_mode_front(mut self, value: PolygonMode) -> Self {
        self.0.set_polygonModeFront(value.raw());
        self
    }

    /// Sets the polygon mode back.
    pub fn with_polygon_mode_back(mut self, value: PolygonMode) -> Self {
        self.0.set_polygonModeBack(value.raw());
        self
    }

    /// Sets the cull mode.
    pub fn with_cull_mode(mut self, value: Face) -> Self {
        self.0.set_cullMode(value.raw());
        self
    }

    /// Sets the front face.
    pub fn with_front_face(mut self, value: FrontFace) -> Self {
        self.0.set_frontFace(value.raw());
        self
    }

    /// Sets the provoking vertex.
    pub fn with_provoking_vertex(mut self, value: ProvokingVertex) -> Self {
        self.0.set_provokingVertex(value.raw());
        self
    }
}

/// How pixels are sampled.
#[derive(Copy, Clone)]
#[repr(transparent)]
pub struct MultisampleState(pub(crate) sys::DkMultisampleState);

impl Default for MultisampleState {
    fn default() -> Self {
        Self::new()
    }
}

impl MultisampleState {
    /// Creates a state with the deko3d defaults.
    pub fn new() -> Self {
        // SAFETY: zero is a valid value for this plain struct.
        let mut raw = unsafe { core::mem::zeroed() };
        // SAFETY: `raw` is writable.
        unsafe { sys::deko3d_inline_dkMultisampleStateDefaults(&mut raw) };
        Self(raw)
    }

    /// Sets custom sample locations. An empty slice restores the default.
    ///
    /// # Panics
    ///
    /// Panics if there are more than 4 locations.
    pub fn with_locations(mut self, locations: &[SampleLocation]) -> Self {
        assert!(locations.len() <= 4, "too many sample locations");
        let ptr = if locations.is_empty() {
            core::ptr::null()
        } else {
            locations.as_ptr()
        };
        // SAFETY: the pointer is null or valid for the given count.
        unsafe { sys::dkMultisampleStateSetLocations(&mut self.0, ptr, locations.len() as u32) };
        self
    }

    /// Sets the mode.
    pub fn with_mode(mut self, value: MsMode) -> Self {
        self.0.set_mode(value.raw());
        self
    }

    /// Sets the rasterizer mode.
    pub fn with_rasterizer_mode(mut self, value: MsMode) -> Self {
        self.0.set_rasterizerMode(value.raw());
        self
    }

    /// Turns alpha to coverage on or off.
    pub fn with_alpha_to_coverage_enable(mut self, value: bool) -> Self {
        self.0.set_alphaToCoverageEnable(value.into());
        self
    }

    /// Sets the alpha to coverage dither.
    pub fn with_alpha_to_coverage_dither(mut self, value: bool) -> Self {
        self.0.set_alphaToCoverageDither(value.into());
        self
    }

    /// Turns coverage to color on or off.
    pub fn with_coverage_to_color_enable(mut self, value: bool) -> Self {
        self.0.set_coverageToColorEnable(value.into());
        self
    }

    /// Sets the coverage to color output.
    pub fn with_coverage_to_color_output(mut self, value: u32) -> Self {
        assert!(value < 8, "render target id must be less than 8");
        self.0.set_coverageToColorOutput(value);
        self
    }

    /// Sets the coverage modulation.
    pub fn with_coverage_modulation(mut self, value: CoverageModulation) -> Self {
        self.0.set_coverageModulation(value.raw());
        self
    }
}

/// Blending, logic and alpha test settings.
#[derive(Copy, Clone)]
#[repr(transparent)]
pub struct ColorState(pub(crate) sys::DkColorState);

impl Default for ColorState {
    fn default() -> Self {
        Self::new()
    }
}

impl ColorState {
    /// Creates a state with the deko3d defaults.
    pub fn new() -> Self {
        // SAFETY: zero is a valid value for this plain struct.
        let mut raw = unsafe { core::mem::zeroed() };
        // SAFETY: `raw` is writable.
        unsafe { sys::deko3d_inline_dkColorStateDefaults(&mut raw) };
        Self(raw)
    }

    /// Turns blending on or off for a render target.
    ///
    /// # Panics
    ///
    /// Panics if `target` is 8 or more.
    pub fn with_blend_enable(mut self, target: u32, enable: bool) -> Self {
        assert!(target < 8, "render target id must be less than 8");
        // SAFETY: the state is writable and the id is in range.
        unsafe { sys::deko3d_inline_dkColorStateSetBlendEnable(&mut self.0, target, enable) };
        self
    }

    /// Sets the logic op.
    pub fn with_logic_op(mut self, value: LogicOp) -> Self {
        self.0.set_logicOp(value.raw());
        self
    }

    /// Sets the alpha compare op.
    pub fn with_alpha_compare_op(mut self, value: CompareOp) -> Self {
        self.0.set_alphaCompareOp(value.raw());
        self
    }
}

/// How one render target blends colors.
#[derive(Copy, Clone)]
#[repr(transparent)]
pub struct BlendState(pub(crate) sys::DkBlendState);

impl Default for BlendState {
    fn default() -> Self {
        Self::new()
    }
}

impl BlendState {
    /// Creates a state with the deko3d defaults.
    pub fn new() -> Self {
        // SAFETY: zero is a valid value for this plain struct.
        let mut raw = unsafe { core::mem::zeroed() };
        // SAFETY: `raw` is writable.
        unsafe { sys::deko3d_inline_dkBlendStateDefaults(&mut raw) };
        Self(raw)
    }

    /// Sets how colors and alpha values are combined.
    pub fn with_ops(self, color: BlendOp, alpha: BlendOp) -> Self {
        self.with_color_blend_op(color).with_alpha_blend_op(alpha)
    }

    /// Sets what colors and alpha values are multiplied by.
    pub fn with_factors(
        self,
        src_color: BlendFactor,
        dst_color: BlendFactor,
        src_alpha: BlendFactor,
        dst_alpha: BlendFactor,
    ) -> Self {
        self.with_src_color_blend_factor(src_color)
            .with_dst_color_blend_factor(dst_color)
            .with_src_alpha_blend_factor(src_alpha)
            .with_dst_alpha_blend_factor(dst_alpha)
    }

    /// Sets the color blend op.
    pub fn with_color_blend_op(mut self, value: BlendOp) -> Self {
        self.0.set_colorBlendOp(value.raw());
        self
    }

    /// Sets the src color blend factor.
    pub fn with_src_color_blend_factor(mut self, value: BlendFactor) -> Self {
        self.0.set_srcColorBlendFactor(value.raw());
        self
    }

    /// Sets the dst color blend factor.
    pub fn with_dst_color_blend_factor(mut self, value: BlendFactor) -> Self {
        self.0.set_dstColorBlendFactor(value.raw());
        self
    }

    /// Sets the alpha blend op.
    pub fn with_alpha_blend_op(mut self, value: BlendOp) -> Self {
        self.0.set_alphaBlendOp(value.raw());
        self
    }

    /// Sets the src alpha blend factor.
    pub fn with_src_alpha_blend_factor(mut self, value: BlendFactor) -> Self {
        self.0.set_srcAlphaBlendFactor(value.raw());
        self
    }

    /// Sets the dst alpha blend factor.
    pub fn with_dst_alpha_blend_factor(mut self, value: BlendFactor) -> Self {
        self.0.set_dstAlphaBlendFactor(value.raw());
        self
    }
}

/// Depth and stencil test settings.
#[derive(Copy, Clone)]
#[repr(transparent)]
pub struct DepthStencilState(pub(crate) sys::DkDepthStencilState);

impl Default for DepthStencilState {
    fn default() -> Self {
        Self::new()
    }
}

impl DepthStencilState {
    /// Creates a state with the deko3d defaults.
    pub fn new() -> Self {
        // SAFETY: zero is a valid value for this plain struct.
        let mut raw = unsafe { core::mem::zeroed() };
        // SAFETY: `raw` is writable.
        unsafe { sys::deko3d_inline_dkDepthStencilStateDefaults(&mut raw) };
        Self(raw)
    }

    /// Turns depth test on or off.
    pub fn with_depth_test_enable(mut self, value: bool) -> Self {
        self.0.set_depthTestEnable(value.into());
        self
    }

    /// Turns depth write on or off.
    pub fn with_depth_write_enable(mut self, value: bool) -> Self {
        self.0.set_depthWriteEnable(value.into());
        self
    }

    /// Turns stencil test on or off.
    pub fn with_stencil_test_enable(mut self, value: bool) -> Self {
        self.0.set_stencilTestEnable(value.into());
        self
    }

    /// Sets the depth compare op.
    pub fn with_depth_compare_op(mut self, value: CompareOp) -> Self {
        self.0.set_depthCompareOp(value.raw());
        self
    }

    /// Sets the stencil front fail op.
    pub fn with_stencil_front_fail_op(mut self, value: StencilOp) -> Self {
        self.0.set_stencilFrontFailOp(value.raw());
        self
    }

    /// Sets the stencil front pass op.
    pub fn with_stencil_front_pass_op(mut self, value: StencilOp) -> Self {
        self.0.set_stencilFrontPassOp(value.raw());
        self
    }

    /// Sets the stencil front depth fail op.
    pub fn with_stencil_front_depth_fail_op(mut self, value: StencilOp) -> Self {
        self.0.set_stencilFrontDepthFailOp(value.raw());
        self
    }

    /// Sets the stencil front compare op.
    pub fn with_stencil_front_compare_op(mut self, value: CompareOp) -> Self {
        self.0.set_stencilFrontCompareOp(value.raw());
        self
    }

    /// Sets the stencil back fail op.
    pub fn with_stencil_back_fail_op(mut self, value: StencilOp) -> Self {
        self.0.set_stencilBackFailOp(value.raw());
        self
    }

    /// Sets the stencil back pass op.
    pub fn with_stencil_back_pass_op(mut self, value: StencilOp) -> Self {
        self.0.set_stencilBackPassOp(value.raw());
        self
    }

    /// Sets the stencil back depth fail op.
    pub fn with_stencil_back_depth_fail_op(mut self, value: StencilOp) -> Self {
        self.0.set_stencilBackDepthFailOp(value.raw());
        self
    }

    /// Sets the stencil back compare op.
    pub fn with_stencil_back_compare_op(mut self, value: CompareOp) -> Self {
        self.0.set_stencilBackCompareOp(value.raw());
        self
    }
}

/// Which color channels of each render target are written.
#[derive(Copy, Clone)]
pub struct ColorWriteState(pub(crate) sys::DkColorWriteState);

impl Default for ColorWriteState {
    fn default() -> Self {
        Self::new()
    }
}

impl ColorWriteState {
    /// Creates a state with the deko3d defaults.
    pub fn new() -> Self {
        let mut raw = sys::DkColorWriteState { masks: 0 };
        // SAFETY: `raw` is writable.
        unsafe { sys::deko3d_inline_dkColorWriteStateDefaults(&mut raw) };
        Self(raw)
    }

    /// Sets the channels that are written to a render target.
    ///
    /// # Panics
    ///
    /// Panics if `target` is 8 or more.
    pub fn with_mask(mut self, target: u32, mask: ColorMask) -> Self {
        assert!(target < 8, "render target id must be less than 8");
        // SAFETY: the state is writable and the id is in range.
        unsafe { sys::deko3d_inline_dkColorWriteStateSetMask(&mut self.0, target, mask.bits()) };
        self
    }
}

/// Where a vertex shader input comes from.
#[derive(Copy, Clone)]
#[repr(transparent)]
pub struct VertexAttribState(pub(crate) sys::DkVtxAttribState);

impl VertexAttribState {
    /// Reads the attribute at byte `offset` of each vertex in `buffer_id`.
    ///
    /// # Panics
    ///
    /// Panics if `buffer_id` is 16 or more, or `offset` is 0x4000 or more.
    pub fn new(
        buffer_id: u32,
        offset: u32,
        size: VertexAttribSize,
        type_: VertexAttribType,
    ) -> Self {
        assert!(
            buffer_id < sys::DK_MAX_VERTEX_BUFFERS,
            "vertex buffer id is out of range"
        );
        assert!(offset < 0x4000, "vertex attribute offset is too large");
        // SAFETY: zero is a valid value for this plain struct.
        let mut raw: sys::DkVtxAttribState = unsafe { core::mem::zeroed() };
        raw.set_bufferId(buffer_id);
        raw.set_offset(offset);
        raw.set_size(size.raw());
        raw.set_type(type_.raw());
        Self(raw)
    }

    /// Uses the same value for every vertex.
    pub fn with_fixed(mut self, fixed: bool) -> Self {
        self.0.set_isFixed(fixed.into());
        self
    }

    /// Swaps the first and third components.
    pub fn with_bgra(mut self, bgra: bool) -> Self {
        self.0.set_isBgra(bgra.into());
        self
    }
}

/// Where each axis of a viewport gets its value.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct ViewportSwizzle {
    /// Source of the X axis.
    pub x: Swizzle,
    /// Source of the Y axis.
    pub y: Swizzle,
    /// Source of the Z axis.
    pub z: Swizzle,
    /// Source of the W axis.
    pub w: Swizzle,
}
