//! Embedded triangle shaders and helper to load them into deko3d code memory.

use nxrs_deko3d::{Error, MemBlock, MemBlockFlags};

pub(crate) const VERTEX: &[u8] = include_bytes!("../shaders/triangle_vsh.dksh");
pub(crate) const FRAGMENT: &[u8] = include_bytes!("../shaders/color_fsh.dksh");

const CODE_MEM_SIZE: u32 = 64 * 1024;
const ALIGN: u32 = 0x100;

pub(crate) fn align_up(value: u32, align: u32) -> u32 {
    (value + align - 1) & !(align - 1)
}

pub(crate) fn load_code_mem(
    device: &nxrs_deko3d::Device,
) -> Result<(MemBlock, u32, u32), Error> {
    let flags = MemBlockFlags::CPU_UNCACHED | MemBlockFlags::GPU_CACHED | MemBlockFlags::CODE;
    let mut mem = MemBlock::new(device, CODE_MEM_SIZE, flags)?;
    let vertex_offset = 0u32;
    let fragment_offset = align_up(VERTEX.len() as u32, ALIGN);
    let used = fragment_offset + FRAGMENT.len() as u32;
    let bytes = mem.cpu_slice().ok_or(Error::CreationFailed)?;
    bytes[vertex_offset as usize..vertex_offset as usize + VERTEX.len()].copy_from_slice(VERTEX);
    bytes[fragment_offset as usize..fragment_offset as usize + FRAGMENT.len()]
        .copy_from_slice(FRAGMENT);
    mem.flush_cpu_cache(0, align_up(used, ALIGN))?;
    Ok((mem, vertex_offset, fragment_offset))
}
