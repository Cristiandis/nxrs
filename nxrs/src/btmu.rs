//! Bluetooth manager user service wrappers from `switch/services/btmu.h`.
//!
//! [`Btmu`] is an exclusive guard for the global `btmu` service.
//! Events that the service hands out are returned as owned
//! [`Event`](crate::sync::Event) values.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::btmu::Btmu;
//!
//! let btmu = Btmu::open()?.expect("btmu already open");
//! let mtu = btmu.ble_mtu(0)?;
//! # let _ = mtu;
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use core::mem;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

/// An exclusive guard for the global `btmu` service.
pub struct Btmu {
    _private: (),
}

impl Btmu {
    /// Initializes the `btmu` service.
    ///
    /// Returns `None` when another [`Btmu`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only `btmu` guard.
        let res = unsafe { sys::btmuInitialize() };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Gets a BLE scan filter parameter.
    pub fn ble_scan_filter_parameter(
        &self,
        parameter_id: u16,
    ) -> crate::Result<sys::BtdrvBleAdvertisePacketParameter> {
        let mut out: sys::BtdrvBleAdvertisePacketParameter = unsafe { mem::zeroed() };
        let res = unsafe { sys::btmuGetBleScanFilterParameter(parameter_id, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets a BLE scan filter UUID.
    pub fn ble_scan_filter_parameter2(
        &self,
        parameter_id: u16,
    ) -> crate::Result<sys::BtdrvGattAttributeUuid> {
        let mut out: sys::BtdrvGattAttributeUuid = unsafe { mem::zeroed() };
        let res = unsafe { sys::btmuGetBleScanFilterParameter2(parameter_id, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Starts a general BLE scan.
    pub fn start_ble_scan_for_general(
        &self,
        param: sys::BtdrvBleAdvertisePacketParameter,
    ) -> crate::Result<()> {
        let res = unsafe { sys::btmuStartBleScanForGeneral(param) };
        crate::result::check(res)
    }

    /// Stops a general BLE scan.
    pub fn stop_ble_scan_for_general(&self) -> crate::Result<()> {
        let res = unsafe { sys::btmuStopBleScanForGeneral() };
        crate::result::check(res)
    }

    /// Gets general BLE scan results.
    ///
    /// Returns the total number of output results.
    pub fn ble_scan_results_for_general(
        &self,
        results: &mut [sys::BtdrvBleScanResult],
    ) -> crate::Result<u8> {
        let count = results.len().min(u8::MAX as usize) as u8;
        let mut total: u8 = 0;
        let res = unsafe {
            sys::btmuGetBleScanResultsForGeneral(results.as_mut_ptr(), count, &mut total)
        };
        crate::result::check(res)?;
        Ok(total)
    }

    /// Starts a paired device BLE scan.
    pub fn start_ble_scan_for_paired(
        &self,
        param: sys::BtdrvBleAdvertisePacketParameter,
    ) -> crate::Result<()> {
        let res = unsafe { sys::btmuStartBleScanForPaired(param) };
        crate::result::check(res)
    }

    /// Stops a paired device BLE scan.
    pub fn stop_ble_scan_for_paired(&self) -> crate::Result<()> {
        let res = unsafe { sys::btmuStopBleScanForPaired() };
        crate::result::check(res)
    }

    /// Starts a smart device BLE scan for `uuid`.
    pub fn start_ble_scan_for_smart_device(
        &self,
        uuid: &sys::BtdrvGattAttributeUuid,
    ) -> crate::Result<()> {
        let res = unsafe { sys::btmuStartBleScanForSmartDevice(uuid) };
        crate::result::check(res)
    }

    /// Stops a smart device BLE scan.
    pub fn stop_ble_scan_for_smart_device(&self) -> crate::Result<()> {
        let res = unsafe { sys::btmuStopBleScanForSmartDevice() };
        crate::result::check(res)
    }

    /// Gets smart device BLE scan results.
    ///
    /// Returns the total number of output results.
    pub fn ble_scan_results_for_smart_device(
        &self,
        results: &mut [sys::BtdrvBleScanResult],
    ) -> crate::Result<u8> {
        let count = results.len().min(u8::MAX as usize) as u8;
        let mut total: u8 = 0;
        let res = unsafe {
            sys::btmuGetBleScanResultsForSmartDevice(results.as_mut_ptr(), count, &mut total)
        };
        crate::result::check(res)?;
        Ok(total)
    }

    /// Connects to a BLE device.
    pub fn ble_connect(&self, addr: sys::BtdrvAddress) -> crate::Result<()> {
        let res = unsafe { sys::btmuBleConnect(addr) };
        crate::result::check(res)
    }

    /// Disconnects a BLE connection.
    pub fn ble_disconnect(&self, connection_handle: u32) -> crate::Result<()> {
        let res = unsafe { sys::btmuBleDisconnect(connection_handle) };
        crate::result::check(res)
    }

    /// Gets BLE connection states.
    ///
    /// Returns the total number of output entries.
    pub fn ble_connection_state(
        &self,
        info: &mut [sys::BtdrvBleConnectionInfo],
    ) -> crate::Result<u8> {
        let count = info.len().min(u8::MAX as usize) as u8;
        let mut total: u8 = 0;
        let res = unsafe { sys::btmuBleGetConnectionState(info.as_mut_ptr(), count, &mut total) };
        crate::result::check(res)?;
        Ok(total)
    }

    /// Pairs a BLE device.
    pub fn ble_pair_device(
        &self,
        connection_handle: u32,
        param: sys::BtdrvBleAdvertisePacketParameter,
    ) -> crate::Result<()> {
        let res = unsafe { sys::btmuBlePairDevice(connection_handle, param) };
        crate::result::check(res)
    }

    /// Unpairs a BLE device by connection handle.
    pub fn ble_unpair_device(
        &self,
        connection_handle: u32,
        param: sys::BtdrvBleAdvertisePacketParameter,
    ) -> crate::Result<()> {
        let res = unsafe { sys::btmuBleUnPairDevice(connection_handle, param) };
        crate::result::check(res)
    }

    /// Unpairs a BLE device by address.
    pub fn ble_unpair_device2(
        &self,
        addr: sys::BtdrvAddress,
        param: sys::BtdrvBleAdvertisePacketParameter,
    ) -> crate::Result<()> {
        let res = unsafe { sys::btmuBleUnPairDevice2(addr, param) };
        crate::result::check(res)
    }

    /// Gets paired BLE device addresses.
    ///
    /// Returns the total number of output addresses.
    pub fn ble_paired_devices(
        &self,
        param: sys::BtdrvBleAdvertisePacketParameter,
        addrs: &mut [sys::BtdrvAddress],
    ) -> crate::Result<u8> {
        let count = addrs.len().min(u8::MAX as usize) as u8;
        let mut total: u8 = 0;
        let res =
            unsafe { sys::btmuBleGetPairedDevices(param, addrs.as_mut_ptr(), count, &mut total) };
        crate::result::check(res)?;
        Ok(total)
    }

    /// Gets GATT services for a connection.
    ///
    /// Returns the total number of output services.
    pub fn gatt_services(
        &self,
        connection_handle: u32,
        services: &mut [sys::BtmGattService],
    ) -> crate::Result<u8> {
        let count = services.len().min(u8::MAX as usize) as u8;
        let mut total: u8 = 0;
        let res = unsafe {
            sys::btmuGetGattServices(connection_handle, services.as_mut_ptr(), count, &mut total)
        };
        crate::result::check(res)?;
        Ok(total)
    }

    /// Gets a GATT service by UUID.
    ///
    /// Returns the service and the output flag.
    pub fn gatt_service(
        &self,
        connection_handle: u32,
        uuid: &sys::BtdrvGattAttributeUuid,
    ) -> crate::Result<(sys::BtmGattService, bool)> {
        let mut service: sys::BtmGattService = unsafe { mem::zeroed() };
        let mut flag = false;
        let res =
            unsafe { sys::btmuGetGattService(connection_handle, uuid, &mut service, &mut flag) };
        crate::result::check(res)?;
        Ok((service, flag))
    }

    /// Gets included GATT services.
    ///
    /// Returns the output count.
    pub fn gatt_included_services(
        &self,
        connection_handle: u32,
        service_handle: u16,
        services: &mut [sys::BtmGattService],
    ) -> crate::Result<u8> {
        let count = services.len().min(u8::MAX as usize) as u8;
        let mut out: u8 = 0;
        let res = unsafe {
            sys::btmuGetGattIncludedServices(
                connection_handle,
                service_handle,
                services.as_mut_ptr(),
                count,
                &mut out,
            )
        };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the GATT service that owns an attribute.
    ///
    /// Returns the service and the output flag.
    pub fn belonging_gatt_service(
        &self,
        connection_handle: u32,
        attribute_handle: u16,
    ) -> crate::Result<(sys::BtmGattService, bool)> {
        let mut service: sys::BtmGattService = unsafe { mem::zeroed() };
        let mut flag = false;
        let res = unsafe {
            sys::btmuGetBelongingGattService(
                connection_handle,
                attribute_handle,
                &mut service,
                &mut flag,
            )
        };
        crate::result::check(res)?;
        Ok((service, flag))
    }

    /// Gets GATT characteristics for a service.
    ///
    /// Returns the total number of output characteristics.
    pub fn gatt_characteristics(
        &self,
        connection_handle: u32,
        service_handle: u16,
        characteristics: &mut [sys::BtmGattCharacteristic],
    ) -> crate::Result<u8> {
        let count = characteristics.len().min(u8::MAX as usize) as u8;
        let mut total: u8 = 0;
        let res = unsafe {
            sys::btmuGetGattCharacteristics(
                connection_handle,
                service_handle,
                characteristics.as_mut_ptr(),
                count,
                &mut total,
            )
        };
        crate::result::check(res)?;
        Ok(total)
    }

    /// Gets GATT descriptors for a characteristic.
    ///
    /// Returns the total number of output descriptors.
    pub fn gatt_descriptors(
        &self,
        connection_handle: u32,
        char_handle: u16,
        descriptors: &mut [sys::BtmGattDescriptor],
    ) -> crate::Result<u8> {
        let count = descriptors.len().min(u8::MAX as usize) as u8;
        let mut total: u8 = 0;
        let res = unsafe {
            sys::btmuGetGattDescriptors(
                connection_handle,
                char_handle,
                descriptors.as_mut_ptr(),
                count,
                &mut total,
            )
        };
        crate::result::check(res)?;
        Ok(total)
    }

    /// Configures the BLE MTU for a connection.
    pub fn configure_ble_mtu(&self, connection_handle: u32, mtu: u16) -> crate::Result<()> {
        let res = unsafe { sys::btmuConfigureBleMtu(connection_handle, mtu) };
        crate::result::check(res)
    }

    /// Gets the BLE MTU for a connection.
    pub fn ble_mtu(&self, connection_handle: u32) -> crate::Result<u16> {
        let mut out: u16 = 0;
        let res = unsafe { sys::btmuGetBleMtu(connection_handle, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Registers a BLE GATT data path.
    pub fn register_ble_gatt_data_path(&self, path: &sys::BtmBleDataPath) -> crate::Result<()> {
        let res = unsafe { sys::btmuRegisterBleGattDataPath(path) };
        crate::result::check(res)
    }

    /// Unregisters a BLE GATT data path.
    pub fn unregister_ble_gatt_data_path(&self, path: &sys::BtmBleDataPath) -> crate::Result<()> {
        let res = unsafe { sys::btmuUnregisterBleGattDataPath(path) };
        crate::result::check(res)
    }
}

impl Drop for Btmu {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `btmu` service.
        unsafe {
            sys::btmuExit();
        }
        OPEN.release();
    }
}

/// Gets the Service object for the actual btm:u service session. This object must be closed
/// by the user once finished using cmds with this.
///
/// Calls `btmuGetServiceSession`.
pub fn open_service_session() -> crate::Result<sys::Service> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut raw: sys::Service = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::btmuGetServiceSession(&mut raw) };
    crate::result::check(res)?;
    Ok(raw)
}

impl Btmu {
    /// Acquires the ble connection event.
    ///
    /// Calls `btmuAcquireBleConnectionEvent`.
    pub fn acquire_ble_connection_event(&self) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::btmuAcquireBleConnectionEvent(&mut out_event) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out_event) })
    }

    /// Acquires the ble mtu config event.
    ///
    /// Calls `btmuAcquireBleMtuConfigEvent`.
    pub fn acquire_ble_mtu_config_event(&self) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::btmuAcquireBleMtuConfigEvent(&mut out_event) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out_event) })
    }

    /// Acquires the ble pairing event.
    ///
    /// Calls `btmuAcquireBlePairingEvent`.
    pub fn acquire_ble_pairing_event(&self) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::btmuAcquireBlePairingEvent(&mut out_event) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out_event) })
    }

    /// Acquires the ble scan event.
    ///
    /// Calls `btmuAcquireBleScanEvent`.
    pub fn acquire_ble_scan_event(&self) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::btmuAcquireBleScanEvent(&mut out_event) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out_event) })
    }

    /// Acquires the ble service discovery event.
    ///
    /// Calls `btmuAcquireBleServiceDiscoveryEvent`.
    pub fn acquire_ble_service_discovery_event(&self) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::btmuAcquireBleServiceDiscoveryEvent(&mut out_event) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out_event) })
    }

    /// Gets the Service object for IBtmUserCore.
    ///
    /// Calls `btmuGetServiceSession_IBtmUserCore`.
    pub fn service_session_i_btm_user_core(&self) -> *mut sys::Service {
        unsafe { sys::btmuGetServiceSession_IBtmUserCore() }
    }
}
