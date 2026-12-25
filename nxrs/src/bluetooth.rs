//! Bluetooth service wrapper from `switch/services/bt.h`.
//!
//! [`Bluetooth`] is an exclusive guard for the global `bt` service. It
//! initializes the service on creation and exits it in `Drop`.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::bluetooth::Bluetooth;
//!
//! let bluetooth = Bluetooth::open()?.expect("bluetooth already open");
//! # drop(bluetooth);
//! # Ok::<(), nxrs::Error>(())
//! ```

use core::mem;
use crate::guard::Guard;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();
static BTM_OPEN: Guard = Guard::new();

/// An exclusive guard for the global Bluetooth service.
pub struct Bluetooth {
    _private: (),
}

impl Bluetooth {
    /// Initializes Bluetooth and returns a guard.
    ///
    /// Returns `None` when another [`Bluetooth`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !OPEN.acquire()
        {
            return Ok(None);
        }
        // SAFETY: this process holds the only Bluetooth guard.
        let res = unsafe { sys::btInitialize() };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }
}

impl Bluetooth {
    /// Returns the raw `bt` service session.
    pub fn service_session() -> *mut sys::Service {
        unsafe { sys::btGetServiceSession() }
    }

    /// Reads BLE event information into `buffer`.
    ///
    /// Returns the event type reported by libnx.
    pub fn le_event_info(
        &self,
        buffer: &mut [u8],
        type_: &mut sys::BtdrvBleEventType,
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::btGetLeEventInfo(buffer.as_mut_ptr().cast(), buffer.len(), type_)
        };
        crate::result::check(res)
    }

    /// Deregisters a BLE notification.
    pub fn le_client_deregister_notification(
        &self,
        connection_handle: u32,
        is_primary: bool,
        serv_id: &sys::BtdrvGattId,
        char_id: &sys::BtdrvGattId,
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::btLeClientDeregisterNotification(
                connection_handle,
                is_primary,
                serv_id,
                char_id,
            )
        };
        crate::result::check(res)
    }

    /// Reads a BLE characteristic.
    pub fn le_client_read_characteristic(
        &self,
        connection_handle: u32,
        is_primary: bool,
        serv_id: &sys::BtdrvGattId,
        char_id: &sys::BtdrvGattId,
        auth_req: u8,
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::btLeClientReadCharacteristic(
                connection_handle,
                is_primary,
                serv_id,
                char_id,
                auth_req,
            )
        };
        crate::result::check(res)
    }

    /// Reads a BLE descriptor.
    pub fn le_client_read_descriptor(
        &self,
        connection_handle: u32,
        is_primary: bool,
        serv_id: &sys::BtdrvGattId,
        char_id: &sys::BtdrvGattId,
        desc_id: &sys::BtdrvGattId,
        auth_req: u8,
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::btLeClientReadDescriptor(
                connection_handle,
                is_primary,
                serv_id,
                char_id,
                desc_id,
                auth_req,
            )
        };
        crate::result::check(res)
    }

    /// Registers a BLE notification.
    pub fn le_client_register_notification(
        &self,
        connection_handle: u32,
        is_primary: bool,
        serv_id: &sys::BtdrvGattId,
        char_id: &sys::BtdrvGattId,
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::btLeClientRegisterNotification(
                connection_handle,
                is_primary,
                serv_id,
                char_id,
            )
        };
        crate::result::check(res)
    }

    /// Writes a BLE characteristic.
    pub fn le_client_write_characteristic(
        &self,
        connection_handle: u32,
        is_primary: bool,
        serv_id: &sys::BtdrvGattId,
        char_id: &sys::BtdrvGattId,
        buffer: &[u8],
        auth_req: u8,
        with_response: bool,
    ) -> crate::Result<()> {
        // valid.
        let res = unsafe {
            sys::btLeClientWriteCharacteristic(
                connection_handle,
                is_primary,
                serv_id,
                char_id,
                buffer.as_ptr().cast(),
                buffer.len(),
                auth_req,
                with_response,
            )
        };
        crate::result::check(res)
    }

    /// Writes a BLE descriptor.
    pub fn le_client_write_descriptor(
        &self,
        connection_handle: u32,
        is_primary: bool,
        serv_id: &sys::BtdrvGattId,
        char_id: &sys::BtdrvGattId,
        desc_id: &sys::BtdrvGattId,
        buffer: &[u8],
        auth_req: u8,
    ) -> crate::Result<()> {
        // valid.
        let res = unsafe {
            sys::btLeClientWriteDescriptor(
                connection_handle,
                is_primary,
                serv_id,
                char_id,
                desc_id,
                buffer.as_ptr().cast(),
                buffer.len(),
                auth_req,
            )
        };
        crate::result::check(res)
    }

    /// Sends a BLE indication.
    pub fn le_send_indication(
        &self,
        server_if: u8,
        serv_uuid: &sys::BtdrvGattAttributeUuid,
        char_uuid: &sys::BtdrvGattAttributeUuid,
        buffer: &[u8],
        noconfirm: bool,
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::btLeSendIndication(
                server_if,
                serv_uuid,
                char_uuid,
                buffer.as_ptr().cast(),
                buffer.len(),
                noconfirm,
            )
        };
        crate::result::check(res)
    }

    /// Sets the BLE response.
    pub fn set_le_response(
        &self,
        server_if: u8,
        serv_uuid: &sys::BtdrvGattAttributeUuid,
        char_uuid: &sys::BtdrvGattAttributeUuid,
        buffer: &[u8],
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::btSetLeResponse(
                server_if,
                serv_uuid,
                char_uuid,
                buffer.as_ptr().cast(),
                buffer.len(),
            )
        };
        crate::result::check(res)
    }
}

