//! Typed versions of the deko3d enumerations.

use deko3d_sys as sys;

/// What to do to a [`Variable`](crate::Variable).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum VarOp {
    /// `DkVarOp_Set`.
    Set = sys::DkVarOp_DkVarOp_Set,
    /// `DkVarOp_Add`.
    Add = sys::DkVarOp_DkVarOp_Add,
    /// `DkVarOp_Sub`.
    Sub = sys::DkVarOp_DkVarOp_Sub,
    /// `DkVarOp_And`.
    And = sys::DkVarOp_DkVarOp_And,
    /// `DkVarOp_Or`.
    Or = sys::DkVarOp_DkVarOp_Or,
    /// `DkVarOp_Xor`.
    Xor = sys::DkVarOp_DkVarOp_Xor,
}

impl VarOp {
    pub(crate) const fn raw(self) -> sys::DkVarOp {
        self as u32
    }
}

/// How to compare a [`Variable`](crate::Variable).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum VarCompareOp {
    /// `DkVarCompareOp_Equal`.
    Equal = sys::DkVarCompareOp_DkVarCompareOp_Equal,
    /// `DkVarCompareOp_Sequential`.
    Sequential = sys::DkVarCompareOp_DkVarCompareOp_Sequential,
}

impl VarCompareOp {
    pub(crate) const fn raw(self) -> sys::DkVarCompareOp {
        self as u32
    }
}

/// A point in the GPU pipeline.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum PipelinePos {
    /// `DkPipelinePos_Top`.
    Top = sys::DkPipelinePos_DkPipelinePos_Top,
    /// `DkPipelinePos_Rasterizer`.
    Rasterizer = sys::DkPipelinePos_DkPipelinePos_Rasterizer,
    /// `DkPipelinePos_Bottom`.
    Bottom = sys::DkPipelinePos_DkPipelinePos_Bottom,
}

impl PipelinePos {
    pub(crate) const fn raw(self) -> sys::DkPipelinePos {
        self as u32
    }
}

/// A hardware counter.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Counter {
    /// `DkCounter_TimestampPipelineTop`.
    TimestampPipelineTop = sys::DkCounter_DkCounter_TimestampPipelineTop,
    /// `DkCounter_Timestamp`.
    Timestamp = sys::DkCounter_DkCounter_Timestamp,
    /// `DkCounter_SamplesPassed`.
    SamplesPassed = sys::DkCounter_DkCounter_SamplesPassed,
    /// `DkCounter_ZcullStats`.
    ZcullStats = sys::DkCounter_DkCounter_ZcullStats,
    /// `DkCounter_InputVertices`.
    InputVertices = sys::DkCounter_DkCounter_InputVertices,
    /// `DkCounter_InputPrimitives`.
    InputPrimitives = sys::DkCounter_DkCounter_InputPrimitives,
    /// `DkCounter_VertexShaderInvocations`.
    VertexShaderInvocations = sys::DkCounter_DkCounter_VertexShaderInvocations,
    /// `DkCounter_TessControlShaderInvocations`.
    TessControlShaderInvocations = sys::DkCounter_DkCounter_TessControlShaderInvocations,
    /// `DkCounter_TessEvaluationShaderInvocations`.
    TessEvaluationShaderInvocations = sys::DkCounter_DkCounter_TessEvaluationShaderInvocations,
    /// `DkCounter_GeometryShaderInvocations`.
    GeometryShaderInvocations = sys::DkCounter_DkCounter_GeometryShaderInvocations,
    /// `DkCounter_FragmentShaderInvocations`.
    FragmentShaderInvocations = sys::DkCounter_DkCounter_FragmentShaderInvocations,
    /// `DkCounter_TessEvaluationShaderPrimitives`.
    TessEvaluationShaderPrimitives = sys::DkCounter_DkCounter_TessEvaluationShaderPrimitives,
    /// `DkCounter_GeometryShaderPrimitives`.
    GeometryShaderPrimitives = sys::DkCounter_DkCounter_GeometryShaderPrimitives,
    /// `DkCounter_ClipperInputPrimitives`.
    ClipperInputPrimitives = sys::DkCounter_DkCounter_ClipperInputPrimitives,
    /// `DkCounter_ClipperOutputPrimitives`.
    ClipperOutputPrimitives = sys::DkCounter_DkCounter_ClipperOutputPrimitives,
    /// `DkCounter_PrimitivesGenerated`.
    PrimitivesGenerated = sys::DkCounter_DkCounter_PrimitivesGenerated,
    /// `DkCounter_TransformFeedbackPrimitivesWritten`.
    TransformFeedbackPrimitivesWritten =
        sys::DkCounter_DkCounter_TransformFeedbackPrimitivesWritten,
}

impl Counter {
    pub(crate) const fn raw(self) -> sys::DkCounter {
        self as u32
    }
}

/// A shader stage.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Stage {
    /// `DkStage_Vertex`.
    Vertex = sys::DkStage_DkStage_Vertex,
    /// `DkStage_TessCtrl`.
    TessCtrl = sys::DkStage_DkStage_TessCtrl,
    /// `DkStage_TessEval`.
    TessEval = sys::DkStage_DkStage_TessEval,
    /// `DkStage_Geometry`.
    Geometry = sys::DkStage_DkStage_Geometry,
    /// `DkStage_Fragment`.
    Fragment = sys::DkStage_DkStage_Fragment,
    /// `DkStage_Compute`.
    Compute = sys::DkStage_DkStage_Compute,
}

impl Stage {
    pub(crate) const fn raw(self) -> sys::DkStage {
        self as u32
    }

    pub(crate) fn from_raw(raw: sys::DkStage) -> Option<Self> {
        Some(match raw {
            sys::DkStage_DkStage_Vertex => Self::Vertex,
            sys::DkStage_DkStage_TessCtrl => Self::TessCtrl,
            sys::DkStage_DkStage_TessEval => Self::TessEval,
            sys::DkStage_DkStage_Geometry => Self::Geometry,
            sys::DkStage_DkStage_Fragment => Self::Fragment,
            sys::DkStage_DkStage_Compute => Self::Compute,
            _ => return None,
        })
    }
}

/// How much earlier work a barrier waits for.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Barrier {
    /// `DkBarrier_None`.
    None = sys::DkBarrier_DkBarrier_None,
    /// `DkBarrier_Tiles`.
    Tiles = sys::DkBarrier_DkBarrier_Tiles,
    /// `DkBarrier_Fragments`.
    Fragments = sys::DkBarrier_DkBarrier_Fragments,
    /// `DkBarrier_Primitives`.
    Primitives = sys::DkBarrier_DkBarrier_Primitives,
    /// `DkBarrier_Full`.
    Full = sys::DkBarrier_DkBarrier_Full,
}

impl Barrier {
    pub(crate) const fn raw(self) -> sys::DkBarrier {
        self as u32
    }
}

/// The shape of an image.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum ImageType {
    /// `DkImageType_1D`.
    D1 = sys::DkImageType_DkImageType_1D,
    /// `DkImageType_2D`.
    D2 = sys::DkImageType_DkImageType_2D,
    /// `DkImageType_3D`.
    D3 = sys::DkImageType_DkImageType_3D,
    /// `DkImageType_1DArray`.
    D1Array = sys::DkImageType_DkImageType_1DArray,
    /// `DkImageType_2DArray`.
    D2Array = sys::DkImageType_DkImageType_2DArray,
    /// `DkImageType_2DMS`.
    D2Ms = sys::DkImageType_DkImageType_2DMS,
    /// `DkImageType_2DMSArray`.
    D2MsArray = sys::DkImageType_DkImageType_2DMSArray,
    /// `DkImageType_Rectangle`.
    Rectangle = sys::DkImageType_DkImageType_Rectangle,
    /// `DkImageType_Cubemap`.
    Cubemap = sys::DkImageType_DkImageType_Cubemap,
    /// `DkImageType_CubemapArray`.
    CubemapArray = sys::DkImageType_DkImageType_CubemapArray,
    /// `DkImageType_Buffer`.
    Buffer = sys::DkImageType_DkImageType_Buffer,
}

