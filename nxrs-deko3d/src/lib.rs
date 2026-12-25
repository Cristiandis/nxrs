//! Safe Rust wrappers over [deko3d] 0.5.0 for Nintendo Switch homebrew.
//!
//! [deko3d]: https://github.com/devkitPro/deko3d
//!
//! The raw bindings are in the `deko3d-sys` crate. This crate wraps the main
//! deko3d objects in owned types: handles are created from configuration
//! values and destroyed in `Drop`, and functions take slices and references
//! instead of raw pointers.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs_deko3d::{Device, MemBlock, MemBlockFlags, Queue, QueueFlags};
//!
//! let device = Device::new()?;
//! let block = MemBlock::new(&device, 0x1000, MemBlockFlags::CPU_UNCACHED | MemBlockFlags::GPU_CACHED)?;
//! let queue = Queue::new(&device, QueueFlags::GRAPHICS)?;
//! # Ok::<(), nxrs_deko3d::Error>(())
//! ```

#![no_std]
#![warn(missing_docs)]

extern crate alloc;

pub mod cmdbuf;
pub mod device;
pub mod error;
pub mod image;
pub mod memory;
pub mod queue;
pub mod sampler;
mod flags;
pub mod shader;
pub mod state;
pub mod swapchain;

pub use cmdbuf::{
    CmdBuf, CmdList, DkBlendState, DkBufExtents, DkColorState, DkColorWriteState, DkCopyBuf,
    DkDepthStencilState, DkImageRect, DkMultisampleState, DkRasterizerState, DkScissor,
    DkViewport, DkViewportSwizzle, DkVtxAttribState, DkVtxBufferState,
};
pub use device::{Device, DeviceFlags, Fence, Variable};
pub use error::{Error, Result};
pub use image::{
    Image, ImageDescriptor, ImageLayout, ImageLayoutConfig, ImageView, SamplerDescriptor,
    make_image_handle, make_sampler_handle, make_texture_handle,
};
pub use memory::{MemBlock, MemBlockFlags};
pub use queue::{Queue, QueueConfig, QueueFlags};
pub use sampler::Sampler;
pub use shader::Shader;
pub use state::{
    DkSampleLocation, blend_state_defaults, blend_state_set_factors, blend_state_set_ops,
    color_state_defaults, color_state_set_blend_enable, color_write_state_defaults,
    color_write_state_set_mask, depth_stencil_state_defaults, multisample_state_defaults,
    multisample_state_set_locations, rasterizer_state_defaults, vtx_attrib_state,
};
pub use swapchain::Swapchain;

pub use deko3d_sys::{
    DkBarrier, DkBlendFactor, DkBlendOp, DkCompareOp, DkCoverageModulation, DkCounter, DkDsSource,
    DkFace, DkFilter, DkFrontFace, DkImageFormat, DkImageSwizzle, DkImageType, DkIdxFormat,
    DkLogicOp, DkMipFilter, DkMsMode, DkPipelinePos, DkPolygonMode, DkPrimitive,
    DkProvokingVertex, DkSamplerReduction, DkStage, DkStencilOp, DkTiledCacheOp, DkTileSize,
    DkVarCompareOp, DkVarOp, DkVtxAttribSize, DkVtxAttribType, DkWrapMode,
};

/// Blend operations and factors.
pub use deko3d_sys::{
    DkBlendFactor_DkBlendFactor_DstAlpha as BLEND_FACTOR_DST_ALPHA,
    DkBlendFactor_DkBlendFactor_InvSrcAlpha as BLEND_FACTOR_INV_SRC_ALPHA,
    DkBlendFactor_DkBlendFactor_One as BLEND_FACTOR_ONE,
    DkBlendFactor_DkBlendFactor_SrcAlpha as BLEND_FACTOR_SRC_ALPHA,
    DkBlendFactor_DkBlendFactor_Zero as BLEND_FACTOR_ZERO,
    DkBlendOp_DkBlendOp_Add as BLEND_OP_ADD,
};

/// Face culling values.
pub use deko3d_sys::{
    DkFace_DkFace_Back as FACE_BACK,
    DkFace_DkFace_Front as FACE_FRONT,
    DkFace_DkFace_FrontAndBack as FACE_FRONT_AND_BACK,
    DkFace_DkFace_None as FACE_NONE,
};

/// Image channel swizzle values.
pub use deko3d_sys::{
    DkImageSwizzle_DkImageSwizzle_Alpha as SWIZZLE_ALPHA,
    DkImageSwizzle_DkImageSwizzle_Blue as SWIZZLE_BLUE,
    DkImageSwizzle_DkImageSwizzle_Green as SWIZZLE_GREEN,
    DkImageSwizzle_DkImageSwizzle_One as SWIZZLE_ONE,
    DkImageSwizzle_DkImageSwizzle_Red as SWIZZLE_RED,
    DkImageSwizzle_DkImageSwizzle_Zero as SWIZZLE_ZERO,
};