impl Drop for Bluetooth {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open Bluetooth service.
        unsafe {
            sys::btExit();
        }
        OPEN.release();
    }
}

/// An exclusive guard for the Bluetooth device manager service (`btm`).
pub struct Btm {
    _private: (),
}

impl Btm {
    /// Initializes `btm` and returns a guard.
    ///
    /// Returns `None` when another [`Btm`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !BTM_OPEN.acquire()
        {
            return Ok(None);
        }
        // SAFETY: this process holds the only BTM guard.
        let res = unsafe { sys::btmInitialize() };
        if let Err(err) = crate::result::check(res) {
            BTM_OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }
}

impl Drop for Btm {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open BTM service.
        unsafe {
            sys::btmExit();
        }
        BTM_OPEN.release();
    }
}

impl Btm {
    /// Returns the BTM state.
    pub fn state(&self) -> crate::Result<sys::BtmState> {
        let mut out: sys::BtmState = 0;
        let res = unsafe { sys::btmGetState(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns the host device property.
    pub fn host_device_property(&self) -> crate::Result<sys::BtmHostDeviceProperty> {
        let mut out: sys::BtmHostDeviceProperty = unsafe { mem::zeroed() };
        let res = unsafe { sys::btmGetHostDeviceProperty(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns the legacy device condition structure.
    ///
    /// Calls `btmLegacyGetDeviceCondition` for firmware before 13.0.0.
    pub fn legacy_device_condition(&self) -> crate::Result<sys::BtmDeviceCondition> {
        let mut out: sys::BtmDeviceCondition = unsafe { mem::zeroed() };
        let res = unsafe { sys::btmLegacyGetDeviceCondition(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns connected devices matching `profile` into `out`.
    ///
    /// Calls `btmGetDeviceCondition` for firmware 13.0.0 and later.
    /// Returns the total entry count reported by libnx.
    pub fn device_condition(
        &self,
        profile: sys::BtmProfile,
        out: &mut [sys::BtmConnectedDeviceV13],
    ) -> crate::Result<usize> {
        let mut total: sys::s32 = 0;
        let res = unsafe {
            sys::btmGetDeviceCondition(profile, out.as_mut_ptr(), out.len(), &mut total)
        };
        crate::result::check(res)?;
        Ok(total.max(0) as usize)
    }

    /// Enables or disables burst mode for `addr`.
    pub fn set_burst_mode(&self, addr: sys::BtdrvAddress, flag: bool) -> crate::Result<()> {
        let res = unsafe { sys::btmSetBurstMode(addr, flag) };
        crate::result::check(res)
    }

    /// Sets the device slot mode list.
    pub fn set_slot_mode(&self, list: &sys::BtmDeviceSlotModeList) -> crate::Result<()> {
        let res = unsafe { sys::btmSetSlotMode(list) };
        crate::result::check(res)
    }

    /// Sets the Bluetooth mode.
    ///
    /// Calls `btmSetBluetoothMode`. It is only available before 9.0.0.
    pub fn set_bluetooth_mode(&self, mode: sys::BtmBluetoothMode) -> crate::Result<()> {
        let res = unsafe { sys::btmSetBluetoothMode(mode) };
        crate::result::check(res)
    }

    /// Sets the WLAN mode.
    pub fn set_wlan_mode(&self, mode: sys::BtmWlanMode) -> crate::Result<()> {
        let res = unsafe { sys::btmSetWlanMode(mode) };
        crate::result::check(res)
    }

    /// Returns the legacy device info list.
    ///
    /// Calls `btmLegacyGetDeviceInfo` for firmware before 13.0.0.
    pub fn legacy_device_info(&self) -> crate::Result<sys::BtmDeviceInfoList> {
        let mut out: sys::BtmDeviceInfoList = unsafe { mem::zeroed() };
        let res = unsafe { sys::btmLegacyGetDeviceInfo(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns device info entries matching `profile` into `out`.
    ///
    /// Calls `btmGetDeviceInfo` for firmware 13.0.0 and later. Returns
    /// the total entry count reported by libnx.
    pub fn device_info(
        &self,
        profile: sys::BtmProfile,
        out: &mut [sys::BtmDeviceInfoV13],
    ) -> crate::Result<usize> {
        let mut total: sys::s32 = 0;
        let res = unsafe {
            sys::btmGetDeviceInfo(profile, out.as_mut_ptr(), out.len(), &mut total)
        };
        crate::result::check(res)?;
        Ok(total.max(0) as usize)
    }

    /// Adds a device info entry.
    pub fn add_device_info(&self, info: &sys::BtmDeviceInfo) -> crate::Result<()> {
        let res = unsafe { sys::btmAddDeviceInfo(info) };
        crate::result::check(res)
    }

    /// Removes the device info entry for `addr`.
    pub fn remove_device_info(&self, addr: sys::BtdrvAddress) -> crate::Result<()> {
        let res = unsafe { sys::btmRemoveDeviceInfo(addr) };
        crate::result::check(res)
    }

    /// Increases the device info order for `addr`.
    pub fn increase_device_info_order(&self, addr: sys::BtdrvAddress) -> crate::Result<()> {
        let res = unsafe { sys::btmIncreaseDeviceInfoOrder(addr) };
        crate::result::check(res)
    }

    /// Sends an LLR notify for `addr`.
    pub fn llr_notify(&self, addr: sys::BtdrvAddress, unk: i32) -> crate::Result<()> {
        let res = unsafe { sys::btmLlrNotify(addr, unk as sys::s32) };
        crate::result::check(res)
    }

    /// Enables the Bluetooth radio.
    pub fn enable_radio(&self) -> crate::Result<()> {
        let res = unsafe { sys::btmEnableRadio() };
        crate::result::check(res)
    }

    /// Disables the Bluetooth radio.
    pub fn disable_radio(&self) -> crate::Result<()> {
        let res = unsafe { sys::btmDisableRadio() };
        crate::result::check(res)
    }

    /// Disconnects the HID device at `addr`.
    pub fn hid_disconnect(&self, addr: sys::BtdrvAddress) -> crate::Result<()> {
        let res = unsafe { sys::btmHidDisconnect(addr) };
        crate::result::check(res)
    }

    /// Sets the HID retransmission mode for `addr`.
    pub fn hid_set_retransmission_mode(
        &self,
        addr: sys::BtdrvAddress,
        list: &sys::BtmZeroRetransmissionList,
    ) -> crate::Result<()> {
        // open.
        let res = unsafe { sys::btmHidSetRetransmissionMode(addr, list) };
        crate::result::check(res)
    }

    /// Returns `true` when LLR is started.
    pub fn is_llr_started(&self) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::btmIsLlrStarted(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Enables or disables slot saving.
    pub fn enable_slot_saving(&self, flag: bool) -> crate::Result<()> {
        let res = unsafe { sys::btmEnableSlotSaving(flag) };
        crate::result::check(res)
    }

    /// Protects or unprotects the device info for `addr`.
    pub fn protect_device_info(
        &self,
        addr: sys::BtdrvAddress,
        flag: bool,
    ) -> crate::Result<()> {
        let res = unsafe { sys::btmProtectDeviceInfo(addr, flag) };
        crate::result::check(res)
    }

    /// Starts a general BLE scan.
    pub fn start_ble_scan_for_general(
        &self,
        param: sys::BtdrvBleAdvertisePacketParameter,
    ) -> crate::Result<()> {
        let res = unsafe { sys::btmStartBleScanForGeneral(param) };
        crate::result::check(res)
    }

    /// Stops the general BLE scan.
    pub fn stop_ble_scan_for_general(&self) -> crate::Result<()> {
        let res = unsafe { sys::btmStopBleScanForGeneral() };
        crate::result::check(res)
    }

    /// Returns general BLE scan results into `out`.
    ///
    /// Calls `btmGetBleScanResultsForGeneral`. At most 10 entries are
    /// requested. Returns the total entry count reported by libnx.
    pub fn ble_scan_results_for_general(
        &self,
        out: &mut [sys::BtdrvBleScanResult],
    ) -> crate::Result<usize> {
        let count = out.len().min(10) as u8;
        let mut total: u8 = 0;
        // writable.
        let res = unsafe {
            sys::btmGetBleScanResultsForGeneral(out.as_mut_ptr(), count, &mut total)
        };
        crate::result::check(res)?;
        Ok(total as usize)
    }

    /// Starts a BLE scan for paired devices.
    pub fn start_ble_scan_for_paired(
        &self,
        param: sys::BtdrvBleAdvertisePacketParameter,
    ) -> crate::Result<()> {
        let res = unsafe { sys::btmStartBleScanForPaired(param) };
        crate::result::check(res)
    }

    /// Stops the BLE scan for paired devices.
    pub fn stop_ble_scan_for_paired(&self) -> crate::Result<()> {
        let res = unsafe { sys::btmStopBleScanForPaired() };
        crate::result::check(res)
    }

    /// Starts a BLE scan for a smart device with `uuid`.
    pub fn start_ble_scan_for_smart_device(
        &self,
        uuid: &sys::BtdrvGattAttributeUuid,
    ) -> crate::Result<()> {
        let res = unsafe { sys::btmStartBleScanForSmartDevice(uuid) };
        crate::result::check(res)
    }

    /// Stops the BLE scan for a smart device.
    pub fn stop_ble_scan_for_smart_device(&self) -> crate::Result<()> {
        let res = unsafe { sys::btmStopBleScanForSmartDevice() };
        crate::result::check(res)
    }

    /// Returns smart device BLE scan results into `out`.
    ///
    /// Calls `btmGetBleScanResultsForSmartDevice`. At most 10 entries
    /// are requested. Returns the total entry count reported by libnx.
    pub fn ble_scan_results_for_smart_device(
        &self,
        out: &mut [sys::BtdrvBleScanResult],
    ) -> crate::Result<usize> {
        let count = out.len().min(10) as u8;
        let mut total: u8 = 0;
        // writable.
        let res = unsafe {
            sys::btmGetBleScanResultsForSmartDevice(out.as_mut_ptr(), count, &mut total)
        };
        crate::result::check(res)?;
        Ok(total as usize)
    }

    /// Connects to the BLE device at `addr`.
    pub fn ble_connect(&self, addr: sys::BtdrvAddress) -> crate::Result<()> {
        let res = unsafe { sys::btmBleConnect(addr) };
        crate::result::check(res)
    }

    /// Overrides the BLE connection with `id`.
    pub fn ble_override_connection(&self, id: u32) -> crate::Result<()> {
        let res = unsafe { sys::btmBleOverrideConnection(id) };
        crate::result::check(res)
    }

    /// Disconnects the BLE connection with `connection_handle`.
    pub fn ble_disconnect(&self, connection_handle: u32) -> crate::Result<()> {
        // SAFETY: `connection_handle` is a plain integer and the BTM guard is
        // open.
        let res = unsafe { sys::btmBleDisconnect(connection_handle) };
        crate::result::check(res)
    }

    /// Returns BLE connection state entries into `out`.
    ///
    /// Calls `btmBleGetConnectionState`. Returns the total entry count
    /// reported by libnx.
    pub fn ble_connection_state(
        &self,
        out: &mut [sys::BtdrvBleConnectionInfo],
    ) -> crate::Result<usize> {
        let count = out.len().min(u8::MAX as usize) as u8;
        let mut total: u8 = 0;
        // writable.
        let res = unsafe {
            sys::btmBleGetConnectionState(out.as_mut_ptr(), count, &mut total)
        };
        crate::result::check(res)?;
        Ok(total as usize)
    }

    /// Returns the BLE GATT client condition list.
    pub fn ble_gatt_client_condition_list(
        &self,
    ) -> crate::Result<sys::BtmGattClientConditionList> {
        let mut out: sys::BtmGattClientConditionList = unsafe { mem::zeroed() };
        let res = unsafe { sys::btmBleGetGattClientConditionList(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Pairs the BLE device at `connection_handle`.
    pub fn ble_pair_device(
        &self,
        connection_handle: u32,
        param: sys::BtdrvBleAdvertisePacketParameter,
    ) -> crate::Result<()> {
        let res = unsafe { sys::btmBlePairDevice(connection_handle, param) };
        crate::result::check(res)
    }

    /// Unpairs the BLE device at `connection_handle` on both sides.
    pub fn ble_unpair_device_on_both(
        &self,
        connection_handle: u32,
        param: sys::BtdrvBleAdvertisePacketParameter,
    ) -> crate::Result<()> {
        let res = unsafe { sys::btmBleUnpairDeviceOnBoth(connection_handle, param) };
        crate::result::check(res)
    }

    /// Unpairs the BLE device at `addr`.
    pub fn ble_unpair_device(
        &self,
        addr: sys::BtdrvAddress,
        param: sys::BtdrvBleAdvertisePacketParameter,
    ) -> crate::Result<()> {
        let res = unsafe { sys::btmBleUnPairDevice(addr, param) };
        crate::result::check(res)
    }

    /// Returns paired BLE addresses into `out`.
    ///
    /// Calls `btmBleGetPairedAddresses`. At most 10 entries are
    /// requested. Returns the total entry count reported by libnx.
    pub fn ble_paired_addresses(
        &self,
        param: sys::BtdrvBleAdvertisePacketParameter,
        out: &mut [sys::BtdrvAddress],
    ) -> crate::Result<usize> {
        let count = out.len().min(10) as u8;
        let mut total: u8 = 0;
        // writable.
        let res = unsafe {
            sys::btmBleGetPairedAddresses(param, out.as_mut_ptr(), count, &mut total)
        };
        crate::result::check(res)?;
        Ok(total as usize)
    }

    /// Returns GATT services for `connection_handle` into `out`.
    ///
    /// Calls `btmGetGattServices`. At most 100 entries are requested.
    /// Returns the total entry count reported by libnx.
    pub fn gatt_services(
        &self,
        connection_handle: u32,
        out: &mut [sys::BtmGattService],
    ) -> crate::Result<usize> {
        let count = out.len().min(100) as u8;
        let mut total: u8 = 0;
        // writable.
        let res = unsafe {
            sys::btmGetGattServices(connection_handle, out.as_mut_ptr(), count, &mut total)
        };
        crate::result::check(res)?;
        Ok(total as usize)
    }

    /// Returns the GATT service matching `uuid`, if present.
    pub fn gatt_service(
        &self,
        connection_handle: u32,
        uuid: &sys::BtdrvGattAttributeUuid,
    ) -> crate::Result<Option<sys::BtmGattService>> {
        let mut service: sys::BtmGattService = unsafe { mem::zeroed() };
        let mut found = false;
        let res = unsafe {
            sys::btmGetGattService(connection_handle, uuid, &mut service, &mut found)
        };
        crate::result::check(res)?;
        Ok(if found { Some(service) } else { None })
    }

    /// Returns included GATT services for `service_handle` into `out`.
    ///
    /// Calls `btmGetGattIncludedServices`. At most 100 entries are
    /// requested. Returns the total entry count reported by libnx.
    pub fn gatt_included_services(
        &self,
        connection_handle: u32,
        service_handle: u16,
        out: &mut [sys::BtmGattService],
    ) -> crate::Result<usize> {
        let count = out.len().min(100) as u8;
        let mut total: u8 = 0;
        // writable.
        let res = unsafe {
            sys::btmGetGattIncludedServices(
                connection_handle,
                service_handle,
                out.as_mut_ptr(),
                count,
                &mut total,
            )
        };
        crate::result::check(res)?;
        Ok(total as usize)
    }

    /// Returns the GATT service that owns `attribute_handle`, if present.
    pub fn belonging_service(
        &self,
        connection_handle: u32,
        attribute_handle: u16,
    ) -> crate::Result<Option<sys::BtmGattService>> {
        let mut service: sys::BtmGattService = unsafe { mem::zeroed() };
        let mut found = false;
        let res = unsafe {
            sys::btmGetBelongingService(
                connection_handle,
                attribute_handle,
                &mut service,
                &mut found,
            )
        };
        crate::result::check(res)?;
        Ok(if found { Some(service) } else { None })
    }

    /// Returns GATT characteristics for `service_handle` into `out`.
    ///
    /// Calls `btmGetGattCharacteristics`. At most 100 entries are
    /// requested. Returns the total entry count reported by libnx.
    pub fn gatt_characteristics(
        &self,
        connection_handle: u32,
        service_handle: u16,
        out: &mut [sys::BtmGattCharacteristic],
    ) -> crate::Result<usize> {
        let count = out.len().min(100) as u8;
        let mut total: u8 = 0;
        // writable.
        let res = unsafe {
            sys::btmGetGattCharacteristics(
                connection_handle,
                service_handle,
                out.as_mut_ptr(),
                count,
                &mut total,
            )
        };
        crate::result::check(res)?;
        Ok(total as usize)
    }

    /// Returns GATT descriptors for `char_handle` into `out`.
    ///
    /// Calls `btmGetGattDescriptors`. At most 100 entries are requested.
    /// Returns the total entry count reported by libnx.
    pub fn gatt_descriptors(
        &self,
        connection_handle: u32,
        char_handle: u16,
        out: &mut [sys::BtmGattDescriptor],
    ) -> crate::Result<usize> {
        let count = out.len().min(100) as u8;
        let mut total: u8 = 0;
        // writable.
        let res = unsafe {
            sys::btmGetGattDescriptors(
                connection_handle,
                char_handle,
                out.as_mut_ptr(),
                count,
                &mut total,
            )
        };
        crate::result::check(res)?;
        Ok(total as usize)
    }

    /// Configures the BLE MTU for `connection_handle`.
    pub fn configure_ble_mtu(&self, connection_handle: u32, mtu: u16) -> crate::Result<()> {
        let res = unsafe { sys::btmConfigureBleMtu(connection_handle, mtu) };
        crate::result::check(res)
    }

    /// Returns the BLE MTU for `connection_handle`.
    pub fn ble_mtu(&self, connection_handle: u32) -> crate::Result<u16> {
        let mut out: u16 = 0;
        let res = unsafe { sys::btmGetBleMtu(connection_handle, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Registers a BLE GATT data path.
    pub fn register_ble_gatt_data_path(&self, path: &sys::BtmBleDataPath) -> crate::Result<()> {
        let res = unsafe { sys::btmRegisterBleGattDataPath(path) };
        crate::result::check(res)
    }

    /// Unregisters a BLE GATT data path.
    pub fn unregister_ble_gatt_data_path(
        &self,
        path: &sys::BtmBleDataPath,
    ) -> crate::Result<()> {
        let res = unsafe { sys::btmUnregisterBleGattDataPath(path) };
        crate::result::check(res)
    }

    /// Registers an applet resource user id.
    pub fn register_applet_resource_user_id(
        &self,
        applet_resource_user_id: u64,
        unk: u32,
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::btmRegisterAppletResourceUserId(applet_resource_user_id, unk)
        };
        crate::result::check(res)
    }

    /// Unregisters an applet resource user id.
    pub fn unregister_applet_resource_user_id(
        &self,
        applet_resource_user_id: u64,
    ) -> crate::Result<()> {
        let res = unsafe { sys::btmUnregisterAppletResourceUserId(applet_resource_user_id) };
        crate::result::check(res)
    }

    /// Sets the applet resource user id.
    pub fn set_applet_resource_user_id(
        &self,
        applet_resource_user_id: u64,
    ) -> crate::Result<()> {
        let res = unsafe { sys::btmSetAppletResourceUserId(applet_resource_user_id) };
        crate::result::check(res)
    }
}

impl Btm {
    /// Returns the raw `btm` service session.
    pub fn service_session() -> *mut sys::Service {
        unsafe { sys::btmGetServiceSession() }
    }

    /// Returns the general BLE scan parameters for `parameter_id`.
    pub fn ble_scan_parameter_general(
        &self,
        parameter_id: u16,
    ) -> crate::Result<sys::BtdrvBleAdvertisePacketParameter> {
        let mut out: sys::BtdrvBleAdvertisePacketParameter = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::btmGetBleScanParameterGeneral(parameter_id, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns the smart device BLE scan parameters for `parameter_id`.
    pub fn ble_scan_parameter_smart_device(
        &self,
        parameter_id: u16,
    ) -> crate::Result<sys::BtdrvGattAttributeUuid> {
        let mut out: sys::BtdrvGattAttributeUuid = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::btmGetBleScanParameterSmartDevice(parameter_id, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }
}
