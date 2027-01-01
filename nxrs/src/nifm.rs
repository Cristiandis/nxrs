//! Network interface manager wrapper from `switch/services/nifm.h`.
//!
//! libnx keeps one global NIFM session. [`Nifm`] is an exclusive guard for
//! that session: it initializes NIFM on creation and exits NIFM in `Drop`.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::nifm::{Nifm, ServiceType};
//!
//! if let Some(net) = Nifm::open(ServiceType::User)? {
//!     let enabled = net.is_wireless_communication_enabled()?;
//! #   let _ = enabled;
//! }
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use core::marker::PhantomData;
use core::mem;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

/// The NIFM service type to initialize.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ServiceType {
    /// Initializes `nifm:u`.
    User,
    /// Initializes `nifm:s`.
    System,
    /// Initializes `nifm:a`.
    Admin,
}

/// The type of Internet connection.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ConnectionType {
    /// Wi-Fi is used.
    Wifi,
    /// Ethernet is used.
    Ethernet,
    /// A value not known to this wrapper.
    Other(u32),
}

/// The Internet connection status.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ConnectionStatus {
    /// One of the connecting states.
    Connecting(u32),
    /// Internet is connected.
    Connected,
    /// A value not known to this wrapper.
    Other(u32),
}

/// An exclusive guard for the global NIFM session.
pub struct Nifm {
    _private: (),
}