impl ImageType {
    pub(crate) const fn raw(self) -> sys::DkImageType {
        self as u32
    }
}

/// The pixel format of an image.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum ImageFormat {
    /// `DkImageFormat_R8_Unorm`.
    R8Unorm = sys::DkImageFormat_DkImageFormat_R8_Unorm,
    /// `DkImageFormat_R8_Snorm`.
    R8Snorm = sys::DkImageFormat_DkImageFormat_R8_Snorm,
    /// `DkImageFormat_R8_Uint`.
    R8Uint = sys::DkImageFormat_DkImageFormat_R8_Uint,
    /// `DkImageFormat_R8_Sint`.
    R8Sint = sys::DkImageFormat_DkImageFormat_R8_Sint,
    /// `DkImageFormat_R16_Float`.
    R16Float = sys::DkImageFormat_DkImageFormat_R16_Float,
    /// `DkImageFormat_R16_Unorm`.
    R16Unorm = sys::DkImageFormat_DkImageFormat_R16_Unorm,
    /// `DkImageFormat_R16_Snorm`.
    R16Snorm = sys::DkImageFormat_DkImageFormat_R16_Snorm,
    /// `DkImageFormat_R16_Uint`.
    R16Uint = sys::DkImageFormat_DkImageFormat_R16_Uint,
    /// `DkImageFormat_R16_Sint`.
    R16Sint = sys::DkImageFormat_DkImageFormat_R16_Sint,
    /// `DkImageFormat_R32_Float`.
    R32Float = sys::DkImageFormat_DkImageFormat_R32_Float,
    /// `DkImageFormat_R32_Uint`.
    R32Uint = sys::DkImageFormat_DkImageFormat_R32_Uint,
    /// `DkImageFormat_R32_Sint`.
    R32Sint = sys::DkImageFormat_DkImageFormat_R32_Sint,
    /// `DkImageFormat_RG8_Unorm`.
    Rg8Unorm = sys::DkImageFormat_DkImageFormat_RG8_Unorm,
    /// `DkImageFormat_RG8_Snorm`.
    Rg8Snorm = sys::DkImageFormat_DkImageFormat_RG8_Snorm,
    /// `DkImageFormat_RG8_Uint`.
    Rg8Uint = sys::DkImageFormat_DkImageFormat_RG8_Uint,
    /// `DkImageFormat_RG8_Sint`.
    Rg8Sint = sys::DkImageFormat_DkImageFormat_RG8_Sint,
    /// `DkImageFormat_RG16_Float`.
    Rg16Float = sys::DkImageFormat_DkImageFormat_RG16_Float,
    /// `DkImageFormat_RG16_Unorm`.
    Rg16Unorm = sys::DkImageFormat_DkImageFormat_RG16_Unorm,
    /// `DkImageFormat_RG16_Snorm`.
    Rg16Snorm = sys::DkImageFormat_DkImageFormat_RG16_Snorm,
    /// `DkImageFormat_RG16_Uint`.
    Rg16Uint = sys::DkImageFormat_DkImageFormat_RG16_Uint,
    /// `DkImageFormat_RG16_Sint`.
    Rg16Sint = sys::DkImageFormat_DkImageFormat_RG16_Sint,
    /// `DkImageFormat_RG32_Float`.
    Rg32Float = sys::DkImageFormat_DkImageFormat_RG32_Float,
    /// `DkImageFormat_RG32_Uint`.
    Rg32Uint = sys::DkImageFormat_DkImageFormat_RG32_Uint,
    /// `DkImageFormat_RG32_Sint`.
    Rg32Sint = sys::DkImageFormat_DkImageFormat_RG32_Sint,
    /// `DkImageFormat_RGB32_Float`.
    Rgb32Float = sys::DkImageFormat_DkImageFormat_RGB32_Float,
    /// `DkImageFormat_RGB32_Uint`.
    Rgb32Uint = sys::DkImageFormat_DkImageFormat_RGB32_Uint,
    /// `DkImageFormat_RGB32_Sint`.
    Rgb32Sint = sys::DkImageFormat_DkImageFormat_RGB32_Sint,
    /// `DkImageFormat_RGBA8_Unorm`.
    Rgba8Unorm = sys::DkImageFormat_DkImageFormat_RGBA8_Unorm,
    /// `DkImageFormat_RGBA8_Snorm`.
    Rgba8Snorm = sys::DkImageFormat_DkImageFormat_RGBA8_Snorm,
    /// `DkImageFormat_RGBA8_Uint`.
    Rgba8Uint = sys::DkImageFormat_DkImageFormat_RGBA8_Uint,
    /// `DkImageFormat_RGBA8_Sint`.
    Rgba8Sint = sys::DkImageFormat_DkImageFormat_RGBA8_Sint,
    /// `DkImageFormat_RGBA16_Float`.
    Rgba16Float = sys::DkImageFormat_DkImageFormat_RGBA16_Float,
    /// `DkImageFormat_RGBA16_Unorm`.
    Rgba16Unorm = sys::DkImageFormat_DkImageFormat_RGBA16_Unorm,
    /// `DkImageFormat_RGBA16_Snorm`.
    Rgba16Snorm = sys::DkImageFormat_DkImageFormat_RGBA16_Snorm,
    /// `DkImageFormat_RGBA16_Uint`.
    Rgba16Uint = sys::DkImageFormat_DkImageFormat_RGBA16_Uint,
    /// `DkImageFormat_RGBA16_Sint`.
    Rgba16Sint = sys::DkImageFormat_DkImageFormat_RGBA16_Sint,
    /// `DkImageFormat_RGBA32_Float`.
    Rgba32Float = sys::DkImageFormat_DkImageFormat_RGBA32_Float,
    /// `DkImageFormat_RGBA32_Uint`.
    Rgba32Uint = sys::DkImageFormat_DkImageFormat_RGBA32_Uint,
    /// `DkImageFormat_RGBA32_Sint`.
    Rgba32Sint = sys::DkImageFormat_DkImageFormat_RGBA32_Sint,
    /// `DkImageFormat_S8`.
    S8 = sys::DkImageFormat_DkImageFormat_S8,
    /// `DkImageFormat_Z16`.
    Z16 = sys::DkImageFormat_DkImageFormat_Z16,
    /// `DkImageFormat_Z24X8`.
    Z24x8 = sys::DkImageFormat_DkImageFormat_Z24X8,
    /// `DkImageFormat_ZF32`.
    Zf32 = sys::DkImageFormat_DkImageFormat_ZF32,
    /// `DkImageFormat_Z24S8`.
    Z24s8 = sys::DkImageFormat_DkImageFormat_Z24S8,
    /// `DkImageFormat_ZF32_X24S8`.
    Zf32X24s8 = sys::DkImageFormat_DkImageFormat_ZF32_X24S8,
    /// `DkImageFormat_RGBX8_Unorm_sRGB`.
    Rgbx8UnormSrgb = sys::DkImageFormat_DkImageFormat_RGBX8_Unorm_sRGB,
    /// `DkImageFormat_RGBA8_Unorm_sRGB`.
    Rgba8UnormSrgb = sys::DkImageFormat_DkImageFormat_RGBA8_Unorm_sRGB,
    /// `DkImageFormat_RGBA4_Unorm`.
    Rgba4Unorm = sys::DkImageFormat_DkImageFormat_RGBA4_Unorm,
    /// `DkImageFormat_RGB5_Unorm`.
    Rgb5Unorm = sys::DkImageFormat_DkImageFormat_RGB5_Unorm,
    /// `DkImageFormat_RGB5A1_Unorm`.
    Rgb5a1Unorm = sys::DkImageFormat_DkImageFormat_RGB5A1_Unorm,
    /// `DkImageFormat_RGB565_Unorm`.
    Rgb565Unorm = sys::DkImageFormat_DkImageFormat_RGB565_Unorm,
    /// `DkImageFormat_RGB10A2_Unorm`.
    Rgb10a2Unorm = sys::DkImageFormat_DkImageFormat_RGB10A2_Unorm,
    /// `DkImageFormat_RGB10A2_Uint`.
    Rgb10a2Uint = sys::DkImageFormat_DkImageFormat_RGB10A2_Uint,
    /// `DkImageFormat_RG11B10_Float`.
    Rg11b10Float = sys::DkImageFormat_DkImageFormat_RG11B10_Float,
    /// `DkImageFormat_E5BGR9_Float`.
    E5bgr9Float = sys::DkImageFormat_DkImageFormat_E5BGR9_Float,
    /// `DkImageFormat_RGB_BC1`.
    RgbBc1 = sys::DkImageFormat_DkImageFormat_RGB_BC1,
    /// `DkImageFormat_RGBA_BC1`.
    RgbaBc1 = sys::DkImageFormat_DkImageFormat_RGBA_BC1,
    /// `DkImageFormat_RGBA_BC2`.
    RgbaBc2 = sys::DkImageFormat_DkImageFormat_RGBA_BC2,
    /// `DkImageFormat_RGBA_BC3`.
    RgbaBc3 = sys::DkImageFormat_DkImageFormat_RGBA_BC3,
    /// `DkImageFormat_RGB_BC1_sRGB`.
    RgbBc1Srgb = sys::DkImageFormat_DkImageFormat_RGB_BC1_sRGB,
    /// `DkImageFormat_RGBA_BC1_sRGB`.
    RgbaBc1Srgb = sys::DkImageFormat_DkImageFormat_RGBA_BC1_sRGB,
    /// `DkImageFormat_RGBA_BC2_sRGB`.
    RgbaBc2Srgb = sys::DkImageFormat_DkImageFormat_RGBA_BC2_sRGB,
    /// `DkImageFormat_RGBA_BC3_sRGB`.
    RgbaBc3Srgb = sys::DkImageFormat_DkImageFormat_RGBA_BC3_sRGB,
    /// `DkImageFormat_R_BC4_Unorm`.
    RBc4Unorm = sys::DkImageFormat_DkImageFormat_R_BC4_Unorm,
    /// `DkImageFormat_R_BC4_Snorm`.
    RBc4Snorm = sys::DkImageFormat_DkImageFormat_R_BC4_Snorm,
    /// `DkImageFormat_RG_BC5_Unorm`.
    RgBc5Unorm = sys::DkImageFormat_DkImageFormat_RG_BC5_Unorm,
    /// `DkImageFormat_RG_BC5_Snorm`.
    RgBc5Snorm = sys::DkImageFormat_DkImageFormat_RG_BC5_Snorm,
    /// `DkImageFormat_RGBA_BC7_Unorm`.
    RgbaBc7Unorm = sys::DkImageFormat_DkImageFormat_RGBA_BC7_Unorm,
    /// `DkImageFormat_RGBA_BC7_Unorm_sRGB`.
    RgbaBc7UnormSrgb = sys::DkImageFormat_DkImageFormat_RGBA_BC7_Unorm_sRGB,
    /// `DkImageFormat_RGBA_BC6H_SF16_Float`.
    RgbaBc6hSf16Float = sys::DkImageFormat_DkImageFormat_RGBA_BC6H_SF16_Float,
    /// `DkImageFormat_RGBA_BC6H_UF16_Float`.
    RgbaBc6hUf16Float = sys::DkImageFormat_DkImageFormat_RGBA_BC6H_UF16_Float,
    /// `DkImageFormat_RGBX8_Unorm`.
    Rgbx8Unorm = sys::DkImageFormat_DkImageFormat_RGBX8_Unorm,
    /// `DkImageFormat_RGBX8_Snorm`.
    Rgbx8Snorm = sys::DkImageFormat_DkImageFormat_RGBX8_Snorm,
    /// `DkImageFormat_RGBX8_Uint`.
    Rgbx8Uint = sys::DkImageFormat_DkImageFormat_RGBX8_Uint,
    /// `DkImageFormat_RGBX8_Sint`.
    Rgbx8Sint = sys::DkImageFormat_DkImageFormat_RGBX8_Sint,
    /// `DkImageFormat_RGBX16_Float`.
    Rgbx16Float = sys::DkImageFormat_DkImageFormat_RGBX16_Float,
    /// `DkImageFormat_RGBX16_Unorm`.
    Rgbx16Unorm = sys::DkImageFormat_DkImageFormat_RGBX16_Unorm,
    /// `DkImageFormat_RGBX16_Snorm`.
    Rgbx16Snorm = sys::DkImageFormat_DkImageFormat_RGBX16_Snorm,
    /// `DkImageFormat_RGBX16_Uint`.
    Rgbx16Uint = sys::DkImageFormat_DkImageFormat_RGBX16_Uint,
    /// `DkImageFormat_RGBX16_Sint`.
    Rgbx16Sint = sys::DkImageFormat_DkImageFormat_RGBX16_Sint,
    /// `DkImageFormat_RGBX32_Float`.
    Rgbx32Float = sys::DkImageFormat_DkImageFormat_RGBX32_Float,
    /// `DkImageFormat_RGBX32_Uint`.
    Rgbx32Uint = sys::DkImageFormat_DkImageFormat_RGBX32_Uint,
    /// `DkImageFormat_RGBX32_Sint`.
    Rgbx32Sint = sys::DkImageFormat_DkImageFormat_RGBX32_Sint,
    /// `DkImageFormat_RGBA_ASTC_4x4`.
    RgbaAstc4x4 = sys::DkImageFormat_DkImageFormat_RGBA_ASTC_4x4,
    /// `DkImageFormat_RGBA_ASTC_5x4`.
    RgbaAstc5x4 = sys::DkImageFormat_DkImageFormat_RGBA_ASTC_5x4,
    /// `DkImageFormat_RGBA_ASTC_5x5`.
    RgbaAstc5x5 = sys::DkImageFormat_DkImageFormat_RGBA_ASTC_5x5,
    /// `DkImageFormat_RGBA_ASTC_6x5`.
    RgbaAstc6x5 = sys::DkImageFormat_DkImageFormat_RGBA_ASTC_6x5,
    /// `DkImageFormat_RGBA_ASTC_6x6`.
    RgbaAstc6x6 = sys::DkImageFormat_DkImageFormat_RGBA_ASTC_6x6,
    /// `DkImageFormat_RGBA_ASTC_8x5`.
    RgbaAstc8x5 = sys::DkImageFormat_DkImageFormat_RGBA_ASTC_8x5,
    /// `DkImageFormat_RGBA_ASTC_8x6`.
    RgbaAstc8x6 = sys::DkImageFormat_DkImageFormat_RGBA_ASTC_8x6,
    /// `DkImageFormat_RGBA_ASTC_8x8`.
    RgbaAstc8x8 = sys::DkImageFormat_DkImageFormat_RGBA_ASTC_8x8,
    /// `DkImageFormat_RGBA_ASTC_10x5`.
    RgbaAstc10x5 = sys::DkImageFormat_DkImageFormat_RGBA_ASTC_10x5,
    /// `DkImageFormat_RGBA_ASTC_10x6`.
    RgbaAstc10x6 = sys::DkImageFormat_DkImageFormat_RGBA_ASTC_10x6,
    /// `DkImageFormat_RGBA_ASTC_10x8`.
    RgbaAstc10x8 = sys::DkImageFormat_DkImageFormat_RGBA_ASTC_10x8,
    /// `DkImageFormat_RGBA_ASTC_10x10`.
    RgbaAstc10x10 = sys::DkImageFormat_DkImageFormat_RGBA_ASTC_10x10,
    /// `DkImageFormat_RGBA_ASTC_12x10`.
    RgbaAstc12x10 = sys::DkImageFormat_DkImageFormat_RGBA_ASTC_12x10,
    /// `DkImageFormat_RGBA_ASTC_12x12`.
    RgbaAstc12x12 = sys::DkImageFormat_DkImageFormat_RGBA_ASTC_12x12,
    /// `DkImageFormat_RGBA_ASTC_4x4_sRGB`.
    RgbaAstc4x4Srgb = sys::DkImageFormat_DkImageFormat_RGBA_ASTC_4x4_sRGB,
    /// `DkImageFormat_RGBA_ASTC_5x4_sRGB`.
    RgbaAstc5x4Srgb = sys::DkImageFormat_DkImageFormat_RGBA_ASTC_5x4_sRGB,
    /// `DkImageFormat_RGBA_ASTC_5x5_sRGB`.
    RgbaAstc5x5Srgb = sys::DkImageFormat_DkImageFormat_RGBA_ASTC_5x5_sRGB,
    /// `DkImageFormat_RGBA_ASTC_6x5_sRGB`.
    RgbaAstc6x5Srgb = sys::DkImageFormat_DkImageFormat_RGBA_ASTC_6x5_sRGB,
    /// `DkImageFormat_RGBA_ASTC_6x6_sRGB`.
    RgbaAstc6x6Srgb = sys::DkImageFormat_DkImageFormat_RGBA_ASTC_6x6_sRGB,
    /// `DkImageFormat_RGBA_ASTC_8x5_sRGB`.
    RgbaAstc8x5Srgb = sys::DkImageFormat_DkImageFormat_RGBA_ASTC_8x5_sRGB,
    /// `DkImageFormat_RGBA_ASTC_8x6_sRGB`.
    RgbaAstc8x6Srgb = sys::DkImageFormat_DkImageFormat_RGBA_ASTC_8x6_sRGB,
    /// `DkImageFormat_RGBA_ASTC_8x8_sRGB`.
    RgbaAstc8x8Srgb = sys::DkImageFormat_DkImageFormat_RGBA_ASTC_8x8_sRGB,
    /// `DkImageFormat_RGBA_ASTC_10x5_sRGB`.
    RgbaAstc10x5Srgb = sys::DkImageFormat_DkImageFormat_RGBA_ASTC_10x5_sRGB,
    /// `DkImageFormat_RGBA_ASTC_10x6_sRGB`.
    RgbaAstc10x6Srgb = sys::DkImageFormat_DkImageFormat_RGBA_ASTC_10x6_sRGB,
    /// `DkImageFormat_RGBA_ASTC_10x8_sRGB`.
    RgbaAstc10x8Srgb = sys::DkImageFormat_DkImageFormat_RGBA_ASTC_10x8_sRGB,
    /// `DkImageFormat_RGBA_ASTC_10x10_sRGB`.
    RgbaAstc10x10Srgb = sys::DkImageFormat_DkImageFormat_RGBA_ASTC_10x10_sRGB,
    /// `DkImageFormat_RGBA_ASTC_12x10_sRGB`.
    RgbaAstc12x10Srgb = sys::DkImageFormat_DkImageFormat_RGBA_ASTC_12x10_sRGB,
    /// `DkImageFormat_RGBA_ASTC_12x12_sRGB`.
    RgbaAstc12x12Srgb = sys::DkImageFormat_DkImageFormat_RGBA_ASTC_12x12_sRGB,
    /// `DkImageFormat_BGR565_Unorm`.
    Bgr565Unorm = sys::DkImageFormat_DkImageFormat_BGR565_Unorm,
    /// `DkImageFormat_BGR5_Unorm`.
    Bgr5Unorm = sys::DkImageFormat_DkImageFormat_BGR5_Unorm,
    /// `DkImageFormat_BGR5A1_Unorm`.
    Bgr5a1Unorm = sys::DkImageFormat_DkImageFormat_BGR5A1_Unorm,
    /// `DkImageFormat_A5BGR5_Unorm`.
    A5bgr5Unorm = sys::DkImageFormat_DkImageFormat_A5BGR5_Unorm,
    /// `DkImageFormat_BGRX8_Unorm`.
    Bgrx8Unorm = sys::DkImageFormat_DkImageFormat_BGRX8_Unorm,
    /// `DkImageFormat_BGRA8_Unorm`.
    Bgra8Unorm = sys::DkImageFormat_DkImageFormat_BGRA8_Unorm,
    /// `DkImageFormat_BGRX8_Unorm_sRGB`.
    Bgrx8UnormSrgb = sys::DkImageFormat_DkImageFormat_BGRX8_Unorm_sRGB,
    /// `DkImageFormat_BGRA8_Unorm_sRGB`.
    Bgra8UnormSrgb = sys::DkImageFormat_DkImageFormat_BGRA8_Unorm_sRGB,
    /// `DkImageFormat_R_ETC2_Unorm`.
    REtc2Unorm = sys::DkImageFormat_DkImageFormat_R_ETC2_Unorm,
    /// `DkImageFormat_R_ETC2_Snorm`.
    REtc2Snorm = sys::DkImageFormat_DkImageFormat_R_ETC2_Snorm,
    /// `DkImageFormat_RG_ETC2_Unorm`.
    RgEtc2Unorm = sys::DkImageFormat_DkImageFormat_RG_ETC2_Unorm,
    /// `DkImageFormat_RG_ETC2_Snorm`.
    RgEtc2Snorm = sys::DkImageFormat_DkImageFormat_RG_ETC2_Snorm,
    /// `DkImageFormat_RGB_ETC2`.
    RgbEtc2 = sys::DkImageFormat_DkImageFormat_RGB_ETC2,
    /// `DkImageFormat_RGB_PTA_ETC2`.
    RgbPtaEtc2 = sys::DkImageFormat_DkImageFormat_RGB_PTA_ETC2,
    /// `DkImageFormat_RGBA_ETC2`.
    RgbaEtc2 = sys::DkImageFormat_DkImageFormat_RGBA_ETC2,
    /// `DkImageFormat_RGB_ETC2_sRGB`.
    RgbEtc2Srgb = sys::DkImageFormat_DkImageFormat_RGB_ETC2_sRGB,
    /// `DkImageFormat_RGB_PTA_ETC2_sRGB`.
    RgbPtaEtc2Srgb = sys::DkImageFormat_DkImageFormat_RGB_PTA_ETC2_sRGB,
    /// `DkImageFormat_RGBA_ETC2_sRGB`.
    RgbaEtc2Srgb = sys::DkImageFormat_DkImageFormat_RGBA_ETC2_sRGB,
}

