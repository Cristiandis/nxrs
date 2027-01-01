#![no_std]
#![no_main]

extern crate alloc;

mod demo;

nxrs::entry!(main);

fn main() -> Result<(), nxrs_gui::Error> {
    nxrs_gui::run_deko3d(&mut demo::ui(), |_ui, _event| {})
}
