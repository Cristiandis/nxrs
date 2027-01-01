//! Safe Rust wrappers over [deko3d] 0.5.0 for Nintendo Switch homebrew.
//!
//! [deko3d]: https://github.com/devkitPro/deko3d
//!
//! The raw bindings are in the `deko3d-sys` crate. This crate wraps the main
//! deko3d objects in owned types: handles are created from configuration
//! values and destroyed in `Drop`, and functions take slices and references
//! instead of raw pointers.
//!
//! # How memory is kept safe
//!
//! Commands take a [`BufferSlice`] instead of a GPU address. Command lists
//! keep everything they use alive, and a [`Queue`] holds on to it until the
//! GPU is done. [`CmdBuf::clear`] waits if the GPU still reads the buffer.
//!
//! The GPU runs your shaders, and this crate cannot check what they do. A
//! wrong shader or descriptor can read or write any GPU memory block.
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
pub mod enums;
pub mod error;
mod flags;
pub mod image;
pub mod memory;
pub mod queue;
pub mod sampler;
pub mod shader;
pub mod state;
pub mod swapchain;

pub use cmdbuf::{BlitFlags, CmdBuf, CmdList, CopyBuffer, InvalidateFlags, StageFlags};
pub use device::{DebugFn, Device, DeviceFlags, Fence, Variable};
pub use enums::*;
pub use error::{Error, Result};
pub use image::{
    Image, ImageDescriptor, ImageFlags, ImageLayout, ImageLayoutConfig, ImageView,
    SamplerDescriptor, make_image_handle, make_sampler_handle, make_texture_handle,
};
pub use memory::{BufferSlice, MemBlock, MemBlockFlags};
pub use queue::{Queue, QueueConfig, QueueFlags};
pub use sampler::Sampler;
pub use shader::Shader;
pub use state::{
    BlendState, ColorMask, ColorState, ColorWriteState, DepthStencilState, ImageRect,
    MultisampleState, RasterizerState, SampleLocation, Scissor, VertexAttribState,
    VertexBufferState, Viewport, ViewportSwizzle,
};
pub use swapchain::Swapchain;

/// The raw bindings, for the few `unsafe` functions that take raw structs.
pub use deko3d_sys as sys;