impl Nifm {
    /// Initializes NIFM and returns a guard.
    ///
    /// Returns `None` when another [`Nifm`] guard is already alive.
    pub fn open(service_type: ServiceType) -> crate::Result<Option<Self>> {
        if !OPEN.acquire() {
            return Ok(None);
        }
        let raw_type = match service_type {
            ServiceType::User => sys::NifmServiceType_NifmServiceType_User,
            ServiceType::System => sys::NifmServiceType_NifmServiceType_System,
            ServiceType::Admin => sys::NifmServiceType_NifmServiceType_Admin,
        };
        // SAFETY: this process holds the only NIFM guard and NIFM is closed.
        let res = unsafe { sys::nifmInitialize(raw_type) };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Returns the current IPv4 address as a raw integer.
    pub fn current_ip_address(&self) -> crate::Result<u32> {
        let mut out = 0;
        let res = unsafe { sys::nifmGetCurrentIpAddress(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns the current IPv4 address, subnet mask, gateway, primary DNS
    /// server, and secondary DNS server.
    pub fn current_ip_config_info(&self) -> crate::Result<(u32, u32, u32, u32, u32)> {
        let mut addr = 0;
        let mut mask = 0;
        let mut gateway = 0;
        let mut dns1 = 0;
        let mut dns2 = 0;
        // SAFETY: all five output pointers are writable and libnx fills them
        // on success.
        let res = unsafe {
            sys::nifmGetCurrentIpConfigInfo(
                &mut addr,
                &mut mask,
                &mut gateway,
                &mut dns1,
                &mut dns2,
            )
        };
        crate::result::check(res)?;
        Ok((addr, mask, gateway, dns1, dns2))
    }

    /// Enables or disables wireless communication.
    pub fn set_wireless_communication_enabled(&self, enabled: bool) -> crate::Result<()> {
        let res = unsafe { sys::nifmSetWirelessCommunicationEnabled(enabled) };
        crate::result::check(res)
    }

    /// Returns the current NIFM client id.
    pub fn client_id(&self) -> sys::NifmClientId {
        unsafe { sys::nifmGetClientId() }
    }

    /// Returns `true` when any Internet request is accepted for `id`.
    pub fn is_any_internet_request_accepted(&self, id: sys::NifmClientId) -> bool {
        unsafe { sys::nifmIsAnyInternetRequestAccepted(id) }
    }

    /// Returns `true` when wireless communication is enabled.
    pub fn is_wireless_communication_enabled(&self) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::nifmIsWirelessCommunicationEnabled(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns `true` when Ethernet communication is enabled.
    pub fn is_ethernet_communication_enabled(&self) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::nifmIsEthernetCommunicationEnabled(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns the Internet connection type, Wi-Fi strength, and status.
    ///
    /// Calls `nifmGetInternetConnectionStatus`. Wi-Fi strength is in
    /// bars from 0 to 3.
    pub fn internet_connection_status(
        &self,
    ) -> crate::Result<(ConnectionType, u32, ConnectionStatus)> {
        let mut raw_type: sys::NifmInternetConnectionType = 0;
        let mut strength = 0;
        let mut raw_status: sys::NifmInternetConnectionStatus = 0;
        // SAFETY: all three output pointers are writable and libnx fills
        // them on success.
        let res = unsafe {
            sys::nifmGetInternetConnectionStatus(&mut raw_type, &mut strength, &mut raw_status)
        };
        crate::result::check(res)?;
        let conn_type = match raw_type {
            sys::NifmInternetConnectionType_NifmInternetConnectionType_WiFi => ConnectionType::Wifi,
            sys::NifmInternetConnectionType_NifmInternetConnectionType_Ethernet => {
                ConnectionType::Ethernet
            }
            other => ConnectionType::Other(other),
        };
        let status = match raw_status {
            sys::NifmInternetConnectionStatus_NifmInternetConnectionStatus_Connected => {
                ConnectionStatus::Connected
            }
            sys::NifmInternetConnectionStatus_NifmInternetConnectionStatus_ConnectingUnknown1
            | sys::NifmInternetConnectionStatus_NifmInternetConnectionStatus_ConnectingUnknown2
            | sys::NifmInternetConnectionStatus_NifmInternetConnectionStatus_ConnectingUnknown3
            | sys::NifmInternetConnectionStatus_NifmInternetConnectionStatus_ConnectingUnknown4 => {
                ConnectionStatus::Connecting(raw_status)
            }
            other => ConnectionStatus::Other(other),
        };
        Ok((conn_type, strength, status))
    }

    /// Returns `true` when any foreground request is accepted.
    pub fn is_any_foreground_request_accepted(&self) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::nifmIsAnyForegroundRequestAccepted(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Puts the network interface to sleep.
    pub fn put_to_sleep(&self) -> crate::Result<()> {
        let res = unsafe { sys::nifmPutToSleep() };
        crate::result::check(res)
    }

    /// Wakes the network interface.
    pub fn wake_up(&self) -> crate::Result<()> {
        let res = unsafe { sys::nifmWakeUp() };
        crate::result::check(res)
    }

    /// Sets the WOWL delayed wake time.
    ///
    /// Calls `nifmSetWowlDelayedWakeTime`. It needs the System or Admin
    /// service type on firmware 9.0.0 and later.
    pub fn set_wowl_delayed_wake_time(&self, time: i32) -> crate::Result<()> {
        let res = unsafe { sys::nifmSetWowlDelayedWakeTime(time as sys::s32) };
        crate::result::check(res)
    }

    /// Returns the current network profile.
    pub fn current_network_profile(&self) -> crate::Result<sys::NifmNetworkProfileData> {
        let mut profile: sys::NifmNetworkProfileData = unsafe { mem::zeroed() };
        let res = unsafe { sys::nifmGetCurrentNetworkProfile(&mut profile) };
        crate::result::check(res)?;
        Ok(profile)
    }

    /// Returns the network profile with `uuid`.
    pub fn network_profile(&self, uuid: &[u8; 16]) -> crate::Result<sys::NifmNetworkProfileData> {
        let mut id: sys::Uuid = unsafe { mem::zeroed() };
        id.uuid = *uuid;
        let mut profile: sys::NifmNetworkProfileData = unsafe { mem::zeroed() };
        let res = unsafe { sys::nifmGetNetworkProfile(id, &mut profile) };
        crate::result::check(res)?;
        Ok(profile)
    }

    /// Sets a network profile and returns its new UUID.
    ///
    /// Calls `nifmSetNetworkProfile`. It needs the Admin service type.
    pub fn set_network_profile(
        &self,
        profile: &sys::NifmNetworkProfileData,
    ) -> crate::Result<[u8; 16]> {
        let mut uuid: sys::Uuid = unsafe { mem::zeroed() };
        let res = unsafe { sys::nifmSetNetworkProfile(profile, &mut uuid) };
        crate::result::check(res)?;
        Ok(uuid.uuid)
    }

    /// Creates a request bound to this NIFM guard.
    ///
    /// Calls `nifmCreateRequest`. The returned request closes itself in
    /// `Drop` with `nifmRequestClose`.
    pub fn create_request(&self, autoclear: bool) -> crate::Result<NifmRequest<'_>> {
        let mut raw: sys::NifmRequest = unsafe { mem::zeroed() };
        let res = unsafe { sys::nifmCreateRequest(&mut raw, autoclear) };
        crate::result::check(res)?;
        Ok(NifmRequest {
            raw,
            _guard: PhantomData,
        })
    }
}

/// A network request created from a [`Nifm`] guard.
///
/// `Drop` closes the request with `nifmRequestClose`.
pub struct NifmRequest<'a> {
    raw: sys::NifmRequest,
    _guard: PhantomData<&'a Nifm>,
}

impl NifmRequest<'_> {
    /// Returns the current request state.
    pub fn state(&mut self) -> crate::Result<sys::NifmRequestState> {
        let mut out: sys::NifmRequestState = 0;
        let res = unsafe { sys::nifmGetRequestState(&mut self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns the request result as a Rust result.
    ///
    /// Calls `nifmGetResult` and converts its libnx result code.
    pub fn result(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::nifmGetResult(&mut self.raw) };
        crate::result::check(res)
    }

    /// Cancels the request.
    pub fn cancel(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::nifmRequestCancel(&mut self.raw) };
        crate::result::check(res)
    }

    /// Submits the request.
    pub fn submit(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::nifmRequestSubmit(&mut self.raw) };
        crate::result::check(res)
    }

    /// Submits the request and waits for it to finish.
    pub fn submit_and_wait(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::nifmRequestSubmitAndWait(&mut self.raw) };
        crate::result::check(res)
    }

    /// Sets whether the request is kept during sleep.
    pub fn set_kept_in_sleep(&mut self, flag: bool) -> crate::Result<()> {
        let res = unsafe { sys::nifmRequestSetKeptInSleep(&mut self.raw, flag) };
        crate::result::check(res)
    }
}

impl Drop for NifmRequest<'_> {
    fn drop(&mut self) {
        // SAFETY: this value owns the open request.
        unsafe {
            sys::nifmRequestClose(&mut self.raw);
        }
    }
}

impl Drop for Nifm {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open NIFM session.
        unsafe {
            sys::nifmExit();
        }
        OPEN.release();
    }
}
impl NifmRequest<'_> {
    /// Registers a socket descriptor with this request.
    ///
    /// Calls `socketNifmRequestRegisterSocketDescriptor`. Returns 0 on
    /// success and -1 on error.
    pub fn register_socket_descriptor(&mut self, sockfd: i32) -> i32 {
        unsafe { sys::socketNifmRequestRegisterSocketDescriptor(&mut self.raw, sockfd) }
    }

