//! Album applet launchers from `switch/applets/album_la.h`.
//!
//! These functions launch the album applet. They need a foreground applet
//! environment, so they can fail with a libnx error.

use nxrs_sys as sys;

/// Launches the album applet on the album files screen.
pub fn show_album_files() -> crate::Result<()> {
    let res = unsafe { sys::albumLaShowAlbumFiles() };
    crate::result::check(res)
}

/// Launches the album applet on the all album files screen.
pub fn show_all_album_files() -> crate::Result<()> {
    let res = unsafe { sys::albumLaShowAllAlbumFiles() };
    crate::result::check(res)
}

/// Launches the album applet on the all album files screen for the home menu.
pub fn show_all_album_files_for_home_menu() -> crate::Result<()> {
    let res = unsafe { sys::albumLaShowAllAlbumFilesForHomeMenu() };
    crate::result::check(res)
}