impl ImageFormat {
    pub(crate) const fn raw(self) -> sys::DkImageFormat {
        self as u32
    }

    /// Returns the width, height and size in bytes of one block.
    ///
    /// Uncompressed formats have blocks of one pixel.
    pub const fn block(self) -> (u32, u32, u32) {
        match self {
            Self::R8Unorm | Self::R8Snorm | Self::R8Uint | Self::R8Sint | Self::S8 => (1, 1, 1),
            Self::R16Float
            | Self::R16Unorm
            | Self::R16Snorm
            | Self::R16Uint
            | Self::R16Sint
            | Self::Rg8Unorm
            | Self::Rg8Snorm
            | Self::Rg8Uint
            | Self::Rg8Sint
            | Self::Z16
            | Self::Rgba4Unorm
            | Self::Rgb5Unorm
            | Self::Rgb5a1Unorm
            | Self::Rgb565Unorm
            | Self::Bgr565Unorm
            | Self::Bgr5Unorm
            | Self::Bgr5a1Unorm
            | Self::A5bgr5Unorm => (1, 1, 2),
            Self::R32Float
            | Self::R32Uint
            | Self::R32Sint
            | Self::Rg16Float
            | Self::Rg16Unorm
            | Self::Rg16Snorm
            | Self::Rg16Uint
            | Self::Rg16Sint
            | Self::Rgba8Unorm
            | Self::Rgba8Snorm
            | Self::Rgba8Uint
            | Self::Rgba8Sint
            | Self::Z24x8
            | Self::Zf32
            | Self::Z24s8
            | Self::Rgbx8UnormSrgb
            | Self::Rgba8UnormSrgb
            | Self::Rgb10a2Unorm
            | Self::Rgb10a2Uint
            | Self::Rg11b10Float
            | Self::E5bgr9Float
            | Self::Rgbx8Unorm
            | Self::Rgbx8Snorm
            | Self::Rgbx8Uint
            | Self::Rgbx8Sint
            | Self::Bgrx8Unorm
            | Self::Bgra8Unorm
            | Self::Bgrx8UnormSrgb
            | Self::Bgra8UnormSrgb => (1, 1, 4),
            Self::Rg32Float
            | Self::Rg32Uint
            | Self::Rg32Sint
            | Self::Rgba16Float
            | Self::Rgba16Unorm
            | Self::Rgba16Snorm
            | Self::Rgba16Uint
            | Self::Rgba16Sint
            | Self::Zf32X24s8
            | Self::Rgbx16Float
            | Self::Rgbx16Unorm
            | Self::Rgbx16Snorm
            | Self::Rgbx16Uint
            | Self::Rgbx16Sint => (1, 1, 8),
            Self::Rgb32Float | Self::Rgb32Uint | Self::Rgb32Sint => (1, 1, 12),
            Self::Rgba32Float
            | Self::Rgba32Uint
            | Self::Rgba32Sint
            | Self::Rgbx32Float
            | Self::Rgbx32Uint
            | Self::Rgbx32Sint => (1, 1, 16),
            Self::RgbBc1
            | Self::RgbaBc1
            | Self::RgbBc1Srgb
            | Self::RgbaBc1Srgb
            | Self::RBc4Unorm
            | Self::RBc4Snorm
            | Self::REtc2Unorm
            | Self::REtc2Snorm
            | Self::RgbEtc2
            | Self::RgbPtaEtc2
            | Self::RgbEtc2Srgb
            | Self::RgbPtaEtc2Srgb => (4, 4, 8),
            Self::RgbaBc2
            | Self::RgbaBc3
            | Self::RgbaBc2Srgb
            | Self::RgbaBc3Srgb
            | Self::RgBc5Unorm
            | Self::RgBc5Snorm
            | Self::RgbaBc7Unorm
            | Self::RgbaBc7UnormSrgb
            | Self::RgbaBc6hSf16Float
            | Self::RgbaBc6hUf16Float
            | Self::RgbaAstc4x4
            | Self::RgbaAstc4x4Srgb
            | Self::RgEtc2Unorm
            | Self::RgEtc2Snorm
            | Self::RgbaEtc2
            | Self::RgbaEtc2Srgb => (4, 4, 16),
            Self::RgbaAstc5x4 | Self::RgbaAstc5x4Srgb => (5, 4, 16),
            Self::RgbaAstc5x5 | Self::RgbaAstc5x5Srgb => (5, 5, 16),
            Self::RgbaAstc6x5 | Self::RgbaAstc6x5Srgb => (6, 5, 16),
            Self::RgbaAstc6x6 | Self::RgbaAstc6x6Srgb => (6, 6, 16),
            Self::RgbaAstc8x5 | Self::RgbaAstc8x5Srgb => (8, 5, 16),
            Self::RgbaAstc8x6 | Self::RgbaAstc8x6Srgb => (8, 6, 16),
            Self::RgbaAstc8x8 | Self::RgbaAstc8x8Srgb => (8, 8, 16),
            Self::RgbaAstc10x5 | Self::RgbaAstc10x5Srgb => (10, 5, 16),
            Self::RgbaAstc10x6 | Self::RgbaAstc10x6Srgb => (10, 6, 16),
            Self::RgbaAstc10x8 | Self::RgbaAstc10x8Srgb => (10, 8, 16),
            Self::RgbaAstc10x10 | Self::RgbaAstc10x10Srgb => (10, 10, 16),
            Self::RgbaAstc12x10 | Self::RgbaAstc12x10Srgb => (12, 10, 16),
            Self::RgbaAstc12x12 | Self::RgbaAstc12x12Srgb => (12, 12, 16),
        }
    }
}