    /// Unregisters a socket descriptor from this request.
    ///
    /// Calls `socketNifmRequestUnregisterSocketDescriptor`. Returns 0 on
    /// success and -1 on error.
    pub fn unregister_socket_descriptor(&mut self, sockfd: i32) -> i32 {
        unsafe { sys::socketNifmRequestUnregisterSocketDescriptor(&mut self.raw, sockfd) }
    }

    /// Launches the applet that handles the network request result.
    pub fn handle_network_request_result(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::nifmLaHandleNetworkRequestResult(&mut self.raw) };
        crate::result::check(res)
    }
}

impl Nifm {
    /// Gets the Service object for IGeneralService.
    ///
    /// Calls `nifmGetServiceSession_GeneralService`.
    pub fn service_session_general_service(&self) -> *mut sys::Service {
        unsafe { sys::nifmGetServiceSession_GeneralService() }
    }

    /// Gets the Service object for the actual nifm:* service session.
    ///
    /// Calls `nifmGetServiceSession_StaticService`.
    pub fn service_session_static_service(&self) -> *mut sys::Service {
        unsafe { sys::nifmGetServiceSession_StaticService() }
    }
}

impl NifmRequest<'_> {
    /// Writes the input data for the network connect applet to `buffer`.
    ///
    /// Calls `nifmRequestGetAppletInfo`.
    pub fn applet_info(
        &mut self,
        theme_color: u32,
        buffer: &mut [u8],
    ) -> crate::Result<RequestAppletInfo> {
        let (mut applet_id, mut mode, mut size) = (0u32, 0u32, 0u32);
        // SAFETY: the outputs are writable and `buffer` is writable for its
        // length.
        let res = unsafe {
            sys::nifmRequestGetAppletInfo(
                &mut self.raw,
                theme_color,
                buffer.as_mut_ptr().cast(),
                buffer.len(),
                &mut applet_id,
                &mut mode,
                &mut size,
            )
        };
        crate::result::check(res)?;
        Ok(RequestAppletInfo {
            applet_id,
            mode,
            size: size as usize,
        })
    }
}

/// How to launch the applet that [`NifmRequest::applet_info`] describes.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct RequestAppletInfo {
    /// The library applet to launch.
    pub applet_id: sys::AppletId,
    /// The mode to launch it in.
    pub mode: sys::LibAppletMode,
    /// How many bytes of the buffer are the applet's input.
    pub size: usize,
}