/// Vertex attribute sizes and types.
pub use deko3d_sys::{
    DkVtxAttribSize_DkVtxAttribSize_1x32 as ATTRIB_SIZE_1X32,
    DkVtxAttribSize_DkVtxAttribSize_2x16 as ATTRIB_SIZE_2X16,
    DkVtxAttribSize_DkVtxAttribSize_2x32 as ATTRIB_SIZE_2X32,
    DkVtxAttribSize_DkVtxAttribSize_3x32 as ATTRIB_SIZE_3X32,
    DkVtxAttribSize_DkVtxAttribSize_4x16 as ATTRIB_SIZE_4X16,
    DkVtxAttribSize_DkVtxAttribSize_4x32 as ATTRIB_SIZE_4X32,
    DkVtxAttribSize_DkVtxAttribSize_4x8 as ATTRIB_SIZE_4X8,
    DkVtxAttribType_DkVtxAttribType_Float as ATTRIB_TYPE_FLOAT,
    DkVtxAttribType_DkVtxAttribType_Snorm as ATTRIB_TYPE_SNORM,
    DkVtxAttribType_DkVtxAttribType_Unorm as ATTRIB_TYPE_UNORM,
};

/// Common image formats.
pub use deko3d_sys::{
    DkImageFormat_DkImageFormat_BGRA8_Unorm as BGRA8_UNORM,
    DkImageFormat_DkImageFormat_R8_Unorm as R8_UNORM,
    DkImageFormat_DkImageFormat_RGBA8_Unorm as RGBA8_UNORM,
    DkImageFormat_DkImageFormat_RGBA8_Unorm_sRGB as RGBA8_UNORM_SRGB,
    DkImageFormat_DkImageFormat_RGBX8_Unorm as RGBX8_UNORM,
    DkImageFormat_DkImageFormat_R32_Float as R32_FLOAT,
    DkImageFormat_DkImageFormat_R32_Uint as R32_UINT,
    DkImageFormat_DkImageFormat_Z16 as Z16,
    DkImageFormat_DkImageFormat_Z24S8 as Z24S8,
    DkImageFormat_DkImageFormat_ZF32 as ZF32,
};

/// Image flags.
pub use deko3d_sys::{
    DkImageFlags_BlockLinear as IMAGE_BLOCK_LINEAR,
    DkImageFlags_CustomTileSize as IMAGE_CUSTOM_TILE_SIZE,
    DkImageFlags_HwCompression as IMAGE_HW_COMPRESSION,
    DkImageFlags_PitchLinear as IMAGE_PITCH_LINEAR,
    DkImageFlags_Usage2DEngine as IMAGE_USAGE_2D_ENGINE,
    DkImageFlags_UsageLoadStore as IMAGE_USAGE_LOAD_STORE,
    DkImageFlags_UsagePresent as IMAGE_USAGE_PRESENT,
    DkImageFlags_UsageRender as IMAGE_USAGE_RENDER,
    DkImageFlags_UsageVideo as IMAGE_USAGE_VIDEO,
};

/// Image types.
pub use deko3d_sys::{
    DkImageType_DkImageType_1D as IMAGE_TYPE_1D,
    DkImageType_DkImageType_1DArray as IMAGE_TYPE_1D_ARRAY,
    DkImageType_DkImageType_2D as IMAGE_TYPE_2D,
    DkImageType_DkImageType_2DArray as IMAGE_TYPE_2D_ARRAY,
    DkImageType_DkImageType_2DMS as IMAGE_TYPE_2DMS,
    DkImageType_DkImageType_2DMSArray as IMAGE_TYPE_2DMS_ARRAY,
    DkImageType_DkImageType_3D as IMAGE_TYPE_3D,
    DkImageType_DkImageType_Buffer as IMAGE_TYPE_BUFFER,
    DkImageType_DkImageType_Cubemap as IMAGE_TYPE_CUBEMAP,
    DkImageType_DkImageType_CubemapArray as IMAGE_TYPE_CUBEMAP_ARRAY,
    DkImageType_DkImageType_Rectangle as IMAGE_TYPE_RECTANGLE,
};

/// Primitive types.
pub use deko3d_sys::{
    DkPrimitive_DkPrimitive_Lines as PRIMITIVE_LINES,
    DkPrimitive_DkPrimitive_LineLoop as PRIMITIVE_LINE_LOOP,
    DkPrimitive_DkPrimitive_LineStrip as PRIMITIVE_LINE_STRIP,
    DkPrimitive_DkPrimitive_Patches as PRIMITIVE_PATCH,
    DkPrimitive_DkPrimitive_Points as PRIMITIVE_POINTS,
    DkPrimitive_DkPrimitive_QuadStrip as PRIMITIVE_QUAD_STRIP,
    DkPrimitive_DkPrimitive_Quads as PRIMITIVE_QUADS,
    DkPrimitive_DkPrimitive_TriangleFan as PRIMITIVE_TRIANGLE_FAN,
    DkPrimitive_DkPrimitive_TriangleStrip as PRIMITIVE_TRIANGLE_STRIP,
    DkPrimitive_DkPrimitive_Triangles as PRIMITIVE_TRIANGLES,
};

