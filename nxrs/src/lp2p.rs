//! Local peer to peer service wrappers from `switch/services/lp2p.h`.
//!
//! [`Lp2p`] is an exclusive guard for the global `lp2p` service. Group info
//! helper functions fill a libnx `Lp2pGroupInfo`.
//!
//! Events that the service hands out are returned as owned
//! [`Event`](crate::sync::Event) values.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::lp2p::{group_info_new, Lp2p};
//!
//! let lp2p = Lp2p::open(nxrs_sys::Lp2pServiceType_Lp2pServiceType_App)?
//!     .expect("lp2p already open");
//! let info = group_info_new();
//! let mut results = [unsafe { core::mem::zeroed() }; 4];
//! let total = lp2p.scan(&info, &mut results)?;
//! # let _ = total;
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use core::ffi::CStr;
use core::mem;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

/// Creates a group info for network creation.
pub fn group_info_new() -> sys::Lp2pGroupInfo {
    let mut info: sys::Lp2pGroupInfo = unsafe { mem::zeroed() };
    unsafe {
        sys::lp2pCreateGroupInfo(&mut info);
    }
    info
}

/// Creates a group info for scanning.
pub fn group_info_scan() -> sys::Lp2pGroupInfo {
    let mut info: sys::Lp2pGroupInfo = unsafe { mem::zeroed() };
    unsafe {
        sys::lp2pCreateGroupInfoScan(&mut info);
    }
    info
}

/// Sets the service name in a group info.
pub fn group_info_set_service_name(info: &mut sys::Lp2pGroupInfo, name: &CStr) {
    unsafe {
        sys::lp2pGroupInfoSetServiceName(info, name.as_ptr());
    }
}

/// Sets the flags in a group info.
///
/// The slice length is clamped to 63 entries.
pub fn group_info_set_flags(info: &mut sys::Lp2pGroupInfo, flags: &[i8]) {
    let count = flags.len().min(63);
    unsafe {
        sys::lp2pGroupInfoSetFlags(info, flags.as_ptr() as *mut sys::s8, count);
    }
}

/// Sets the maximum member count in a group info.
///
/// The count is clamped to 8.
pub fn group_info_set_member_count_max(info: &mut sys::Lp2pGroupInfo, count: usize) {
    info.member_count_max = count.min(8) as sys::s8;
}

/// Sets the frequency and channel in a group info.
pub fn group_info_set_frequency_channel(
    info: &mut sys::Lp2pGroupInfo,
    frequency: u16,
    channel: i16,
) {
    info.frequency = frequency;
    info.channel = channel;
}

/// Sets the stealth enabled flag in a group info.
pub fn group_info_set_stealth_enabled(info: &mut sys::Lp2pGroupInfo, flag: bool) {
    info.stealth_enabled = u8::from(flag);
}

/// Sets the preshared key in a group info.
///
/// The key length is clamped to 63 bytes.
pub fn group_info_set_preshared_key(info: &mut sys::Lp2pGroupInfo, key: &[u8]) {
    let count = key.len().min(63);
    info.preshared_key_binary_size = count as u8;
    info.preshared_key = [0; 63];
    info.preshared_key[..count].copy_from_slice(&key[..count]);
}

/// Sets the passphrase in a group info.
pub fn group_info_set_passphrase(
    info: &mut sys::Lp2pGroupInfo,
    passphrase: &CStr,
) -> crate::Result<()> {
    let res = unsafe { sys::lp2pGroupInfoSetPassphrase(info, passphrase.as_ptr()) };
    crate::result::check(res)
}

/// An exclusive guard for the global `lp2p` service.
pub struct Lp2p {
    _private: (),
}

