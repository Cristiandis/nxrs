//! Bluetooth device and GATT wrappers from `switch/runtime/btdev.h`.
//!
//! [`Btdev`] calls `btdevInitialize` on creation and `btdevExit` in `Drop`.
//! GATT objects are plain libnx structs. The free functions create and read
//! them, and the [`Btdev`] methods run BLE operations on them.

use core::mem;
use nxrs_sys as sys;

fn clear<T: Copy>(v: &mut [T]) {
    for slot in v.iter_mut() {
        // SAFETY: all supported T are plain C structs and zero is valid.
        *slot = unsafe { mem::zeroed() };
    }
}

/// Clears `out` and returns the number of entries libnx reports.
fn slice_count(out_len: usize) -> u8 {
    out_len.min(u8::MAX as usize) as u8
}

/// Checks a UUID equality. Calls `btdevGattAttributeUuidIsSame`.
pub fn uuid_same(a: &sys::BtdrvGattAttributeUuid, b: &sys::BtdrvGattAttributeUuid) -> bool {
    // SAFETY: both references are valid for the call.
    unsafe { sys::btdevGattAttributeUuidIsSame(a, b) }
}

/// Initializes a GATT attribute. Calls `btdevGattAttributeCreate`.
pub fn gatt_attribute_create(
    a: &mut sys::BtdevGattAttribute,
    uuid: &sys::BtdrvGattAttributeUuid,
    handle: u16,
    connection_handle: u32,
) {
    unsafe { sys::btdevGattAttributeCreate(a, uuid, handle, connection_handle) }
}

/// Initializes a GATT service. Calls `btdevGattServiceCreate`.
#[allow(clippy::too_many_arguments)]
pub fn gatt_service_create(
    s: &mut sys::BtdevGattService,
    uuid: &sys::BtdrvGattAttributeUuid,
    handle: u16,
    connection_handle: u32,
    instance_id: u16,
    end_group_handle: u16,
    primary_service: bool,
) {
    unsafe {
        sys::btdevGattServiceCreate(
            s,
            uuid,
            handle,
            connection_handle,
            instance_id,
            end_group_handle,
            primary_service,
        )
    }
}

/// Initializes a GATT characteristic. Calls `btdevGattCharacteristicCreate`.
pub fn gatt_characteristic_create(
    c: &mut sys::BtdevGattCharacteristic,
    uuid: &sys::BtdrvGattAttributeUuid,
    handle: u16,
    connection_handle: u32,
    instance_id: u16,
    properties: u8,
) {
    unsafe {
        sys::btdevGattCharacteristicCreate(
            c,
            uuid,
            handle,
            connection_handle,
            instance_id,
            properties,
        )
    }
}

/// Initializes a GATT descriptor. Calls `btdevGattDescriptorCreate`.
pub fn gatt_descriptor_create(
    d: &mut sys::BtdevGattDescriptor,
    uuid: &sys::BtdrvGattAttributeUuid,
    handle: u16,
    connection_handle: u32,
) {
    unsafe { sys::btdevGattDescriptorCreate(d, uuid, handle, connection_handle) }
}

/// Returns the attribute type. Calls `btdevGattAttributeGetType`.
pub fn attribute_type(a: &mut sys::BtdevGattAttribute) -> u8 {
    unsafe { sys::nxrs_inline_btdevGattAttributeGetType(a) }
}

/// Returns a copy of the attribute UUID. Calls `btdevGattAttributeGetUuid`.
pub fn attribute_uuid(a: &mut sys::BtdevGattAttribute) -> sys::BtdrvGattAttributeUuid {
    let mut out: sys::BtdrvGattAttributeUuid = unsafe { mem::zeroed() };
    unsafe { sys::nxrs_inline_btdevGattAttributeGetUuid(a, &mut out) };
    out
}

/// Returns the attribute handle. Calls `btdevGattAttributeGetHandle`.
pub fn attribute_handle(a: &mut sys::BtdevGattAttribute) -> u16 {
    unsafe { sys::nxrs_inline_btdevGattAttributeGetHandle(a) }
}

/// Returns the attribute connection handle. Calls
/// `btdevGattAttributeGetConnectionHandle`.
pub fn attribute_connection_handle(a: &mut sys::BtdevGattAttribute) -> u32 {
    unsafe { sys::nxrs_inline_btdevGattAttributeGetConnectionHandle(a) }
}