/// Where a color channel gets its value.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum ImageSwizzle {
    /// `DkImageSwizzle_Zero`.
    Zero = sys::DkImageSwizzle_DkImageSwizzle_Zero,
    /// `DkImageSwizzle_One`.
    One = sys::DkImageSwizzle_DkImageSwizzle_One,
    /// `DkImageSwizzle_Red`.
    Red = sys::DkImageSwizzle_DkImageSwizzle_Red,
    /// `DkImageSwizzle_Green`.
    Green = sys::DkImageSwizzle_DkImageSwizzle_Green,
    /// `DkImageSwizzle_Blue`.
    Blue = sys::DkImageSwizzle_DkImageSwizzle_Blue,
    /// `DkImageSwizzle_Alpha`.
    Alpha = sys::DkImageSwizzle_DkImageSwizzle_Alpha,
}

impl ImageSwizzle {
    pub(crate) const fn raw(self) -> sys::DkImageSwizzle {
        self as u32
    }
}

/// How many samples each pixel has.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum MsMode {
    /// `DkMsMode_1x`.
    X1 = sys::DkMsMode_DkMsMode_1x,
    /// `DkMsMode_2x`.
    X2 = sys::DkMsMode_DkMsMode_2x,
    /// `DkMsMode_4x`.
    X4 = sys::DkMsMode_DkMsMode_4x,
    /// `DkMsMode_8x`.
    X8 = sys::DkMsMode_DkMsMode_8x,
}

