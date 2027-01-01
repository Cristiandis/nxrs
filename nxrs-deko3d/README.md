# nxrs-deko3d

Safe Rust wrappers over [deko3d](https://github.com/devkitPro/deko3d) for Nintendo Switch homebrew graphics.

Part of the [nxrs](https://github.com/Cristiandis/nxrs) project. Depends on [`nxrs`](https://crates.io/crates/nxrs) and [`deko3d-sys`](https://crates.io/crates/deko3d-sys).

## Usage

```rust
use nxrs_deko3d::{Device, MemBlock, MemBlockFlags, Queue, QueueFlags};

let device = Device::new()?;
let block = MemBlock::new(&device, 0x1000, MemBlockFlags::CPU_UNCACHED | MemBlockFlags::GPU_CACHED)?;
let queue = Queue::new(&device, QueueFlags::GRAPHICS)?;
```

Commands take slices of memory blocks instead of GPU addresses, and everything a
command list uses stays alive until the GPU is done with it. What a shader does is
up to the shader: the crate checks its header but not its code.

`examples/deko3d-clear` is the smallest complete program, and
`examples/deko3d-demo` draws with shaders.

## License

MIT