impl Lp2p {
    /// Initializes the `lp2p` service for `service_type`.
    ///
    /// Returns `None` when another [`Lp2p`] guard is already alive.
    pub fn open(service_type: sys::Lp2pServiceType) -> crate::Result<Option<Self>> {
        if !OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only `lp2p` guard.
        let res = unsafe { sys::lp2pInitialize(service_type) };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Scans for groups that match `info`.
    ///
    /// Returns the total number of output entries.
    pub fn scan(
        &self,
        info: &sys::Lp2pGroupInfo,
        results: &mut [sys::Lp2pScanResult],
    ) -> crate::Result<usize> {
        let count = results.len().min(i32::MAX as usize) as sys::s32;
        let mut total: sys::s32 = 0;
        let res = unsafe { sys::lp2pScan(info, results.as_mut_ptr(), count, &mut total) };
        crate::result::check(res)?;
        Ok(total.max(0) as usize)
    }

    /// Creates a group from `info`.
    pub fn create_group(&self, info: &sys::Lp2pGroupInfo) -> crate::Result<()> {
        let res = unsafe { sys::lp2pCreateGroup(info) };
        crate::result::check(res)
    }

    /// Destroys the created group.
    pub fn destroy_group(&self) -> crate::Result<()> {
        let res = unsafe { sys::lp2pDestroyGroup() };
        crate::result::check(res)
    }

    /// Sets the advertise data.
    pub fn set_advertise_data(&self, data: &[u8]) -> crate::Result<()> {
        let res = unsafe { sys::lp2pSetAdvertiseData(data.as_ptr().cast(), data.len()) };
        crate::result::check(res)
    }

    /// Sends data to another group.
    #[allow(clippy::too_many_arguments)]
    pub fn send_to_other_group(
        &self,
        data: &[u8],
        addr: sys::Lp2pMacAddress,
        group_id: sys::Lp2pGroupId,
        frequency: i16,
        channel: i16,
        flags: u32,
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::lp2pSendToOtherGroup(
                data.as_ptr().cast(),
                data.len(),
                addr,
                group_id,
                frequency,
                channel,
                flags,
            )
        };
        crate::result::check(res)
    }

    /// Receives data from another group into `buffer`.
    ///
    /// Returns the address, two unknown outputs, the output size, and a
    /// third unknown output.
    pub fn recv_from_other_group(
        &self,
        buffer: &mut [u8],
        flags: u32,
    ) -> crate::Result<(sys::Lp2pMacAddress, u16, i32, u64, i32)> {
        let mut addr: sys::Lp2pMacAddress = unsafe { mem::zeroed() };
        let mut unk0: u16 = 0;
        let mut unk1: i32 = 0;
        let mut out_size: u64 = 0;
        let mut unk2: i32 = 0;
        let res = unsafe {
            sys::lp2pRecvFromOtherGroup(
                buffer.as_mut_ptr().cast(),
                buffer.len(),
                flags,
                &mut addr,
                &mut unk0,
                &mut unk1,
                &mut out_size,
                &mut unk2,
            )
        };
        crate::result::check(res)?;
        Ok((addr, unk0, unk1, out_size, unk2))
    }

    /// Adds an acceptable group id.
    pub fn add_acceptable_group_id(&self, group_id: sys::Lp2pGroupId) -> crate::Result<()> {
        let res = unsafe { sys::lp2pAddAcceptableGroupId(group_id) };
        crate::result::check(res)
    }

    /// Removes the acceptable group id.
    pub fn remove_acceptable_group_id(&self) -> crate::Result<()> {
        let res = unsafe { sys::lp2pRemoveAcceptableGroupId() };
        crate::result::check(res)
    }

    /// Gets the last network interface error.
    pub fn network_interface_last_error(&self) -> crate::Result<()> {
        let res = unsafe { sys::lp2pGetNetworkInterfaceLastError() };
        crate::result::check(res)
    }