impl MsMode {
    pub(crate) const fn raw(self) -> sys::DkMsMode {
        self as u32
    }
}

/// Which part of a depth stencil image a shader reads.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum DsSource {
    /// `DkDsSource_Depth`.
    Depth = sys::DkDsSource_DkDsSource_Depth,
    /// `DkDsSource_Stencil`.
    Stencil = sys::DkDsSource_DkDsSource_Stencil,
}

impl DsSource {
    pub(crate) const fn raw(self) -> sys::DkDsSource {
        self as u32
    }
}

/// How a texture is filtered.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Filter {
    /// `DkFilter_Nearest`.
    Nearest = sys::DkFilter_DkFilter_Nearest,
    /// `DkFilter_Linear`.
    Linear = sys::DkFilter_DkFilter_Linear,
}

impl Filter {
    pub(crate) const fn raw(self) -> sys::DkFilter {
        self as u32
    }
}

/// How mipmap levels are filtered.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum MipFilter {
    /// `DkMipFilter_None`.
    None = sys::DkMipFilter_DkMipFilter_None,
    /// `DkMipFilter_Nearest`.
    Nearest = sys::DkMipFilter_DkMipFilter_Nearest,
    /// `DkMipFilter_Linear`.
    Linear = sys::DkMipFilter_DkMipFilter_Linear,
}

