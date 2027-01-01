//! Local network service wrappers from `switch/services/ldn.h`.
//!
//! [`Ldn`] is an exclusive guard for the selected `ldn` service. [`Ldnm`] is
//! the monitor service guard.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::ldn::{Ldn, ServiceType};
//!
//! let ldn = Ldn::open(ServiceType::SYSTEM)?.expect("ldn already open");
//! let state = ldn.get_state()?;
//! # let _ = state;
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use core::mem;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();
static MONITOR_OPEN: Guard = Guard::new();

/// The LDN service type passed to [`Ldn::open`].
pub struct ServiceType;

impl ServiceType {
    /// The user service (`ldn:u`).
    pub const USER: sys::LdnServiceType = sys::LdnServiceType_LdnServiceType_User;
    /// The system service (`ldn:s`).
    pub const SYSTEM: sys::LdnServiceType = sys::LdnServiceType_LdnServiceType_System;
}

/// An exclusive guard for the selected `ldn` service.
pub struct Ldn {
    _private: (),
}

impl Ldn {
    /// Initializes the `ldn` service of type `service_type`.
    ///
    /// Returns `None` when another [`Ldn`] guard is already alive.
    pub fn open(service_type: sys::LdnServiceType) -> crate::Result<Option<Self>> {
        if !OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only `ldn` guard.
        let res = unsafe { sys::ldnInitialize(service_type) };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Gets the LDN state.
    pub fn get_state(&self) -> crate::Result<sys::LdnState> {
        let mut out: sys::LdnState = unsafe { mem::zeroed() };
        let res = unsafe { sys::ldnGetState(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the network info.
    pub fn get_network_info(&self) -> crate::Result<sys::LdnNetworkInfo> {
        let mut out: sys::LdnNetworkInfo = unsafe { mem::zeroed() };
        let res = unsafe { sys::ldnGetNetworkInfo(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the IPv4 address and subnet mask.
    pub fn get_ipv4_address(&self) -> crate::Result<(sys::LdnIpv4Address, sys::LdnSubnetMask)> {
        let mut addr: sys::LdnIpv4Address = unsafe { mem::zeroed() };
        let mut mask: sys::LdnSubnetMask = unsafe { mem::zeroed() };
        let res = unsafe { sys::ldnGetIpv4Address(&mut addr, &mut mask) };
        crate::result::check(res)?;
        Ok((addr, mask))
    }

    /// Gets the disconnect reason.
    pub fn get_disconnect_reason(&self) -> crate::Result<sys::LdnDisconnectReason> {
        let mut out: sys::LdnDisconnectReason = 0;
        let res = unsafe { sys::ldnGetDisconnectReason(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the security parameter.
    pub fn get_security_parameter(&self) -> crate::Result<sys::LdnSecurityParameter> {
        let mut out: sys::LdnSecurityParameter = unsafe { mem::zeroed() };
        let res = unsafe { sys::ldnGetSecurityParameter(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the network config.
    pub fn get_network_config(&self) -> crate::Result<sys::LdnNetworkConfig> {
        let mut out: sys::LdnNetworkConfig = unsafe { mem::zeroed() };
        let res = unsafe { sys::ldnGetNetworkConfig(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the network info and node history.
    pub fn get_network_info_and_history(
        &self,
        nodes: &mut [sys::LdnNodeLatestUpdate; 8],
    ) -> crate::Result<sys::LdnNetworkInfo> {
        let mut info: sys::LdnNetworkInfo = unsafe { mem::zeroed() };
        let res = unsafe { sys::ldnGetNetworkInfoAndHistory(&mut info, nodes.as_mut_ptr(), 8) };
        crate::result::check(res)?;
        Ok(info)
    }

    /// Scans for networks matching `filter`.
    ///
    /// Returns the total number of output entries.
    pub fn scan(
        &self,
        channel: i32,
        filter: &sys::LdnScanFilter,
        network_info: &mut [sys::LdnNetworkInfo],
    ) -> crate::Result<usize> {
        let count = network_info.len().min(i32::MAX as usize) as sys::s32;
        let mut total: sys::s32 = 0;
        let res = unsafe {
            sys::ldnScan(
                channel,
                filter,
                network_info.as_mut_ptr(),
                count,
                &mut total,
            )
        };
        crate::result::check(res)?;
        Ok(total.max(0) as usize)
    }

    /// Scans for networks matching `filter` without masking filter flags.
    ///
    /// Returns the total number of output entries.
    pub fn scan_private(
        &self,
        channel: i32,
        filter: &sys::LdnScanFilter,
        network_info: &mut [sys::LdnNetworkInfo],
    ) -> crate::Result<usize> {
        let count = network_info.len().min(i32::MAX as usize) as sys::s32;
        let mut total: sys::s32 = 0;
        let res = unsafe {
            sys::ldnScanPrivate(
                channel,
                filter,
                network_info.as_mut_ptr(),
                count,
                &mut total,
            )
        };
        crate::result::check(res)?;
        Ok(total.max(0) as usize)
    }

    /// Sets the wireless controller restriction.
    pub fn set_wireless_controller_restriction(
        &self,
        restriction: sys::LdnWirelessControllerRestriction,
    ) -> crate::Result<()> {
        let res = unsafe { sys::ldnSetWirelessControllerRestriction(restriction) };
        crate::result::check(res)
    }

    /// Sets the LDN protocol.
    pub fn set_protocol(&self, protocol: sys::LdnProtocol) -> crate::Result<()> {
        let res = unsafe { sys::ldnSetProtocol(protocol) };
        crate::result::check(res)
    }

    /// Opens the access point.
    pub fn open_access_point(&self) -> crate::Result<()> {
        let res = unsafe { sys::ldnOpenAccessPoint() };
        crate::result::check(res)
    }

    /// Closes the access point.
    pub fn close_access_point(&self) -> crate::Result<()> {
        let res = unsafe { sys::ldnCloseAccessPoint() };
        crate::result::check(res)
    }

    /// Creates a network with the given configs.
    pub fn create_network(
        &self,
        sec_config: &sys::LdnSecurityConfig,
        user_config: &sys::LdnUserConfig,
        network_config: &sys::LdnNetworkConfig,
    ) -> crate::Result<()> {
        let res = unsafe { sys::ldnCreateNetwork(sec_config, user_config, network_config) };
        crate::result::check(res)
    }

    /// Creates a private network with the given configs and address entries.
    pub fn create_network_private_with_addrs(
        &self,
        sec_config: &sys::LdnSecurityConfig,
        sec_param: &sys::LdnSecurityParameter,
        user_config: &sys::LdnUserConfig,
        network_config: &sys::LdnNetworkConfig,
        addrs: &[sys::LdnAddressEntry],
    ) -> crate::Result<()> {
        let count = addrs.len().min(8) as sys::s32;
        let ptr = if addrs.is_empty() {
            core::ptr::null()
        } else {
            addrs.as_ptr()
        };
        let res = unsafe {
            sys::ldnCreateNetworkPrivate(
                sec_config,
                sec_param,
                user_config,
                network_config,
                ptr,
                count,
            )
        };
        crate::result::check(res)
    }

    /// Destroys the created network.
    pub fn destroy_network(&self) -> crate::Result<()> {
        let res = unsafe { sys::ldnDestroyNetwork() };
        crate::result::check(res)
    }

    /// Rejects `addr`.
    pub fn reject(&self, addr: sys::LdnIpv4Address) -> crate::Result<()> {
        let res = unsafe { sys::ldnReject(addr) };
        crate::result::check(res)
    }

    /// Sets the advertise data.
    pub fn set_advertise_data(&self, data: &[u8]) -> crate::Result<()> {
        let ptr = if data.is_empty() {
            core::ptr::null()
        } else {
            data.as_ptr().cast()
        };
        let res = unsafe { sys::ldnSetAdvertiseData(ptr, data.len()) };
        crate::result::check(res)
    }

    /// Sets the station accept policy.
    pub fn set_station_accept_policy(&self, policy: sys::LdnAcceptPolicy) -> crate::Result<()> {
        let res = unsafe { sys::ldnSetStationAcceptPolicy(policy) };
        crate::result::check(res)
    }

    /// Adds an accept filter entry.
    pub fn add_accept_filter_entry(&self, addr: sys::LdnMacAddress) -> crate::Result<()> {
        let res = unsafe { sys::ldnAddAcceptFilterEntry(addr) };
        crate::result::check(res)
    }

    /// Clears the accept filter.
    pub fn clear_accept_filter(&self) -> crate::Result<()> {
        let res = unsafe { sys::ldnClearAcceptFilter() };
        crate::result::check(res)
    }

    /// Opens the station.
    pub fn open_station(&self) -> crate::Result<()> {
        let res = unsafe { sys::ldnOpenStation() };
        crate::result::check(res)
    }

    /// Closes the station.
    pub fn close_station(&self) -> crate::Result<()> {
        let res = unsafe { sys::ldnCloseStation() };
        crate::result::check(res)
    }

    /// Connects to a network.
    pub fn connect(
        &self,
        sec_config: &sys::LdnSecurityConfig,
        user_config: &sys::LdnUserConfig,
        version: i32,
        option: u32,
        network_info: &sys::LdnNetworkInfo,
    ) -> crate::Result<()> {
        let res =
            unsafe { sys::ldnConnect(sec_config, user_config, version, option, network_info) };
        crate::result::check(res)
    }

    /// Connects to a private network.
    pub fn connect_private(
        &self,
        sec_config: &sys::LdnSecurityConfig,
        sec_param: &sys::LdnSecurityParameter,
        user_config: &sys::LdnUserConfig,
        version: i32,
        option: u32,
        network_config: &sys::LdnNetworkConfig,
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::ldnConnectPrivate(
                sec_config,
                sec_param,
                user_config,
                version,
                option,
                network_config,
            )
        };
        crate::result::check(res)
    }

    /// Disconnects from the network.
    pub fn disconnect(&self) -> crate::Result<()> {
        let res = unsafe { sys::ldnDisconnect() };
        crate::result::check(res)
    }

    /// Sets the operation mode.
    pub fn set_operation_mode(&self, mode: sys::LdnOperationMode) -> crate::Result<()> {
        let res = unsafe { sys::ldnSetOperationMode(mode) };
        crate::result::check(res)
    }

    /// Enables action frames with `settings`.
    pub fn enable_action_frame(&self, settings: &sys::LdnActionFrameSettings) -> crate::Result<()> {
        let res = unsafe { sys::ldnEnableActionFrame(settings) };
        crate::result::check(res)
    }

    /// Disables action frames.
    pub fn disable_action_frame(&self) -> crate::Result<()> {
        let res = unsafe { sys::ldnDisableActionFrame() };
        crate::result::check(res)
    }

    /// Sends an action frame.
    pub fn send_action_frame(
        &self,
        data: &[u8],
        destination: sys::LdnMacAddress,
        bssid: sys::LdnMacAddress,
        channel: i16,
        flags: u32,
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::ldnSendActionFrame(
                data.as_ptr().cast(),
                data.len(),
                destination,
                bssid,
                channel,
                flags,
            )
        };
        crate::result::check(res)
    }

    /// Receives an action frame into `data`.
    ///
    /// Returns both addresses, the channel, the output size, and the link
    /// level.
    pub fn recv_action_frame(
        &self,
        data: &mut [u8],
        flags: u32,
    ) -> crate::Result<(sys::LdnMacAddress, sys::LdnMacAddress, i16, u32, i32)> {
        let mut addr0: sys::LdnMacAddress = unsafe { mem::zeroed() };
        let mut addr1: sys::LdnMacAddress = unsafe { mem::zeroed() };
        let mut channel: i16 = 0;
        let mut out_size: u32 = 0;
        let mut link_level: sys::s32 = 0;
        let res = unsafe {
            sys::ldnRecvActionFrame(
                data.as_mut_ptr().cast(),
                data.len(),
                &mut addr0,
                &mut addr1,
                &mut channel,
                &mut out_size,
                &mut link_level,
                flags,
            )
        };
        crate::result::check(res)?;
        Ok((addr0, addr1, channel, out_size, link_level))
    }

    /// Sets the home channel.
    pub fn set_home_channel(&self, channel: i16) -> crate::Result<()> {
        let res = unsafe { sys::ldnSetHomeChannel(channel) };
        crate::result::check(res)
    }

    /// Sets the transmit power.
    pub fn set_tx_power(&self, power: i16) -> crate::Result<()> {
        let res = unsafe { sys::ldnSetTxPower(power) };
        crate::result::check(res)
    }

    /// Resets the transmit power.
    pub fn reset_tx_power(&self) -> crate::Result<()> {
        let res = unsafe { sys::ldnResetTxPower() };
        crate::result::check(res)
    }
}

impl Drop for Ldn {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `ldn` service.
        unsafe {
            sys::ldnExit();
        }
        OPEN.release();
    }
}

/// An exclusive guard for the global `ldn:m` monitor service.
pub struct Ldnm {
    _private: (),
}

impl Ldnm {
    /// Initializes the `ldn:m` service.
    ///
    /// Returns `None` when another [`Ldnm`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !MONITOR_OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only `ldn:m` guard.
        let res = unsafe { sys::ldnmInitialize() };
        if let Err(err) = crate::result::check(res) {
            MONITOR_OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Gets the LDN state.
    pub fn get_state(&self) -> crate::Result<sys::LdnState> {
        let mut out: sys::LdnState = unsafe { mem::zeroed() };
        let res = unsafe { sys::ldnmGetState(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the network info.
    pub fn get_network_info(&self) -> crate::Result<sys::LdnNetworkInfo> {
        let mut out: sys::LdnNetworkInfo = unsafe { mem::zeroed() };
        let res = unsafe { sys::ldnmGetNetworkInfo(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the IPv4 address and subnet mask.
    pub fn get_ipv4_address(&self) -> crate::Result<(sys::LdnIpv4Address, sys::LdnSubnetMask)> {
        let mut addr: sys::LdnIpv4Address = unsafe { mem::zeroed() };
        let mut mask: sys::LdnSubnetMask = unsafe { mem::zeroed() };
        let res = unsafe { sys::ldnmGetIpv4Address(&mut addr, &mut mask) };
        crate::result::check(res)?;
        Ok((addr, mask))
    }

    /// Gets the security parameter.
    pub fn get_security_parameter(&self) -> crate::Result<sys::LdnSecurityParameter> {
        let mut out: sys::LdnSecurityParameter = unsafe { mem::zeroed() };
        let res = unsafe { sys::ldnmGetSecurityParameter(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the network config.
    pub fn get_network_config(&self) -> crate::Result<sys::LdnNetworkConfig> {
        let mut out: sys::LdnNetworkConfig = unsafe { mem::zeroed() };
        let res = unsafe { sys::ldnmGetNetworkConfig(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }
}

impl Drop for Ldnm {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `ldn:m` service.
        unsafe {
            sys::ldnmExit();
        }
        MONITOR_OPEN.release();
    }
}

impl Ldn {
    /// Gets the Service object for IClientProcessMonitor, only valid with 18.0.0+.
    ///
    /// Calls `ldnGetServiceSession_IClientProcessMonitor`.
    pub fn service_session_i_client_process_monitor(&self) -> *mut sys::Service {
        unsafe { sys::ldnGetServiceSession_IClientProcessMonitor() }
    }

    /// Gets the Service object for
    /// IUserLocalCommunicationService/ISystemLocalCommunicationService.
    ///
    /// Calls `ldnGetServiceSession_LocalCommunicationService`.
    pub fn service_session_local_communication_service(&self) -> *mut sys::Service {
        unsafe { sys::ldnGetServiceSession_LocalCommunicationService() }
    }

    /// Gets the state change event.
    ///
    /// Calls `ldnGetStateChangeEvent`.
    pub fn state_change_event(&self) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::ldnGetStateChangeEvent(&mut out_event) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out_event) })
    }
}

impl Ldnm {
    /// Gets the Service object for IMonitorService.
    ///
    /// Calls `ldnmGetServiceSession_MonitorService`.
    pub fn service_session_monitor_service(&self) -> *mut sys::Service {
        unsafe { sys::ldnmGetServiceSession_MonitorService() }
    }
}
