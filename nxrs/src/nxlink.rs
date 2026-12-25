//! nxlink host connection helpers from `switch/runtime/nxlink.h`.
//!
//! The host address is set by the nxlink loader before `main` runs. These
//! helpers open a TCP connection to that host and can redirect standard
//! output to it.

use nxrs_sys as sys;

/// Connects to the nxlink host and returns the socket descriptor, or a
/// negative value on failure.
///
/// Calls `nxlinkConnectToHost`. When `redir_stdout` is `true`, standard
/// output is redirected to the socket. Close the returned descriptor when you
/// are done.
pub fn connect_to_host(redir_stdout: bool, redir_stderr: bool) -> i32 {
    unsafe { sys::nxlinkConnectToHost(redir_stdout, redir_stderr) }
}

/// Connects to the nxlink host and redirects standard output and standard
/// error.
///
/// Calls libnx's `nxlinkStdio`. Returns the
/// socket descriptor, or a negative value on failure.
pub fn stdio() -> i32 {
    unsafe { sys::nxrs_inline_nxlinkStdio() }
}

/// Connects to the nxlink host for debug output and redirects standard error.
///
/// Calls libnx's `nxlinkStdioForDebug`. Returns
/// the socket descriptor, or a negative value on failure.
pub fn stdio_for_debug() -> i32 {
    unsafe { sys::nxrs_inline_nxlinkStdioForDebug() }
}
