//! Fixed function pipeline state initialization helpers.

use core::mem;
use deko3d_sys as sys;

pub use deko3d_sys::{
    DkBlendState, DkColorState, DkColorWriteState, DkDepthStencilState, DkMultisampleState,
    DkRasterizerState, DkSampleLocation, DkVtxAttribState,
};

/// Creates a vertex attribute state that reads `size` values of type `type_`
/// from vertex buffer `buffer_id` at byte `offset`.
pub fn vtx_attrib_state(
    buffer_id: u32,
    offset: u32,
    size: sys::DkVtxAttribSize,
    type_: sys::DkVtxAttribType,
) -> DkVtxAttribState {
    let mut state: DkVtxAttribState = unsafe { mem::zeroed() };
    state.set_bufferId(buffer_id);
    state.set_offset(offset);
    state.set_size(size);
    state.set_type(type_);
    state
}

/// Creates a rasterizer state with the deko3d defaults.
pub fn rasterizer_state_defaults() -> DkRasterizerState {
    let mut state: DkRasterizerState = unsafe { mem::zeroed() };
    unsafe { sys::deko3d_inline_dkRasterizerStateDefaults(&mut state) };
    state
}

/// Creates a multisample state with the deko3d defaults.
pub fn multisample_state_defaults() -> DkMultisampleState {
    let mut state: DkMultisampleState = unsafe { mem::zeroed() };
    unsafe { sys::deko3d_inline_dkMultisampleStateDefaults(&mut state) };
    state
}

/// Creates a color state with the deko3d defaults.
pub fn color_state_defaults() -> DkColorState {
    let mut state: DkColorState = unsafe { mem::zeroed() };
    unsafe { sys::deko3d_inline_dkColorStateDefaults(&mut state) };
    state
}

/// Enables or disables blending for render target `id`.
///
/// # Panics
///
/// Panics if `id` is not in 0..8.
pub fn color_state_set_blend_enable(state: &mut DkColorState, id: u32, enable: bool) {
    assert!(id < 8, "render target id must be less than 8");
    unsafe { sys::deko3d_inline_dkColorStateSetBlendEnable(state, id, enable) };
}

/// Creates a color write state with the deko3d defaults.
pub fn color_write_state_defaults() -> DkColorWriteState {
    let mut state: DkColorWriteState = unsafe { mem::zeroed() };
    unsafe { sys::deko3d_inline_dkColorWriteStateDefaults(&mut state) };
    state
}

/// Sets the write mask for render target `id`.
///
/// Use the `DkColorMask_*` constants from `deko3d-sys` or raw bits.
///
/// # Panics
///
/// Panics if `id` is not in 0..8.
pub fn color_write_state_set_mask(state: &mut DkColorWriteState, id: u32, mask: u32) {
    assert!(id < 8, "render target id must be less than 8");
    unsafe { sys::deko3d_inline_dkColorWriteStateSetMask(state, id, mask) };
}

/// Creates a blend state with the deko3d defaults.
pub fn blend_state_defaults() -> DkBlendState {
    let mut state: DkBlendState = unsafe { mem::zeroed() };
    unsafe { sys::deko3d_inline_dkBlendStateDefaults(&mut state) };
    state
}

/// Sets the color and alpha blend operations.
pub fn blend_state_set_ops(
    state: &mut DkBlendState,
    color_op: sys::DkBlendOp,
    alpha_op: sys::DkBlendOp,
) {
    // SAFETY: `state` is valid for the call.
    unsafe { sys::deko3d_inline_dkBlendStateSetOps(state, color_op, alpha_op) };
}

/// Sets the color and alpha blend factors.
pub fn blend_state_set_factors(
    state: &mut DkBlendState,
    src_color: sys::DkBlendFactor,
    dst_color: sys::DkBlendFactor,
    src_alpha: sys::DkBlendFactor,
    dst_alpha: sys::DkBlendFactor,
) {
    // SAFETY: `state` is valid for the call.
    unsafe {
        sys::deko3d_inline_dkBlendStateSetFactors(
            state, src_color, dst_color, src_alpha, dst_alpha,
        )
    };
}

/// Creates a depth stencil state with the deko3d defaults.
pub fn depth_stencil_state_defaults() -> DkDepthStencilState {
    let mut state: DkDepthStencilState = unsafe { mem::zeroed() };
    unsafe { sys::deko3d_inline_dkDepthStencilStateDefaults(&mut state) };
    state
}

/// Sets custom sample locations for a multisample state.
///
/// # Panics
///
/// Panics if `locations` has more than 4 entries.
pub fn multisample_state_set_locations(
    state: &mut DkMultisampleState,
    locations: &[DkSampleLocation],
) {
    assert!(locations.len() <= 4, "too many sample locations");
    // An empty slice selects the default pattern for the current mode.
    let ptr = if locations.is_empty() {
        core::ptr::null()
    } else {
        locations.as_ptr()
    };
    // SAFETY: `state` is valid and `locations` has at most 4 entries or is
    // null.
    unsafe { sys::dkMultisampleStateSetLocations(state, ptr, locations.len() as u32) };
}