    /// Gets the role.
    pub fn role(&self) -> crate::Result<u8> {
        let mut out: u8 = 0;
        let res = unsafe { sys::lp2pGetRole(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the advertise data into `buffer`.
    ///
    /// Returns the transfer size and original size.
    pub fn advertise_data(&self, buffer: &mut [u8]) -> crate::Result<(u16, u16)> {
        let mut transfer_size: u16 = 0;
        let mut original_size: u16 = 0;
        let res = unsafe {
            sys::lp2pGetAdvertiseData(
                buffer.as_mut_ptr().cast(),
                buffer.len(),
                &mut transfer_size,
                &mut original_size,
            )
        };
        crate::result::check(res)?;
        Ok((transfer_size, original_size))
    }

    /// Gets the advertise data with the second service command.
    ///
    /// Returns the transfer size and original size.
    pub fn advertise_data2(&self, buffer: &mut [u8]) -> crate::Result<(u16, u16)> {
        let mut transfer_size: u16 = 0;
        let mut original_size: u16 = 0;
        let res = unsafe {
            sys::lp2pGetAdvertiseData2(
                buffer.as_mut_ptr().cast(),
                buffer.len(),
                &mut transfer_size,
                &mut original_size,
            )
        };
        crate::result::check(res)?;
        Ok((transfer_size, original_size))
    }

    /// Gets the group info.
    pub fn group_info(&self) -> crate::Result<sys::Lp2pGroupInfo> {
        let mut out: sys::Lp2pGroupInfo = unsafe { mem::zeroed() };
        let res = unsafe { sys::lp2pGetGroupInfo(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Joins a group from `info`.
    pub fn join(&self, info: &sys::Lp2pGroupInfo) -> crate::Result<sys::Lp2pGroupInfo> {
        let mut out: sys::Lp2pGroupInfo = unsafe { mem::zeroed() };
        let res = unsafe { sys::lp2pJoin(&mut out, info) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the group owner.
    pub fn group_owner(&self) -> crate::Result<sys::Lp2pNodeInfo> {
        let mut out: sys::Lp2pNodeInfo = unsafe { mem::zeroed() };
        let res = unsafe { sys::lp2pGetGroupOwner(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the IP configuration.
    pub fn ip_config(&self) -> crate::Result<sys::Lp2pIpConfig> {
        let mut out: sys::Lp2pIpConfig = unsafe { mem::zeroed() };
        let res = unsafe { sys::lp2pGetIpConfig(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Leaves the group.
    pub fn leave(&self) -> crate::Result<u32> {
        let mut out: u32 = 0;
        let res = unsafe { sys::lp2pLeave(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the group members into `members`.
    ///
    /// Returns the total number of output entries.
    pub fn members(&self, members: &mut [sys::Lp2pNodeInfo]) -> crate::Result<usize> {
        let count = members.len().min(i32::MAX as usize) as sys::s32;
        let mut total: sys::s32 = 0;
        let res = unsafe { sys::lp2pGetMembers(members.as_mut_ptr(), count, &mut total) };
        crate::result::check(res)?;
        Ok(total.max(0) as usize)
    }
}

impl Drop for Lp2p {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `lp2p` service.
        unsafe {
            sys::lp2pExit();
        }
        OPEN.release();
    }
}
impl Lp2p {
    /// Attaches join event.
    ///
    /// Calls `lp2pAttachJoinEvent`.
    pub fn attach_join_event(&self) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::lp2pAttachJoinEvent(&mut out_event) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out_event) })
    }

    /// Attaches network interface state change event.
    ///
    /// Calls `lp2pAttachNetworkInterfaceStateChangeEvent`.
    pub fn attach_network_interface_state_change_event(&self) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::lp2pAttachNetworkInterfaceStateChangeEvent(&mut out_event) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out_event) })
    }

    /// Gets the Service object for INetworkService.
    ///
    /// Calls `lp2pGetServiceSession_INetworkService`.
    pub fn service_session_i_network_service(&self) -> *mut sys::Service {
        unsafe { sys::lp2pGetServiceSession_INetworkService() }
    }

    /// Gets the Service object for INetworkServiceMonitor.
    ///
    /// Calls `lp2pGetServiceSession_INetworkServiceMonitor`.
    pub fn service_session_i_network_service_monitor(&self) -> *mut sys::Service {
        unsafe { sys::lp2pGetServiceSession_INetworkServiceMonitor() }
    }
}
