#![no_std]
#![no_main]

extern crate alloc;

mod api_tour;
mod gfx;
mod shaders;

nxrs::entry!(main);

fn main() -> nxrs_deko3d::Result<()> {
    gfx::run()
}