/// Returns the service instance id. Calls `btdevGattServiceGetInstanceId`.
pub fn service_instance_id(s: &mut sys::BtdevGattService) -> u16 {
    unsafe { sys::nxrs_inline_btdevGattServiceGetInstanceId(s) }
}

/// Returns the service end group handle. Calls
/// `btdevGattServiceGetEndGroupHandle`.
pub fn service_end_group_handle(s: &mut sys::BtdevGattService) -> u16 {
    unsafe { sys::nxrs_inline_btdevGattServiceGetEndGroupHandle(s) }
}

/// Returns the primary service value. Calls
/// `btdevGattServiceIsPrimaryService`.
pub fn service_is_primary_service(s: &mut sys::BtdevGattService) -> u16 {
    unsafe { sys::nxrs_inline_btdevGattServiceIsPrimaryService(s) }
}

/// Returns the characteristic instance id. Calls
/// `btdevGattCharacteristicGetInstanceId`.
pub fn characteristic_instance_id(c: &mut sys::BtdevGattCharacteristic) -> u16 {
    // SAFETY: `c` is a valid characteristic and the inline function only
    // reads.
    unsafe { sys::nxrs_inline_btdevGattCharacteristicGetInstanceId(c) }
}

/// Returns the characteristic properties. Calls
/// `btdevGattCharacteristicGetProperties`.
pub fn characteristic_properties(c: &mut sys::BtdevGattCharacteristic) -> u8 {
    // SAFETY: `c` is a valid characteristic and the inline function only
    // reads.
    unsafe { sys::nxrs_inline_btdevGattCharacteristicGetProperties(c) }
}

/// Copies `value` into the characteristic object. Calls
/// `btdevGattCharacteristicSetValue`.
///
/// # Panics
///
/// Panics if `value` is longer than 0x200 bytes.
pub fn characteristic_set_value(c: &mut sys::BtdevGattCharacteristic, value: &[u8]) {
    assert!(value.len() <= 0x200, "value too large");
    unsafe { sys::btdevGattCharacteristicSetValue(c, value.as_ptr().cast(), value.len()) }
}

/// Copies the characteristic value into `buffer` and returns the copied size.
pub fn characteristic_get_value(c: &mut sys::BtdevGattCharacteristic, buffer: &mut [u8]) -> u64 {
    let len = buffer.len().min(0x200);
    unsafe { sys::btdevGattCharacteristicGetValue(c, buffer.as_mut_ptr().cast(), len) }
}

/// Copies `value` into the descriptor object. Calls
/// `btdevGattDescriptorSetValue`.
///
/// # Panics
///
/// Panics if `value` is longer than 0x200 bytes.
pub fn descriptor_set_value(d: &mut sys::BtdevGattDescriptor, value: &[u8]) {
    assert!(value.len() <= 0x200, "value too large");
    unsafe { sys::btdevGattDescriptorSetValue(d, value.as_ptr().cast(), value.len()) }
}

/// Copies the descriptor value into `buffer` and returns the copied size.
pub fn descriptor_get_value(d: &mut sys::BtdevGattDescriptor, buffer: &mut [u8]) -> u64 {
    let len = buffer.len().min(0x200);
    unsafe { sys::btdevGattDescriptorGetValue(d, buffer.as_mut_ptr().cast(), len) }
}

/// An initialized Bluetooth device driver.
///
/// `Drop` calls `btdevExit`.
pub struct Btdev {
    _private: (),
}

impl Btdev {
    /// Initializes the Bluetooth device driver.
    pub fn open() -> crate::Result<Self> {
        let res = unsafe { sys::btdevInitialize() };
        crate::result::check(res)?;
        Ok(Self { _private: () })
    }