impl MipFilter {
    pub(crate) const fn raw(self) -> sys::DkMipFilter {
        self as u32
    }
}

/// What a sampler returns outside a texture.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum WrapMode {
    /// `DkWrapMode_Repeat`.
    Repeat = sys::DkWrapMode_DkWrapMode_Repeat,
    /// `DkWrapMode_MirroredRepeat`.
    MirroredRepeat = sys::DkWrapMode_DkWrapMode_MirroredRepeat,
    /// `DkWrapMode_ClampToEdge`.
    ClampToEdge = sys::DkWrapMode_DkWrapMode_ClampToEdge,
    /// `DkWrapMode_ClampToBorder`.
    ClampToBorder = sys::DkWrapMode_DkWrapMode_ClampToBorder,
    /// `DkWrapMode_Clamp`.
    Clamp = sys::DkWrapMode_DkWrapMode_Clamp,
    /// `DkWrapMode_MirrorClampToEdge`.
    MirrorClampToEdge = sys::DkWrapMode_DkWrapMode_MirrorClampToEdge,
    /// `DkWrapMode_MirrorClampToBorder`.
    MirrorClampToBorder = sys::DkWrapMode_DkWrapMode_MirrorClampToBorder,
    /// `DkWrapMode_MirrorClamp`.
    MirrorClamp = sys::DkWrapMode_DkWrapMode_MirrorClamp,
}

impl WrapMode {
    pub(crate) const fn raw(self) -> sys::DkWrapMode {
        self as u32
    }
}

/// A comparison.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum CompareOp {
    /// `DkCompareOp_Never`.
    Never = sys::DkCompareOp_DkCompareOp_Never,
    /// `DkCompareOp_Less`.
    Less = sys::DkCompareOp_DkCompareOp_Less,
    /// `DkCompareOp_Equal`.
    Equal = sys::DkCompareOp_DkCompareOp_Equal,
    /// `DkCompareOp_Lequal`.
    LessOrEqual = sys::DkCompareOp_DkCompareOp_Lequal,
    /// `DkCompareOp_Greater`.
    Greater = sys::DkCompareOp_DkCompareOp_Greater,
    /// `DkCompareOp_NotEqual`.
    NotEqual = sys::DkCompareOp_DkCompareOp_NotEqual,
    /// `DkCompareOp_Gequal`.
    GreaterOrEqual = sys::DkCompareOp_DkCompareOp_Gequal,
    /// `DkCompareOp_Always`.
    Always = sys::DkCompareOp_DkCompareOp_Always,
}

impl CompareOp {
    pub(crate) const fn raw(self) -> sys::DkCompareOp {
        self as u32
    }
}

/// How a sampler combines texels.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum SamplerReduction {
    /// `DkSamplerReduction_WeightedAverage`.
    WeightedAverage = sys::DkSamplerReduction_DkSamplerReduction_WeightedAverage,
    /// `DkSamplerReduction_Min`.
    Min = sys::DkSamplerReduction_DkSamplerReduction_Min,
    /// `DkSamplerReduction_Max`.
    Max = sys::DkSamplerReduction_DkSamplerReduction_Max,
}

impl SamplerReduction {
    pub(crate) const fn raw(self) -> sys::DkSamplerReduction {
        self as u32
    }
}

/// Where a viewport axis gets its value.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Swizzle {
    /// `DkSwizzle_PositiveX`.
    PositiveX = sys::DkSwizzle_DkSwizzle_PositiveX,
    /// `DkSwizzle_NegativeX`.
    NegativeX = sys::DkSwizzle_DkSwizzle_NegativeX,
    /// `DkSwizzle_PositiveY`.
    PositiveY = sys::DkSwizzle_DkSwizzle_PositiveY,
    /// `DkSwizzle_NegativeY`.
    NegativeY = sys::DkSwizzle_DkSwizzle_NegativeY,
    /// `DkSwizzle_PositiveZ`.
    PositiveZ = sys::DkSwizzle_DkSwizzle_PositiveZ,
    /// `DkSwizzle_NegativeZ`.
    NegativeZ = sys::DkSwizzle_DkSwizzle_NegativeZ,
    /// `DkSwizzle_PositiveW`.
    PositiveW = sys::DkSwizzle_DkSwizzle_PositiveW,
    /// `DkSwizzle_NegativeW`.
    NegativeW = sys::DkSwizzle_DkSwizzle_NegativeW,
}

impl Swizzle {
    #[allow(dead_code)]
    pub(crate) const fn raw(self) -> sys::DkSwizzle {
        self as u32
    }
}

/// How polygons are drawn.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum PolygonMode {
    /// `DkPolygonMode_Point`.
    Point = sys::DkPolygonMode_DkPolygonMode_Point,
    /// `DkPolygonMode_Line`.
    Line = sys::DkPolygonMode_DkPolygonMode_Line,
    /// `DkPolygonMode_Fill`.
    Fill = sys::DkPolygonMode_DkPolygonMode_Fill,
}

impl PolygonMode {
    pub(crate) const fn raw(self) -> sys::DkPolygonMode {
        self as u32
    }
}

/// Which polygon faces are selected.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Face {
    /// `DkFace_None`.
    None = sys::DkFace_DkFace_None,
    /// `DkFace_Front`.
    Front = sys::DkFace_DkFace_Front,
    /// `DkFace_Back`.
    Back = sys::DkFace_DkFace_Back,
    /// `DkFace_FrontAndBack`.
    FrontAndBack = sys::DkFace_DkFace_FrontAndBack,
}

impl Face {
    pub(crate) const fn raw(self) -> sys::DkFace {
        self as u32
    }
}

/// Which winding order faces the viewer.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum FrontFace {
    /// `DkFrontFace_CW`.
    Clockwise = sys::DkFrontFace_DkFrontFace_CW,
    /// `DkFrontFace_CCW`.
    CounterClockwise = sys::DkFrontFace_DkFrontFace_CCW,
}

impl FrontFace {
    pub(crate) const fn raw(self) -> sys::DkFrontFace {
        self as u32
    }
}

/// Which vertex supplies flat attributes.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum ProvokingVertex {
    /// `DkProvokingVertex_First`.
    First = sys::DkProvokingVertex_DkProvokingVertex_First,
    /// `DkProvokingVertex_Last`.
    Last = sys::DkProvokingVertex_DkProvokingVertex_Last,
}

impl ProvokingVertex {
    pub(crate) const fn raw(self) -> sys::DkProvokingVertex {
        self as u32
    }
}