/// Shader stages and stage flags.
pub use deko3d_sys::{
    DkStage_DkStage_Compute as STAGE_COMPUTE,
    DkStage_DkStage_Fragment as STAGE_FRAGMENT,
    DkStage_DkStage_Geometry as STAGE_GEOMETRY,
    DkStage_DkStage_TessCtrl as STAGE_TESS_CTRL,
    DkStage_DkStage_TessEval as STAGE_TESS_EVAL,
    DkStage_DkStage_Vertex as STAGE_VERTEX,
    DkStageFlag_Compute as STAGE_FLAG_COMPUTE,
    DkStageFlag_Fragment as STAGE_FLAG_FRAGMENT,
    DkStageFlag_Geometry as STAGE_FLAG_GEOMETRY,
    DkStageFlag_GraphicsMask as STAGE_FLAG_GRAPHICS_MASK,
    DkStageFlag_TessCtrl as STAGE_FLAG_TESS_CTRL,
    DkStageFlag_TessEval as STAGE_FLAG_TESS_EVAL,
    DkStageFlag_Vertex as STAGE_FLAG_VERTEX,
};

/// Barriers and cache invalidation flags.
pub use deko3d_sys::{
    DkBarrier_DkBarrier_Fragments as BARRIER_FRAGMENTS,
    DkBarrier_DkBarrier_Full as BARRIER_FULL,
    DkBarrier_DkBarrier_None as BARRIER_NONE,
    DkBarrier_DkBarrier_Primitives as BARRIER_PRIMITIVES,
    DkBarrier_DkBarrier_Tiles as BARRIER_TILES,
    DkInvalidateFlags_Descriptors as INVALIDATE_DESCRIPTORS,
    DkInvalidateFlags_Image as INVALIDATE_IMAGE,
    DkInvalidateFlags_L2Cache as INVALIDATE_L2_CACHE,
    DkInvalidateFlags_Shader as INVALIDATE_SHADER,
    DkInvalidateFlags_Zcull as INVALIDATE_ZCULL,
};

/// Color write masks and compare operations.
pub use deko3d_sys::{
    DkColorMask_A as COLOR_MASK_A,
    DkColorMask_B as COLOR_MASK_B,
    DkColorMask_G as COLOR_MASK_G,
    DkColorMask_R as COLOR_MASK_R,
    DkColorMask_RGB as COLOR_MASK_RGB,
    DkColorMask_RGBA as COLOR_MASK_RGBA,
    DkCompareOp_DkCompareOp_Always as COMPARE_ALWAYS,
    DkCompareOp_DkCompareOp_Equal as COMPARE_EQUAL,
    DkCompareOp_DkCompareOp_Gequal as COMPARE_GEQUAL,
    DkCompareOp_DkCompareOp_Greater as COMPARE_GREATER,
    DkCompareOp_DkCompareOp_Lequal as COMPARE_LEQUAL,
    DkCompareOp_DkCompareOp_Less as COMPARE_LESS,
    DkCompareOp_DkCompareOp_Never as COMPARE_NEVER,
    DkCompareOp_DkCompareOp_NotEqual as COMPARE_NOT_EQUAL,
};

/// Sampler filters, wrap modes, and variable operations.
pub use deko3d_sys::{
    DkFilter_DkFilter_Linear as FILTER_LINEAR,
    DkFilter_DkFilter_Nearest as FILTER_NEAREST,
    DkMipFilter_DkMipFilter_Linear as MIP_FILTER_LINEAR,
    DkMipFilter_DkMipFilter_Nearest as MIP_FILTER_NEAREST,
    DkMipFilter_DkMipFilter_None as MIP_FILTER_NONE,
    DkVarCompareOp_DkVarCompareOp_Equal as VAR_COMPARE_EQUAL,
    DkVarCompareOp_DkVarCompareOp_Sequential as VAR_COMPARE_SEQUENTIAL,
    DkVarOp_DkVarOp_Add as VAR_OP_ADD,
    DkVarOp_DkVarOp_And as VAR_OP_AND,
    DkVarOp_DkVarOp_Or as VAR_OP_OR,
    DkVarOp_DkVarOp_Set as VAR_OP_SET,
    DkVarOp_DkVarOp_Sub as VAR_OP_SUB,
    DkVarOp_DkVarOp_Xor as VAR_OP_XOR,
    DkWrapMode_DkWrapMode_Clamp as WRAP_CLAMP,
    DkWrapMode_DkWrapMode_ClampToBorder as WRAP_CLAMP_TO_BORDER,
    DkWrapMode_DkWrapMode_ClampToEdge as WRAP_CLAMP_TO_EDGE,
    DkWrapMode_DkWrapMode_MirrorClamp as WRAP_MIRROR_CLAMP,
    DkWrapMode_DkWrapMode_MirrorClampToBorder as WRAP_MIRROR_CLAMP_TO_BORDER,
    DkWrapMode_DkWrapMode_MirrorClampToEdge as WRAP_MIRROR_CLAMP_TO_EDGE,
    DkWrapMode_DkWrapMode_MirroredRepeat as WRAP_MIRRORED_REPEAT,
    DkWrapMode_DkWrapMode_Repeat as WRAP_REPEAT,
};