    /// Writes the BLE scan event into `out_event`. Calls
    /// `btdevAcquireBleScanEvent`.
    pub fn acquire_ble_scan_event(&mut self) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::btdevAcquireBleScanEvent(&mut out_event) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out_event) })
    }

    /// Reads the BLE scan parameter. Calls `btdevGetBleScanParameter`.
    pub fn get_ble_scan_parameter(
        &mut self,
        parameter_id: u16,
    ) -> crate::Result<sys::BtdrvBleAdvertisePacketParameter> {
        let mut out: sys::BtdrvBleAdvertisePacketParameter = unsafe { mem::zeroed() };
        let res = unsafe { sys::btdevGetBleScanParameter(parameter_id, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Reads the BLE scan parameter UUID. Calls `btdevGetBleScanParameter2`.
    pub fn get_ble_scan_parameter2(
        &mut self,
        parameter_id: u16,
    ) -> crate::Result<sys::BtdrvGattAttributeUuid> {
        let mut out: sys::BtdrvGattAttributeUuid = unsafe { mem::zeroed() };
        let res = unsafe { sys::btdevGetBleScanParameter2(parameter_id, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Starts a general BLE scan. Calls `btdevStartBleScanGeneral`.
    pub fn start_ble_scan_general(
        &mut self,
        param: sys::BtdrvBleAdvertisePacketParameter,
    ) -> crate::Result<()> {
        let res = unsafe { sys::btdevStartBleScanGeneral(param) };
        crate::result::check(res)
    }

    /// Stops a general BLE scan. Calls `btdevStopBleScanGeneral`.
    pub fn stop_ble_scan_general(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::btdevStopBleScanGeneral() };
        crate::result::check(res)
    }

    /// Reads BLE scan results into `results` and returns the total count.
    pub fn get_ble_scan_results(
        &mut self,
        results: &mut [sys::BtdrvBleScanResult],
    ) -> crate::Result<u8> {
        clear(results);
        let count = slice_count(results.len());
        let mut total = 0u8;
        let res = unsafe { sys::btdevGetBleScanResult(results.as_mut_ptr(), count, &mut total) };
        crate::result::check(res)?;
        Ok(total)
    }

    /// Enables BLE auto connection. Calls `btdevEnableBleAutoConnection`.
    pub fn enable_ble_auto_connection(
        &mut self,
        param: sys::BtdrvBleAdvertisePacketParameter,
    ) -> crate::Result<()> {
        let res = unsafe { sys::btdevEnableBleAutoConnection(param) };
        crate::result::check(res)
    }

    /// Disables BLE auto connection. Calls `btdevDisableBleAutoConnection`.
    pub fn disable_ble_auto_connection(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::btdevDisableBleAutoConnection() };
        crate::result::check(res)
    }

    /// Starts a smart device BLE scan. Calls `btdevStartBleScanSmartDevice`.
    pub fn start_ble_scan_smart_device(
        &mut self,
        uuid: &sys::BtdrvGattAttributeUuid,
    ) -> crate::Result<()> {
        let res = unsafe { sys::btdevStartBleScanSmartDevice(uuid) };
        crate::result::check(res)
    }

    /// Stops a smart device BLE scan. Calls `btdevStopBleScanSmartDevice`.
    pub fn stop_ble_scan_smart_device(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::btdevStopBleScanSmartDevice() };
        crate::result::check(res)
    }

    /// Writes the BLE connection state changed event into `out_event`. Calls
    /// `btdevAcquireBleConnectionStateChangedEvent`.
    pub fn acquire_ble_connection_state_changed_event(
        &mut self,
    ) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::btdevAcquireBleConnectionStateChangedEvent(&mut out_event) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out_event) })
    }

    /// Connects to a GATT server. Calls `btdevConnectToGattServer`.
    pub fn connect_to_gatt_server(&mut self, addr: sys::BtdrvAddress) -> crate::Result<()> {
        let res = unsafe { sys::btdevConnectToGattServer(addr) };
        crate::result::check(res)
    }

    /// Disconnects from a GATT server. Calls `btdevDisconnectFromGattServer`.
    pub fn disconnect_from_gatt_server(&mut self, connection_handle: u32) -> crate::Result<()> {
        let res = unsafe { sys::btdevDisconnectFromGattServer(connection_handle) };
        crate::result::check(res)
    }

    /// Reads the BLE connection info list into `info` and returns the total
    /// count. Calls `btdevGetBleConnectionInfoList`.
    pub fn get_ble_connection_info_list(
        &mut self,
        info: &mut [sys::BtdrvBleConnectionInfo],
    ) -> crate::Result<u8> {
        clear(info);
        let count = slice_count(info.len());
        let mut total = 0u8;
        let res =
            unsafe { sys::btdevGetBleConnectionInfoList(info.as_mut_ptr(), count, &mut total) };
        crate::result::check(res)?;
        Ok(total)
    }

    /// Writes the BLE service discovery event into `out_event`. Calls
    /// `btdevAcquireBleServiceDiscoveryEvent`.
    pub fn acquire_ble_service_discovery_event(&mut self) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::btdevAcquireBleServiceDiscoveryEvent(&mut out_event) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out_event) })
    }

    /// Reads GATT services into `services` and returns the total count.
    pub fn get_gatt_services(
        &mut self,
        connection_handle: u32,
        services: &mut [sys::BtdevGattService],
    ) -> crate::Result<u8> {
        clear(services);
        let count = slice_count(services.len());
        let mut total = 0u8;
        let res = unsafe {
            sys::btdevGetGattServices(connection_handle, services.as_mut_ptr(), count, &mut total)
        };
        crate::result::check(res)?;
        Ok(total)
    }

    /// Finds one GATT service by UUID. Calls `btdevGetGattService`.
    pub fn get_gatt_service(
        &mut self,
        connection_handle: u32,
        uuid: &sys::BtdrvGattAttributeUuid,
    ) -> crate::Result<Option<sys::BtdevGattService>> {
        let mut service: sys::BtdevGattService = unsafe { mem::zeroed() };
        let mut found = false;
        let res =
            unsafe { sys::btdevGetGattService(connection_handle, uuid, &mut service, &mut found) };
        crate::result::check(res)?;
        Ok(if found { Some(service) } else { None })
    }

    /// Writes the BLE pairing event into `out_event`. Calls
    /// `btdevAcquireBlePairingEvent`.
    pub fn acquire_ble_pairing_event(&mut self) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::btdevAcquireBlePairingEvent(&mut out_event) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out_event) })
    }

    /// Pairs a GATT server. Calls `btdevPairGattServer`.
    pub fn pair_gatt_server(
        &mut self,
        connection_handle: u32,
        param: sys::BtdrvBleAdvertisePacketParameter,
    ) -> crate::Result<()> {
        let res = unsafe { sys::btdevPairGattServer(connection_handle, param) };
        crate::result::check(res)
    }

    /// Unpairs a GATT server. Calls `btdevUnpairGattServer`.
    pub fn unpair_gatt_server(
        &mut self,
        connection_handle: u32,
        param: sys::BtdrvBleAdvertisePacketParameter,
    ) -> crate::Result<()> {
        let res = unsafe { sys::btdevUnpairGattServer(connection_handle, param) };
        crate::result::check(res)
    }

    /// Unpairs a GATT server by address. Calls `btdevUnpairGattServer2`.
    pub fn unpair_gatt_server2(
        &mut self,
        addr: sys::BtdrvAddress,
        param: sys::BtdrvBleAdvertisePacketParameter,
    ) -> crate::Result<()> {
        let res = unsafe { sys::btdevUnpairGattServer2(addr, param) };
        crate::result::check(res)
    }

    /// Reads paired GATT server addresses into `addrs` and returns the total
    /// count. Calls `btdevGetPairedGattServerAddress`.
    pub fn get_paired_gatt_server_address(
        &mut self,
        param: sys::BtdrvBleAdvertisePacketParameter,
        addrs: &mut [sys::BtdrvAddress],
    ) -> crate::Result<u8> {
        clear(addrs);
        let count = slice_count(addrs.len());
        let mut total = 0u8;
        let res = unsafe {
            sys::btdevGetPairedGattServerAddress(param, addrs.as_mut_ptr(), count, &mut total)
        };
        crate::result::check(res)?;
        Ok(total)
    }

    /// Writes the BLE MTU config event into `out_event`. Calls
    /// `btdevAcquireBleMtuConfigEvent`.
    pub fn acquire_ble_mtu_config_event(&mut self) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::btdevAcquireBleMtuConfigEvent(&mut out_event) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out_event) })
    }

    /// Configures the BLE MTU. Calls `btdevConfigureBleMtu`.
    ///
    /// # Panics
    ///
    /// Panics if `mtu` is outside the range 0x18 to 0x200.
    pub fn configure_ble_mtu(&mut self, connection_handle: u32, mtu: u16) -> crate::Result<()> {
        assert!((0x18..=0x200).contains(&mtu), "MTU out of range");
        let res = unsafe { sys::btdevConfigureBleMtu(connection_handle, mtu) };
        crate::result::check(res)
    }

    /// Reads the BLE MTU. Calls `btdevGetBleMtu`.
    pub fn get_ble_mtu(&mut self, connection_handle: u32) -> crate::Result<u16> {
        let mut out = 0u16;
        let res = unsafe { sys::btdevGetBleMtu(connection_handle, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Writes the BLE GATT operation event into `out_event`. Calls
    /// `btdevAcquireBleGattOperationEvent`.
    pub fn acquire_ble_gatt_operation_event(&mut self) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::btdevAcquireBleGattOperationEvent(&mut out_event) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out_event) })
    }

    /// Registers a GATT operation notification UUID. Calls
    /// `btdevRegisterGattOperationNotification`.
    pub fn register_gatt_operation_notification(
        &mut self,
        uuid: &sys::BtdrvGattAttributeUuid,
    ) -> crate::Result<()> {
        let res = unsafe { sys::btdevRegisterGattOperationNotification(uuid) };
        crate::result::check(res)
    }

    /// Unregisters a GATT operation notification UUID. Calls
    /// `btdevUnregisterGattOperationNotification`.
    pub fn unregister_gatt_operation_notification(
        &mut self,
        uuid: &sys::BtdrvGattAttributeUuid,
    ) -> crate::Result<()> {
        let res = unsafe { sys::btdevUnregisterGattOperationNotification(uuid) };
        crate::result::check(res)
    }

    /// Reads the GATT operation result. Calls `btdevGetGattOperationResult`.
    pub fn get_gatt_operation_result(
        &mut self,
    ) -> crate::Result<sys::BtdrvBleClientGattOperationInfo> {
        let mut out: sys::BtdrvBleClientGattOperationInfo = unsafe { mem::zeroed() };
        let res = unsafe { sys::btdevGetGattOperationResult(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Reads a GATT characteristic. Calls `btdevReadGattCharacteristic`.
    pub fn read_gatt_characteristic(
        &mut self,
        c: &mut sys::BtdevGattCharacteristic,
    ) -> crate::Result<()> {
        let res = unsafe { sys::btdevReadGattCharacteristic(c) };
        crate::result::check(res)
    }

    /// Writes a GATT characteristic. Calls `btdevWriteGattCharacteristic`.
    pub fn write_gatt_characteristic(
        &mut self,
        c: &mut sys::BtdevGattCharacteristic,
    ) -> crate::Result<()> {
        let res = unsafe { sys::btdevWriteGattCharacteristic(c) };
        crate::result::check(res)
    }

    /// Enables or disables GATT characteristic notifications. Calls
    /// `btdevEnableGattCharacteristicNotification`.
    pub fn enable_gatt_characteristic_notification(
        &mut self,
        c: &mut sys::BtdevGattCharacteristic,
        flag: bool,
    ) -> crate::Result<()> {
        let res = unsafe { sys::btdevEnableGattCharacteristicNotification(c, flag) };
        crate::result::check(res)
    }

    /// Reads a GATT descriptor. Calls `btdevReadGattDescriptor`.
    pub fn read_gatt_descriptor(&mut self, d: &mut sys::BtdevGattDescriptor) -> crate::Result<()> {
        let res = unsafe { sys::btdevReadGattDescriptor(d) };
        crate::result::check(res)
    }

    /// Writes a GATT descriptor. Calls `btdevWriteGattDescriptor`.
    pub fn write_gatt_descriptor(&mut self, d: &mut sys::BtdevGattDescriptor) -> crate::Result<()> {
        let res = unsafe { sys::btdevWriteGattDescriptor(d) };
        crate::result::check(res)
    }

    /// Reads the included services of a service. Calls
    /// `btdevGattServiceGetIncludedServices`.
    pub fn gatt_service_get_included_services(
        &mut self,
        s: &mut sys::BtdevGattService,
        services: &mut [sys::BtdevGattService],
    ) -> crate::Result<u8> {
        clear(services);
        let count = slice_count(services.len());
        let mut total = 0u8;
        let res = unsafe {
            sys::btdevGattServiceGetIncludedServices(s, services.as_mut_ptr(), count, &mut total)
        };
        crate::result::check(res)?;
        Ok(total)
    }

    /// Reads the characteristics of a service. Calls
    /// `btdevGattServiceGetCharacteristics`.
    pub fn gatt_service_get_characteristics(
        &mut self,
        s: &mut sys::BtdevGattService,
        characteristics: &mut [sys::BtdevGattCharacteristic],
    ) -> crate::Result<u8> {
        clear(characteristics);
        let count = slice_count(characteristics.len());
        let mut total = 0u8;
        let res = unsafe {
            sys::btdevGattServiceGetCharacteristics(
                s,
                characteristics.as_mut_ptr(),
                count,
                &mut total,
            )
        };
        crate::result::check(res)?;
        Ok(total)
    }

    /// Finds one characteristic of a service by UUID. Calls
    /// `btdevGattServiceGetCharacteristic`.
    pub fn gatt_service_get_characteristic(
        &mut self,
        s: &mut sys::BtdevGattService,
        uuid: &sys::BtdrvGattAttributeUuid,
    ) -> crate::Result<Option<sys::BtdevGattCharacteristic>> {
        let mut characteristic: sys::BtdevGattCharacteristic = unsafe { mem::zeroed() };
        let mut found = false;
        // SAFETY: `s` and `uuid` are readable and the out pointers are
        // writable.
        let res = unsafe {
            sys::btdevGattServiceGetCharacteristic(s, uuid, &mut characteristic, &mut found)
        };
        crate::result::check(res)?;
        Ok(if found { Some(characteristic) } else { None })
    }

    /// Reads the service of a characteristic. Calls
    /// `btdevGattCharacteristicGetService`.
    pub fn gatt_characteristic_get_service(
        &mut self,
        c: &mut sys::BtdevGattCharacteristic,
    ) -> crate::Result<sys::BtdevGattService> {
        let mut out: sys::BtdevGattService = unsafe { mem::zeroed() };
        let res = unsafe { sys::btdevGattCharacteristicGetService(c, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Reads the descriptors of a characteristic. Calls
    /// `btdevGattCharacteristicGetDescriptors`.
    pub fn gatt_characteristic_get_descriptors(
        &mut self,
        c: &mut sys::BtdevGattCharacteristic,
        descriptors: &mut [sys::BtdevGattDescriptor],
    ) -> crate::Result<u8> {
        clear(descriptors);
        let count = slice_count(descriptors.len());
        let mut total = 0u8;
        let res = unsafe {
            sys::btdevGattCharacteristicGetDescriptors(
                c,
                descriptors.as_mut_ptr(),
                count,
                &mut total,
            )
        };
        crate::result::check(res)?;
        Ok(total)
    }

    /// Finds one descriptor of a characteristic by UUID. Calls
    /// `btdevGattCharacteristicGetDescriptor`.
    pub fn gatt_characteristic_get_descriptor(
        &mut self,
        c: &mut sys::BtdevGattCharacteristic,
        uuid: &sys::BtdrvGattAttributeUuid,
    ) -> crate::Result<Option<sys::BtdevGattDescriptor>> {
        let mut descriptor: sys::BtdevGattDescriptor = unsafe { mem::zeroed() };
        let mut found = false;
        // SAFETY: `c` and `uuid` are readable and the out pointers are
        // writable.
        let res = unsafe {
            sys::btdevGattCharacteristicGetDescriptor(c, uuid, &mut descriptor, &mut found)
        };
        crate::result::check(res)?;
        Ok(if found { Some(descriptor) } else { None })
    }

    /// Reads the service of a descriptor. Calls
    /// `btdevGattDescriptorGetService`.
    pub fn gatt_descriptor_get_service(
        &mut self,
        d: &mut sys::BtdevGattDescriptor,
    ) -> crate::Result<sys::BtdevGattService> {
        let mut out: sys::BtdevGattService = unsafe { mem::zeroed() };
        let res = unsafe { sys::btdevGattDescriptorGetService(d, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Reads the characteristic of a descriptor. Calls
    /// `btdevGattDescriptorGetCharacteristic`.
    pub fn gatt_descriptor_get_characteristic(
        &mut self,
        d: &mut sys::BtdevGattDescriptor,
    ) -> crate::Result<sys::BtdevGattCharacteristic> {
        let mut out: sys::BtdevGattCharacteristic = unsafe { mem::zeroed() };
        let res = unsafe { sys::btdevGattDescriptorGetCharacteristic(d, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }
}

impl Drop for Btdev {
    fn drop(&mut self) {
        // SAFETY: this value owns the initialized driver.
        unsafe { sys::btdevExit() }
    }
}