/// Which channels coverage modulates.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum CoverageModulation {
    /// `DkCoverageModulation_None`.
    None = sys::DkCoverageModulation_DkCoverageModulation_None,
    /// `DkCoverageModulation_Rgb`.
    Rgb = sys::DkCoverageModulation_DkCoverageModulation_Rgb,
    /// `DkCoverageModulation_Alpha`.
    Alpha = sys::DkCoverageModulation_DkCoverageModulation_Alpha,
    /// `DkCoverageModulation_Rgba`.
    Rgba = sys::DkCoverageModulation_DkCoverageModulation_Rgba,
}

impl CoverageModulation {
    pub(crate) const fn raw(self) -> sys::DkCoverageModulation {
        self as u32
    }
}

/// A bitwise operation between source and target.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum LogicOp {
    /// `DkLogicOp_Clear`.
    Clear = sys::DkLogicOp_DkLogicOp_Clear,
    /// `DkLogicOp_And`.
    And = sys::DkLogicOp_DkLogicOp_And,
    /// `DkLogicOp_AndReverse`.
    AndReverse = sys::DkLogicOp_DkLogicOp_AndReverse,
    /// `DkLogicOp_Copy`.
    Copy = sys::DkLogicOp_DkLogicOp_Copy,
    /// `DkLogicOp_AndInverted`.
    AndInverted = sys::DkLogicOp_DkLogicOp_AndInverted,
    /// `DkLogicOp_NoOp`.
    NoOp = sys::DkLogicOp_DkLogicOp_NoOp,
    /// `DkLogicOp_Xor`.
    Xor = sys::DkLogicOp_DkLogicOp_Xor,
    /// `DkLogicOp_Or`.
    Or = sys::DkLogicOp_DkLogicOp_Or,
    /// `DkLogicOp_Nor`.
    Nor = sys::DkLogicOp_DkLogicOp_Nor,
    /// `DkLogicOp_Equivalent`.
    Equivalent = sys::DkLogicOp_DkLogicOp_Equivalent,
    /// `DkLogicOp_Invert`.
    Invert = sys::DkLogicOp_DkLogicOp_Invert,
    /// `DkLogicOp_OrReverse`.
    OrReverse = sys::DkLogicOp_DkLogicOp_OrReverse,
    /// `DkLogicOp_CopyInverted`.
    CopyInverted = sys::DkLogicOp_DkLogicOp_CopyInverted,
    /// `DkLogicOp_OrInverted`.
    OrInverted = sys::DkLogicOp_DkLogicOp_OrInverted,
    /// `DkLogicOp_Nand`.
    Nand = sys::DkLogicOp_DkLogicOp_Nand,
    /// `DkLogicOp_Set`.
    Set = sys::DkLogicOp_DkLogicOp_Set,
}

impl LogicOp {
    pub(crate) const fn raw(self) -> sys::DkLogicOp {
        self as u32
    }
}

/// How blended colors are combined.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum BlendOp {
    /// `DkBlendOp_Add`.
    Add = sys::DkBlendOp_DkBlendOp_Add,
    /// `DkBlendOp_Sub`.
    Sub = sys::DkBlendOp_DkBlendOp_Sub,
    /// `DkBlendOp_RevSub`.
    RevSub = sys::DkBlendOp_DkBlendOp_RevSub,
    /// `DkBlendOp_Min`.
    Min = sys::DkBlendOp_DkBlendOp_Min,
    /// `DkBlendOp_Max`.
    Max = sys::DkBlendOp_DkBlendOp_Max,
}

impl BlendOp {
    pub(crate) const fn raw(self) -> sys::DkBlendOp {
        self as u32
    }
}

/// What a color is multiplied by when blending.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum BlendFactor {
    /// `DkBlendFactor_Zero`.
    Zero = sys::DkBlendFactor_DkBlendFactor_Zero,
    /// `DkBlendFactor_One`.
    One = sys::DkBlendFactor_DkBlendFactor_One,
    /// `DkBlendFactor_SrcColor`.
    SrcColor = sys::DkBlendFactor_DkBlendFactor_SrcColor,
    /// `DkBlendFactor_InvSrcColor`.
    InvSrcColor = sys::DkBlendFactor_DkBlendFactor_InvSrcColor,
    /// `DkBlendFactor_SrcAlpha`.
    SrcAlpha = sys::DkBlendFactor_DkBlendFactor_SrcAlpha,
    /// `DkBlendFactor_InvSrcAlpha`.
    InvSrcAlpha = sys::DkBlendFactor_DkBlendFactor_InvSrcAlpha,
    /// `DkBlendFactor_DstAlpha`.
    DstAlpha = sys::DkBlendFactor_DkBlendFactor_DstAlpha,
    /// `DkBlendFactor_InvDstAlpha`.
    InvDstAlpha = sys::DkBlendFactor_DkBlendFactor_InvDstAlpha,
    /// `DkBlendFactor_DstColor`.
    DstColor = sys::DkBlendFactor_DkBlendFactor_DstColor,
    /// `DkBlendFactor_InvDstColor`.
    InvDstColor = sys::DkBlendFactor_DkBlendFactor_InvDstColor,
    /// `DkBlendFactor_SrcAlphaSaturate`.
    SrcAlphaSaturate = sys::DkBlendFactor_DkBlendFactor_SrcAlphaSaturate,
    /// `DkBlendFactor_Src1Color`.
    Src1Color = sys::DkBlendFactor_DkBlendFactor_Src1Color,
    /// `DkBlendFactor_InvSrc1Color`.
    InvSrc1Color = sys::DkBlendFactor_DkBlendFactor_InvSrc1Color,
    /// `DkBlendFactor_Src1Alpha`.
    Src1Alpha = sys::DkBlendFactor_DkBlendFactor_Src1Alpha,
    /// `DkBlendFactor_InvSrc1Alpha`.
    InvSrc1Alpha = sys::DkBlendFactor_DkBlendFactor_InvSrc1Alpha,
    /// `DkBlendFactor_ConstColor`.
    ConstColor = sys::DkBlendFactor_DkBlendFactor_ConstColor,
    /// `DkBlendFactor_InvConstColor`.
    InvConstColor = sys::DkBlendFactor_DkBlendFactor_InvConstColor,
    /// `DkBlendFactor_ConstAlpha`.
    ConstAlpha = sys::DkBlendFactor_DkBlendFactor_ConstAlpha,
    /// `DkBlendFactor_InvConstAlpha`.
    InvConstAlpha = sys::DkBlendFactor_DkBlendFactor_InvConstAlpha,
}

impl BlendFactor {
    pub(crate) const fn raw(self) -> sys::DkBlendFactor {
        self as u32
    }
}

/// What to do to the stencil value.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum StencilOp {
    /// `DkStencilOp_Keep`.
    Keep = sys::DkStencilOp_DkStencilOp_Keep,
    /// `DkStencilOp_Zero`.
    Zero = sys::DkStencilOp_DkStencilOp_Zero,
    /// `DkStencilOp_Replace`.
    Replace = sys::DkStencilOp_DkStencilOp_Replace,
    /// `DkStencilOp_Incr`.
    Incr = sys::DkStencilOp_DkStencilOp_Incr,
    /// `DkStencilOp_Decr`.
    Decr = sys::DkStencilOp_DkStencilOp_Decr,
    /// `DkStencilOp_Invert`.
    Invert = sys::DkStencilOp_DkStencilOp_Invert,
    /// `DkStencilOp_IncrWrap`.
    IncrWrap = sys::DkStencilOp_DkStencilOp_IncrWrap,
    /// `DkStencilOp_DecrWrap`.
    DecrWrap = sys::DkStencilOp_DkStencilOp_DecrWrap,
}

impl StencilOp {
    pub(crate) const fn raw(self) -> sys::DkStencilOp {
        self as u32
    }
}

/// A tiled cache operation.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum TiledCacheOp {
    /// `DkTiledCacheOp_Disable`.
    Disable = sys::DkTiledCacheOp_DkTiledCacheOp_Disable,
    /// `DkTiledCacheOp_Enable`.
    Enable = sys::DkTiledCacheOp_DkTiledCacheOp_Enable,
    /// `DkTiledCacheOp_Flush`.
    Flush = sys::DkTiledCacheOp_DkTiledCacheOp_Flush,
    /// `DkTiledCacheOp_FlushAlt`.
    FlushAlt = sys::DkTiledCacheOp_DkTiledCacheOp_FlushAlt,
    /// `DkTiledCacheOp_UnkDisable`.
    UnkDisable = sys::DkTiledCacheOp_DkTiledCacheOp_UnkDisable,
    /// `DkTiledCacheOp_UnkEnable`.
    UnkEnable = sys::DkTiledCacheOp_DkTiledCacheOp_UnkEnable,
}

impl TiledCacheOp {
    pub(crate) const fn raw(self) -> sys::DkTiledCacheOp {
        self as u32
    }
}

/// The size of a vertex attribute: components x bits.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum VertexAttribSize {
    /// `DkVtxAttribSize_1x32`.
    X1x32 = sys::DkVtxAttribSize_DkVtxAttribSize_1x32,
    /// `DkVtxAttribSize_2x32`.
    X2x32 = sys::DkVtxAttribSize_DkVtxAttribSize_2x32,
    /// `DkVtxAttribSize_3x32`.
    X3x32 = sys::DkVtxAttribSize_DkVtxAttribSize_3x32,
    /// `DkVtxAttribSize_4x32`.
    X4x32 = sys::DkVtxAttribSize_DkVtxAttribSize_4x32,
    /// `DkVtxAttribSize_1x16`.
    X1x16 = sys::DkVtxAttribSize_DkVtxAttribSize_1x16,
    /// `DkVtxAttribSize_2x16`.
    X2x16 = sys::DkVtxAttribSize_DkVtxAttribSize_2x16,
    /// `DkVtxAttribSize_3x16`.
    X3x16 = sys::DkVtxAttribSize_DkVtxAttribSize_3x16,
    /// `DkVtxAttribSize_4x16`.
    X4x16 = sys::DkVtxAttribSize_DkVtxAttribSize_4x16,
    /// `DkVtxAttribSize_1x8`.
    X1x8 = sys::DkVtxAttribSize_DkVtxAttribSize_1x8,
    /// `DkVtxAttribSize_2x8`.
    X2x8 = sys::DkVtxAttribSize_DkVtxAttribSize_2x8,
    /// `DkVtxAttribSize_3x8`.
    X3x8 = sys::DkVtxAttribSize_DkVtxAttribSize_3x8,
    /// `DkVtxAttribSize_4x8`.
    X4x8 = sys::DkVtxAttribSize_DkVtxAttribSize_4x8,
    /// `DkVtxAttribSize_10_10_10_2`.
    X10Y10Z10W2 = sys::DkVtxAttribSize_DkVtxAttribSize_10_10_10_2,
    /// `DkVtxAttribSize_11_11_10`.
    X11Y11Z10 = sys::DkVtxAttribSize_DkVtxAttribSize_11_11_10,
}

impl VertexAttribSize {
    pub(crate) const fn raw(self) -> sys::DkVtxAttribSize {
        self as u32
    }
}

/// The type of a vertex attribute.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum VertexAttribType {
    /// `DkVtxAttribType_None`.
    None = sys::DkVtxAttribType_DkVtxAttribType_None,
    /// `DkVtxAttribType_Snorm`.
    Snorm = sys::DkVtxAttribType_DkVtxAttribType_Snorm,
    /// `DkVtxAttribType_Unorm`.
    Unorm = sys::DkVtxAttribType_DkVtxAttribType_Unorm,
    /// `DkVtxAttribType_Sint`.
    Sint = sys::DkVtxAttribType_DkVtxAttribType_Sint,
    /// `DkVtxAttribType_Uint`.
    Uint = sys::DkVtxAttribType_DkVtxAttribType_Uint,
    /// `DkVtxAttribType_Uscaled`.
    Uscaled = sys::DkVtxAttribType_DkVtxAttribType_Uscaled,
    /// `DkVtxAttribType_Sscaled`.
    Sscaled = sys::DkVtxAttribType_DkVtxAttribType_Sscaled,
    /// `DkVtxAttribType_Float`.
    Float = sys::DkVtxAttribType_DkVtxAttribType_Float,
}

impl VertexAttribType {
    pub(crate) const fn raw(self) -> sys::DkVtxAttribType {
        self as u32
    }
}

/// The kind of shape that vertices form.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Primitive {
    /// `DkPrimitive_Points`.
    Points = sys::DkPrimitive_DkPrimitive_Points,
    /// `DkPrimitive_Lines`.
    Lines = sys::DkPrimitive_DkPrimitive_Lines,
    /// `DkPrimitive_LineLoop`.
    LineLoop = sys::DkPrimitive_DkPrimitive_LineLoop,
    /// `DkPrimitive_LineStrip`.
    LineStrip = sys::DkPrimitive_DkPrimitive_LineStrip,
    /// `DkPrimitive_Triangles`.
    Triangles = sys::DkPrimitive_DkPrimitive_Triangles,
    /// `DkPrimitive_TriangleStrip`.
    TriangleStrip = sys::DkPrimitive_DkPrimitive_TriangleStrip,
    /// `DkPrimitive_TriangleFan`.
    TriangleFan = sys::DkPrimitive_DkPrimitive_TriangleFan,
    /// `DkPrimitive_Quads`.
    Quads = sys::DkPrimitive_DkPrimitive_Quads,
    /// `DkPrimitive_QuadStrip`.
    QuadStrip = sys::DkPrimitive_DkPrimitive_QuadStrip,
    /// `DkPrimitive_Polygon`.
    Polygon = sys::DkPrimitive_DkPrimitive_Polygon,
    /// `DkPrimitive_LinesAdjacency`.
    LinesAdjacency = sys::DkPrimitive_DkPrimitive_LinesAdjacency,
    /// `DkPrimitive_LineStripAdjacency`.
    LineStripAdjacency = sys::DkPrimitive_DkPrimitive_LineStripAdjacency,
    /// `DkPrimitive_TrianglesAdjacency`.
    TrianglesAdjacency = sys::DkPrimitive_DkPrimitive_TrianglesAdjacency,
    /// `DkPrimitive_TriangleStripAdjacency`.
    TriangleStripAdjacency = sys::DkPrimitive_DkPrimitive_TriangleStripAdjacency,
    /// `DkPrimitive_Patches`.
    Patches = sys::DkPrimitive_DkPrimitive_Patches,
}

impl Primitive {
    pub(crate) const fn raw(self) -> sys::DkPrimitive {
        self as u32
    }
}

/// The size of each index.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum IndexFormat {
    /// `DkIdxFormat_Uint8`.
    Uint8 = sys::DkIdxFormat_DkIdxFormat_Uint8,
    /// `DkIdxFormat_Uint16`.
    Uint16 = sys::DkIdxFormat_DkIdxFormat_Uint16,
    /// `DkIdxFormat_Uint32`.
    Uint32 = sys::DkIdxFormat_DkIdxFormat_Uint32,
}

impl IndexFormat {
    pub(crate) const fn raw(self) -> sys::DkIdxFormat {
        self as u32
    }

    /// Returns the size of one index in bytes.
    pub const fn size(self) -> u32 {
        1 << self as u32
    }
}
