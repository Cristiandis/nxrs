//! Low level Bluetooth driver wrappers from `switch/services/btdrv.h`.
//!
//! [`Btdrv`] is an exclusive guard for the `btdrv` service. It initializes the
//! service on creation and exits it in `Drop`.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::btdrv::Btdrv;
//!
//! if let Some(btdrv) = Btdrv::open()? {
//!     let enabled = btdrv.is_bluetooth_enabled()?;
//! #   let _ = enabled;
//! }
//! # Ok::<(), nxrs::Error>(())
//! ```

use core::mem;
use crate::guard::Guard;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

fn get_bool(f: unsafe extern "C" fn(*mut bool) -> sys::Result) -> crate::Result<bool> {
    let mut out = false;
    // SAFETY: the libnx getter writes one bool on success.
    let res = unsafe { f(&mut out) };
    crate::result::check(res)?;
    Ok(out)
}

/// An exclusive guard for the global `btdrv` service.
pub struct Btdrv {
    _private: (),
}

impl Btdrv {
    /// Initializes the `btdrv` service.
    ///
    /// Returns `None` when another [`Btdrv`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !OPEN.acquire()
        {
            return Ok(None);
        }
        // SAFETY: this process holds the only `btdrv` guard.
        let res = unsafe { sys::btdrvInitialize() };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Enables Bluetooth.
    pub fn enable_bluetooth(&self) -> crate::Result<()> {
        let res = unsafe { sys::btdrvEnableBluetooth() };
        crate::result::check(res)
    }

    /// Disables Bluetooth.
    pub fn disable_bluetooth(&self) -> crate::Result<()> {
        let res = unsafe { sys::btdrvDisableBluetooth() };
        crate::result::check(res)
    }

    /// Finalizes Bluetooth.
    pub fn finalize_bluetooth(&self) -> crate::Result<()> {
        let res = unsafe { sys::btdrvFinalizeBluetooth() };
        crate::result::check(res)
    }

    /// Returns the adapter properties.
    pub fn adapter_properties(&self) -> crate::Result<sys::BtdrvAdapterPropertySet> {
        let mut out: sys::BtdrvAdapterPropertySet = unsafe { mem::zeroed() };
        let res = unsafe { sys::btdrvGetAdapterProperties(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns the adapter property for `type_`.
    pub fn adapter_property(
        &self,
        type_: sys::BtdrvAdapterPropertyType,
    ) -> crate::Result<sys::BtdrvAdapterProperty> {
        let mut out: sys::BtdrvAdapterProperty = unsafe { mem::zeroed() };
        let res = unsafe { sys::btdrvGetAdapterProperty(type_, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Sets the adapter property for `type_`.
    pub fn set_adapter_property(
        &self,
        type_: sys::BtdrvAdapterPropertyType,
        property: &sys::BtdrvAdapterProperty,
    ) -> crate::Result<()> {
        let res = unsafe { sys::btdrvSetAdapterProperty(type_, property) };
        crate::result::check(res)
    }

    /// Starts an inquiry with `services` bits for `duration`.
    pub fn start_inquiry(&self, services: u32, duration: i64) -> crate::Result<()> {
        let res = unsafe { sys::btdrvStartInquiry(services, duration) };
        crate::result::check(res)
    }

    /// Stops an inquiry.
    pub fn stop_inquiry(&self) -> crate::Result<()> {
        let res = unsafe { sys::btdrvStopInquiry() };
        crate::result::check(res)
    }

    /// Creates a bond with `addr` and `type_`.
    pub fn create_bond(&self, addr: sys::BtdrvAddress, type_: u32) -> crate::Result<()> {
        let res = unsafe { sys::btdrvCreateBond(addr, type_) };
        crate::result::check(res)
    }

    /// Removes the bond with `addr`.
    pub fn remove_bond(&self, addr: sys::BtdrvAddress) -> crate::Result<()> {
        let res = unsafe { sys::btdrvRemoveBond(addr) };
        crate::result::check(res)
    }

    /// Cancels the bond with `addr`.
    pub fn cancel_bond(&self, addr: sys::BtdrvAddress) -> crate::Result<()> {
        let res = unsafe { sys::btdrvCancelBond(addr) };
        crate::result::check(res)
    }

    /// Responds to a PIN request.
    pub fn respond_to_pin_request(
        &self,
        addr: sys::BtdrvAddress,
        pin_code: &sys::BtdrvPinCode,
    ) -> crate::Result<()> {
        let res = unsafe { sys::btdrvRespondToPinRequest(addr, pin_code) };
        crate::result::check(res)
    }

    /// Responds to an SSP request.
    pub fn respond_to_ssp_request(
        &self,
        addr: sys::BtdrvAddress,
        variant: u32,
        accept: bool,
        passkey: u32,
    ) -> crate::Result<()> {
        let res = unsafe { sys::btdrvRespondToSspRequest(addr, variant, accept, passkey) };
        crate::result::check(res)
    }

    /// Opens a HID connection.
    pub fn open_hid_connection(&self, addr: sys::BtdrvAddress) -> crate::Result<()> {
        let res = unsafe { sys::btdrvOpenHidConnection(addr) };
        crate::result::check(res)
    }

    /// Closes a HID connection.
    pub fn close_hid_connection(&self, addr: sys::BtdrvAddress) -> crate::Result<()> {
        let res = unsafe { sys::btdrvCloseHidConnection(addr) };
        crate::result::check(res)
    }

    /// Writes a HID report.
    pub fn write_hid_data(
        &self,
        addr: sys::BtdrvAddress,
        report: &sys::BtdrvHidReport,
    ) -> crate::Result<()> {
        let res = unsafe { sys::btdrvWriteHidData(addr, report) };
        crate::result::check(res)
    }

    /// Writes raw HID data.
    pub fn write_hid_data2(&self, addr: sys::BtdrvAddress, data: &[u8]) -> crate::Result<()> {
        let res = unsafe { sys::btdrvWriteHidData2(addr, data.as_ptr().cast(), data.len()) };
        crate::result::check(res)
    }

    /// Sets a HID report.
    pub fn set_hid_report(
        &self,
        addr: sys::BtdrvAddress,
        type_: sys::BtdrvBluetoothHhReportType,
        report: &sys::BtdrvHidReport,
    ) -> crate::Result<()> {
        let res = unsafe { sys::btdrvSetHidReport(addr, type_, report) };
        crate::result::check(res)
    }

    /// Requests a HID report.
    pub fn get_hid_report(
        &self,
        addr: sys::BtdrvAddress,
        report_id: u8,
        type_: sys::BtdrvBluetoothHhReportType,
    ) -> crate::Result<()> {
        let res = unsafe { sys::btdrvGetHidReport(addr, report_id, type_) };
        crate::result::check(res)
    }

    /// Triggers a connection with `addr`.
    pub fn trigger_connection(&self, addr: sys::BtdrvAddress, timeout: u16) -> crate::Result<()> {
        let res = unsafe { sys::btdrvTriggerConnection(addr, timeout) };
        crate::result::check(res)
    }

    /// Adds a paired device.
    pub fn add_paired_device_info(
        &self,
        settings: &sys::SetSysBluetoothDevicesSettings,
    ) -> crate::Result<()> {
        let res = unsafe { sys::btdrvAddPairedDeviceInfo(settings) };
        crate::result::check(res)
    }

    /// Returns the paired device data for `addr`.
    pub fn get_paired_device_info(
        &self,
        addr: sys::BtdrvAddress,
    ) -> crate::Result<sys::SetSysBluetoothDevicesSettings> {
        let mut out: sys::SetSysBluetoothDevicesSettings = unsafe { mem::zeroed() };
        let res = unsafe { sys::btdrvGetPairedDeviceInfo(addr, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Finalizes HID.
    pub fn finalize_hid(&self) -> crate::Result<()> {
        let res = unsafe { sys::btdrvFinalizeHid() };
        crate::result::check(res)
    }

    /// Sets the TSI value for `addr`.
    pub fn set_tsi(&self, addr: sys::BtdrvAddress, tsi: u8) -> crate::Result<()> {
        let res = unsafe { sys::btdrvSetTsi(addr, tsi) };
        crate::result::check(res)
    }

    /// Enables or disables burst mode for `addr`.
    pub fn enable_burst_mode(&self, addr: sys::BtdrvAddress, flag: bool) -> crate::Result<()> {
        let res = unsafe { sys::btdrvEnableBurstMode(addr, flag) };
        crate::result::check(res)
    }

    /// Sets the report ids that use zero retransmission.
    pub fn set_zero_retransmission(
        &self,
        addr: sys::BtdrvAddress,
        report_ids: &[u8],
    ) -> crate::Result<()> {
        let count = report_ids.len().min(u8::MAX as usize) as u8;
        let res = unsafe { sys::btdrvSetZeroRetransmission(addr, report_ids.as_ptr().cast_mut(), count) };
        crate::result::check(res)
    }

    /// Enables or disables MC mode.
    pub fn enable_mc_mode(&self, flag: bool) -> crate::Result<()> {
        let res = unsafe { sys::btdrvEnableMcMode(flag) };
        crate::result::check(res)
    }

    /// Enables LLR scan.
    pub fn enable_llr_scan(&self) -> crate::Result<()> {
        let res = unsafe { sys::btdrvEnableLlrScan() };
        crate::result::check(res)
    }

    /// Disables LLR scan.
    pub fn disable_llr_scan(&self) -> crate::Result<()> {
        let res = unsafe { sys::btdrvDisableLlrScan() };
        crate::result::check(res)
    }

    /// Enables or disables the radio.
    pub fn enable_radio(&self, flag: bool) -> crate::Result<()> {
        let res = unsafe { sys::btdrvEnableRadio(flag) };
        crate::result::check(res)
    }

    /// Sets inquiry and page scan visibility.
    pub fn set_visibility(&self, inquiry_scan: bool, page_scan: bool) -> crate::Result<()> {
        let res = unsafe { sys::btdrvSetVisibility(inquiry_scan, page_scan) };
        crate::result::check(res)
    }

    /// Enables or disables TBFC scan.
    pub fn enable_tbfc_scan(&self, flag: bool) -> crate::Result<()> {
        let res = unsafe { sys::btdrvEnableTbfcScan(flag) };
        crate::result::check(res)
    }

    /// Returns the latest PLR list.
    pub fn latest_plr(&self) -> crate::Result<sys::BtdrvPlrList> {
        let mut out: sys::BtdrvPlrList = unsafe { mem::zeroed() };
        let res = unsafe { sys::btdrvGetLatestPlr(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns pending connections.
    pub fn pending_connections(&self) -> crate::Result<()> {
        let res = unsafe { sys::btdrvGetPendingConnections() };
        crate::result::check(res)
    }

    /// Returns the channel map.
    pub fn channel_map(&self) -> crate::Result<sys::BtdrvChannelMapList> {
        let mut out: sys::BtdrvChannelMapList = unsafe { mem::zeroed() };
        let res = unsafe { sys::btdrvGetChannelMap(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Enables or disables the TX power boost setting.
    pub fn enable_tx_power_boost_setting(&self, flag: bool) -> crate::Result<()> {
        let res = unsafe { sys::btdrvEnableTxPowerBoostSetting(flag) };
        crate::result::check(res)
    }

    /// Returns whether the TX power boost setting is enabled.
    pub fn is_tx_power_boost_setting_enabled(&self) -> crate::Result<bool> {
        get_bool(sys::btdrvIsTxPowerBoostSettingEnabled)
    }

    /// Enables or disables the AFH setting.
    pub fn enable_afh_setting(&self, flag: bool) -> crate::Result<()> {
        let res = unsafe { sys::btdrvEnableAfhSetting(flag) };
        crate::result::check(res)
    }

    /// Returns whether the AFH setting is enabled.
    pub fn is_afh_setting_enabled(&self) -> crate::Result<bool> {
        get_bool(sys::btdrvIsAfhSettingEnabled)
    }

    /// Enables BLE.
    pub fn enable_ble(&self) -> crate::Result<()> {
        let res = unsafe { sys::btdrvEnableBle() };
        crate::result::check(res)
    }

    /// Disables BLE.
    pub fn disable_ble(&self) -> crate::Result<()> {
        let res = unsafe { sys::btdrvDisableBle() };
        crate::result::check(res)
    }

    /// Finalizes BLE.
    pub fn finalize_ble(&self) -> crate::Result<()> {
        let res = unsafe { sys::btdrvFinalizeBle() };
        crate::result::check(res)
    }

    /// Sets BLE discoverable and connectable visibility.
    pub fn set_ble_visibility(&self, discoverable: bool, connectable: bool) -> crate::Result<()> {
        let res = unsafe { sys::btdrvSetBleVisibility(discoverable, connectable) };
        crate::result::check(res)
    }

    /// Sets the LE connection parameters.
    pub fn set_le_connection_parameter(
        &self,
        param: &sys::BtdrvLeConnectionParams,
    ) -> crate::Result<()> {
        let res = unsafe { sys::btdrvSetLeConnectionParameter(param) };
        crate::result::check(res)
    }

    /// Sets the BLE connection parameters for `addr`.
    pub fn set_ble_connection_parameter(
        &self,
        addr: sys::BtdrvAddress,
        param: &sys::BtdrvBleConnectionParameter,
        preference: bool,
    ) -> crate::Result<()> {
        let res = unsafe { sys::btdrvSetBleConnectionParameter(addr, param, preference) };
        crate::result::check(res)
    }

    /// Sets the default LE connection parameters.
    pub fn set_le_default_connection_parameter(
        &self,
        param: &sys::BtdrvLeConnectionParams,
    ) -> crate::Result<()> {
        let res = unsafe { sys::btdrvSetLeDefaultConnectionParameter(param) };
        crate::result::check(res)
    }

    /// Sets the default BLE connection parameters.
    pub fn set_ble_default_connection_parameter(
        &self,
        param: &sys::BtdrvBleConnectionParameter,
    ) -> crate::Result<()> {
        let res = unsafe { sys::btdrvSetBleDefaultConnectionParameter(param) };
        crate::result::check(res)
    }

    /// Sets the BLE advertise data.
    pub fn set_ble_advertise_data(
        &self,
        data: &sys::BtdrvBleAdvertisePacketData,
    ) -> crate::Result<()> {
        let res = unsafe { sys::btdrvSetBleAdvertiseData(data) };
        crate::result::check(res)
    }

    /// Sets the BLE advertise interval for `addr`.
    pub fn set_ble_advertise_parameter(
        &self,
        addr: sys::BtdrvAddress,
        min_interval: u16,
        max_interval: u16,
    ) -> crate::Result<()> {
        let res = unsafe { sys::btdrvSetBleAdvertiseParameter(addr, min_interval, max_interval) };
        crate::result::check(res)
    }

    /// Starts a BLE scan.
    pub fn start_ble_scan(&self) -> crate::Result<()> {
        let res = unsafe { sys::btdrvStartBleScan() };
        crate::result::check(res)
    }

    /// Stops a BLE scan.
    pub fn stop_ble_scan(&self) -> crate::Result<()> {
        let res = unsafe { sys::btdrvStopBleScan() };
        crate::result::check(res)
    }

    /// Adds a BLE scan filter condition.
    pub fn add_ble_scan_filter_condition(
        &self,
        filter: &sys::BtdrvBleAdvertiseFilter,
    ) -> crate::Result<()> {
        let res = unsafe { sys::btdrvAddBleScanFilterCondition(filter) };
        crate::result::check(res)
    }

    /// Deletes a BLE scan filter condition.
    pub fn delete_ble_scan_filter_condition(
        &self,
        filter: &sys::BtdrvBleAdvertiseFilter,
    ) -> crate::Result<()> {
        let res = unsafe { sys::btdrvDeleteBleScanFilterCondition(filter) };
        crate::result::check(res)
    }

    /// Deletes the BLE scan filter at `index`.
    pub fn delete_ble_scan_filter(&self, index: u8) -> crate::Result<()> {
        let res = unsafe { sys::btdrvDeleteBleScanFilter(index) };
        crate::result::check(res)
    }

    /// Clears all BLE scan filters.
    pub fn clear_ble_scan_filters(&self) -> crate::Result<()> {
        let res = unsafe { sys::btdrvClearBleScanFilters() };
        crate::result::check(res)
    }

    /// Enables or disables the BLE scan filter.
    pub fn enable_ble_scan_filter(&self, flag: bool) -> crate::Result<()> {
        let res = unsafe { sys::btdrvEnableBleScanFilter(flag) };
        crate::result::check(res)
    }

    /// Sets the BLE scan interval and window.
    pub fn set_ble_scan_parameter(&self, scan_interval: u16, scan_window: u16) -> crate::Result<()> {
        let res = unsafe { sys::btdrvSetBleScanParameter(scan_interval, scan_window) };
        crate::result::check(res)
    }

    /// Moves the device with `addr` to the secondary piconet.
    pub fn move_to_secondary_piconet(&self, addr: sys::BtdrvAddress) -> crate::Result<()> {
        let res = unsafe { sys::btdrvMoveToSecondaryPiconet(addr) };
        crate::result::check(res)
    }

    /// Returns whether Bluetooth is enabled.
    pub fn is_bluetooth_enabled(&self) -> crate::Result<bool> {
        get_bool(sys::btdrvIsBluetoothEnabled)
    }

    /// Opens an audio connection.
    pub fn open_audio_connection(&self, addr: sys::BtdrvAddress) -> crate::Result<()> {
        let res = unsafe { sys::btdrvOpenAudioConnection(addr) };
        crate::result::check(res)
    }

    /// Closes an audio connection.
    pub fn close_audio_connection(&self, addr: sys::BtdrvAddress) -> crate::Result<()> {
        let res = unsafe { sys::btdrvCloseAudioConnection(addr) };
        crate::result::check(res)
    }

    /// Opens an audio output and returns its handle.
    pub fn open_audio_out(&self, addr: sys::BtdrvAddress) -> crate::Result<u32> {
        let mut handle = 0u32;
        let res = unsafe { sys::btdrvOpenAudioOut(addr, &mut handle) };
        crate::result::check(res)?;
        Ok(handle)
    }

    /// Closes an audio output.
    pub fn close_audio_out(&self, audio_handle: u32) -> crate::Result<()> {
        let res = unsafe { sys::btdrvCloseAudioOut(audio_handle) };
        crate::result::check(res)
    }

    /// Starts an audio output and returns the output latency and unknown value.
    pub fn start_audio_out(
        &self,
        audio_handle: u32,
        pcm_param: &sys::BtdrvPcmParameter,
        in_latency: i64,
    ) -> crate::Result<(i64, u64)> {
        let mut out_latency = 0i64;
        let mut out1 = 0u64;
        let res = unsafe {
            sys::btdrvStartAudioOut(
                audio_handle,
                pcm_param,
                in_latency,
                &mut out_latency,
                &mut out1,
            )
        };
        crate::result::check(res)?;
        Ok((out_latency, out1))
    }

    /// Stops an audio output.
    pub fn stop_audio_out(&self, audio_handle: u32) -> crate::Result<()> {
        let res = unsafe { sys::btdrvStopAudioOut(audio_handle) };
        crate::result::check(res)
    }

    /// Returns the audio output state.
    pub fn get_audio_out_state(&self, audio_handle: u32) -> crate::Result<sys::BtdrvAudioOutState> {
        let mut out: sys::BtdrvAudioOutState = 0;
        let res = unsafe { sys::btdrvGetAudioOutState(audio_handle, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns the audio output feeding codec.
    pub fn get_audio_out_feeding_codec(
        &self,
        audio_handle: u32,
    ) -> crate::Result<sys::BtdrvAudioCodec> {
        let mut out: sys::BtdrvAudioCodec = 0;
        let res = unsafe { sys::btdrvGetAudioOutFeedingCodec(audio_handle, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns the audio output feeding parameter.
    pub fn get_audio_out_feeding_parameter(
        &self,
        audio_handle: u32,
    ) -> crate::Result<sys::BtdrvPcmParameter> {
        let mut out: sys::BtdrvPcmParameter = unsafe { mem::zeroed() };
        let res = unsafe { sys::btdrvGetAudioOutFeedingParameter(audio_handle, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Sends audio data and returns the transferred size.
    pub fn send_audio_data(&self, audio_handle: u32, data: &[u8]) -> crate::Result<u64> {
        let mut transferred = 0u64;
        let res = unsafe {
            sys::btdrvSendAudioData(
                audio_handle,
                data.as_ptr().cast(),
                data.len(),
                &mut transferred,
            )
        };
        crate::result::check(res)?;
        Ok(transferred)
    }

    /// Returns audio control input states and the number written.
    pub fn get_audio_control_input_state(
        &self,
        states: &mut [sys::BtdrvAudioControlButtonState],
    ) -> crate::Result<usize> {
        let count = states.len().min(0xF) as sys::s32;
        let mut total: sys::s32 = 0;
        let res = unsafe { sys::btdrvGetAudioControlInputState(states.as_mut_ptr(), count, &mut total) };
        crate::result::check(res)?;
        Ok(total.max(0) as usize)
    }

    /// Returns connected audio device addresses and the number written.
    pub fn get_connected_audio_device(
        &self,
        addrs: &mut [sys::BtdrvAddress],
    ) -> crate::Result<usize> {
        let count = addrs.len().min(0x8) as sys::s32;
        let mut total: sys::s32 = 0;
        let res = unsafe { sys::btdrvGetConnectedAudioDevice(addrs.as_mut_ptr(), count, &mut total) };
        crate::result::check(res)?;
        Ok(total.max(0) as usize)
    }

    /// Closes audio control input.
    pub fn close_audio_control_input(&self, addr: sys::BtdrvAddress) -> crate::Result<()> {
        let res = unsafe { sys::btdrvCloseAudioControlInput(addr) };
        crate::result::check(res)
    }

    /// Registers an audio control notification.
    pub fn register_audio_control_notification(
        &self,
        addr: sys::BtdrvAddress,
        event_type: u32,
    ) -> crate::Result<()> {
        let res = unsafe { sys::btdrvRegisterAudioControlNotification(addr, event_type) };
        crate::result::check(res)
    }

    /// Sends an audio control passthrough command.
    pub fn send_audio_control_passthrough_command(
        &self,
        addr: sys::BtdrvAddress,
        op_id: u32,
        state_type: u32,
    ) -> crate::Result<()> {
        let res = unsafe { sys::btdrvSendAudioControlPassthroughCommand(addr, op_id, state_type) };
        crate::result::check(res)
    }

    /// Sends an audio control absolute volume command.
    pub fn send_audio_control_set_absolute_volume_command(
        &self,
        addr: sys::BtdrvAddress,
        value: i32,
    ) -> crate::Result<()> {
        let res = unsafe { sys::btdrvSendAudioControlSetAbsoluteVolumeCommand(addr, value) };
        crate::result::check(res)
    }

    /// Returns whether manufacturing mode is active.
    pub fn is_manufacturing_mode(&self) -> crate::Result<bool> {
        get_bool(sys::btdrvIsManufacturingMode)
    }

    /// Emulates a Bluetooth crash.
    pub fn emulate_bluetooth_crash(&self, reason: sys::BtdrvFatalReason) -> crate::Result<()> {
        let res = unsafe { sys::btdrvEmulateBluetoothCrash(reason) };
        crate::result::check(res)
    }

    /// Returns the BLE channel map.
    pub fn get_ble_channel_map(&self) -> crate::Result<sys::BtdrvChannelMapList> {
        let mut out: sys::BtdrvChannelMapList = unsafe { mem::zeroed() };
        let res = unsafe { sys::btdrvGetBleChannelMap(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }
}

impl Drop for Btdrv {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `btdrv` service.
        unsafe {
            sys::btdrvExit();
        }
        OPEN.release();
    }
}
pub fn btdrv_acquire_audio_connection_state_changed_event(out_event: &mut sys::Event, autoclear: bool) -> crate::Result<()> {
    let res = unsafe { sys::btdrvAcquireAudioConnectionStateChangedEvent(out_event, autoclear) };
    crate::result::check(res)
}
pub fn btdrv_acquire_audio_control_input_state_changed_event(out_event: &mut sys::Event, autoclear: bool) -> crate::Result<()> {
    let res = unsafe { sys::btdrvAcquireAudioControlInputStateChangedEvent(out_event, autoclear) };
    crate::result::check(res)
}
pub fn btdrv_acquire_audio_event(out_event: &mut sys::Event, autoclear: bool) -> crate::Result<()> {
    let res = unsafe { sys::btdrvAcquireAudioEvent(out_event, autoclear) };
    crate::result::check(res)
}
pub fn btdrv_acquire_audio_out_buffer_available_event(audio_handle: sys::u32_, out_event: &mut sys::Event, autoclear: bool) -> crate::Result<()> {
    let res = unsafe { sys::btdrvAcquireAudioOutBufferAvailableEvent(audio_handle, out_event, autoclear) };
    crate::result::check(res)
}
pub fn btdrv_acquire_audio_out_state_changed_event(audio_handle: sys::u32_, out_event: &mut sys::Event, autoclear: bool) -> crate::Result<()> {
    let res = unsafe { sys::btdrvAcquireAudioOutStateChangedEvent(audio_handle, out_event, autoclear) };
    crate::result::check(res)
}
pub fn btdrv_add_gatt_characteristic(server_if: sys::u8_, serv_uuid: &sys::BtdrvGattAttributeUuid, char_uuid: &sys::BtdrvGattAttributeUuid, permissions: sys::u16_, property: sys::u8_) -> crate::Result<()> {
    let res = unsafe { sys::btdrvAddGattCharacteristic(server_if, serv_uuid, char_uuid, permissions, property) };
    crate::result::check(res)
}
pub fn btdrv_add_gatt_descriptor(server_if: sys::u8_, serv_uuid: &sys::BtdrvGattAttributeUuid, desc_uuid: &sys::BtdrvGattAttributeUuid, permissions: sys::u16_) -> crate::Result<()> {
    let res = unsafe { sys::btdrvAddGattDescriptor(server_if, serv_uuid, desc_uuid, permissions) };
    crate::result::check(res)
}
pub fn btdrv_add_gatt_service(server_if: sys::u8_, uuid: &sys::BtdrvGattAttributeUuid, num_handle: sys::u8_, is_primary: bool) -> crate::Result<()> {
    let res = unsafe { sys::btdrvAddGattService(server_if, uuid, num_handle, is_primary) };
    crate::result::check(res)
}
pub fn btdrv_cancel_connect_gatt_server(client_if: sys::u8_, addr: sys::BtdrvAddress, is_direct: bool) -> crate::Result<()> {
    let res = unsafe { sys::btdrvCancelConnectGattServer(client_if, addr, is_direct) };
    crate::result::check(res)
}
pub fn btdrv_circular_buffer_read(c: &mut sys::BtdrvCircularBuffer) -> *mut core::ffi::c_void {
    unsafe { sys::btdrvCircularBufferRead(c) }
}

pub fn btdrv_circular_buffer_free(c: &mut sys::BtdrvCircularBuffer) -> bool {
    unsafe { sys::btdrvCircularBufferFree(c) }
}
pub fn btdrv_configure_att_mtu(conn_id: sys::u32_, mtu: sys::u16_) -> crate::Result<()> {
    let res = unsafe { sys::btdrvConfigureAttMtu(conn_id, mtu) };
    crate::result::check(res)
}
pub fn btdrv_connect_gatt_client(server_if: sys::u8_, addr: sys::BtdrvAddress, is_direct: bool) -> crate::Result<()> {
    let res = unsafe { sys::btdrvConnectGattClient(server_if, addr, is_direct) };
    crate::result::check(res)
}
pub fn btdrv_connect_gatt_server(client_if: sys::u8_, addr: sys::BtdrvAddress, is_direct: bool, _applet_resource_user_id: sys::u64_) -> crate::Result<()> {
    let res = unsafe { sys::btdrvConnectGattServer(client_if, addr, is_direct, _applet_resource_user_id) };
    crate::result::check(res)
}
pub fn btdrv_disconnect_gatt_client(conn_id: sys::u8_, addr: sys::BtdrvAddress) -> crate::Result<()> {
    let res = unsafe { sys::btdrvDisconnectGattClient(conn_id, addr) };
    crate::result::check(res)
}
pub fn btdrv_disconnect_gatt_server(conn_id: sys::u32_) -> crate::Result<()> {
    let res = unsafe { sys::btdrvDisconnectGattServer(conn_id) };
    crate::result::check(res)
}
pub fn btdrv_enable_gatt_service(server_if: sys::u8_, uuid: &sys::BtdrvGattAttributeUuid) -> crate::Result<()> {
    let res = unsafe { sys::btdrvEnableGattService(server_if, uuid) };
    crate::result::check(res)
}
/// Gets audio event info into `buffer`.
pub fn btdrv_get_audio_event_info(
    buffer: &mut [u8],
    type_: &mut sys::BtdrvAudioEventType,
) -> crate::Result<()> {
    let res = unsafe {
        sys::btdrvGetAudioEventInfo(buffer.as_mut_ptr().cast(), buffer.len(), type_)
    };
    crate::result::check(res)
}
/// Gets BLE managed event info into `buffer`.
pub fn btdrv_get_ble_managed_event_info(
    buffer: &mut [u8],
    type_: &mut sys::BtdrvBleEventType,
) -> crate::Result<()> {
    let res = unsafe {
        sys::btdrvGetBleManagedEventInfo(buffer.as_mut_ptr().cast(), buffer.len(), type_)
    };
    crate::result::check(res)
}
/// Gets event info into `buffer`.
pub fn btdrv_get_event_info(
    buffer: &mut [u8],
    type_: &mut sys::BtdrvEventType,
) -> crate::Result<()> {
    let res = unsafe {
        sys::btdrvGetEventInfo(buffer.as_mut_ptr().cast(), buffer.len(), type_)
    };
    crate::result::check(res)
}
pub fn btdrv_get_gatt_attribute(addr: sys::BtdrvAddress, conn_id: sys::u32_) -> crate::Result<()> {
    let res = unsafe { sys::btdrvGetGattAttribute(addr, conn_id) };
    crate::result::check(res)
}
pub fn btdrv_get_gatt_first_characteristic(conn_id: sys::u32_, serv_id: &sys::BtdrvGattId, is_primary: bool, filter_uuid: &sys::BtdrvGattAttributeUuid, out_property: &mut sys::u8_, out_char_id: &mut sys::BtdrvGattId) -> crate::Result<()> {
    let res = unsafe { sys::btdrvGetGattFirstCharacteristic(conn_id, serv_id, is_primary, filter_uuid, out_property, out_char_id) };
    crate::result::check(res)
}
pub fn btdrv_get_gatt_first_descriptor(conn_id: sys::u32_, serv_id: &sys::BtdrvGattId, is_primary: bool, char_id: &sys::BtdrvGattId, filter_uuid: &sys::BtdrvGattAttributeUuid, out_desc_id: &mut sys::BtdrvGattId) -> crate::Result<()> {
    let res = unsafe { sys::btdrvGetGattFirstDescriptor(conn_id, serv_id, is_primary, char_id, filter_uuid, out_desc_id) };
    crate::result::check(res)
}
pub fn btdrv_get_gatt_next_characteristic(conn_id: sys::u32_, serv_id: &sys::BtdrvGattId, is_primary: bool, char_id: &sys::BtdrvGattId, filter_uuid: &sys::BtdrvGattAttributeUuid, out_property: &mut sys::u8_, out_char_id: &mut sys::BtdrvGattId) -> crate::Result<()> {
    let res = unsafe { sys::btdrvGetGattNextCharacteristic(conn_id, serv_id, is_primary, char_id, filter_uuid, out_property, out_char_id) };
    crate::result::check(res)
}
pub fn btdrv_get_gatt_next_descriptor(conn_id: sys::u32_, serv_id: &sys::BtdrvGattId, is_primary: bool, char_id: &sys::BtdrvGattId, desc_id: &sys::BtdrvGattId, filter_uuid: &sys::BtdrvGattAttributeUuid, out_desc_id: &mut sys::BtdrvGattId) -> crate::Result<()> {
    let res = unsafe { sys::btdrvGetGattNextDescriptor(conn_id, serv_id, is_primary, char_id, desc_id, filter_uuid, out_desc_id) };
    crate::result::check(res)
}
pub fn btdrv_get_gatt_service(conn_id: sys::u32_, uuid: &sys::BtdrvGattAttributeUuid) -> crate::Result<()> {
    let res = unsafe { sys::btdrvGetGattService(conn_id, uuid) };
    crate::result::check(res)
}
/// Gets HID event info into `buffer`.
pub fn btdrv_get_hid_event_info(
    buffer: &mut [u8],
    type_: &mut sys::BtdrvHidEventType,
) -> crate::Result<()> {
    let res = unsafe {
        sys::btdrvGetHidEventInfo(buffer.as_mut_ptr().cast(), buffer.len(), type_)
    };
    crate::result::check(res)
}
/// Gets HID report event info into `buffer`.
pub fn btdrv_get_hid_report_event_info(
    buffer: &mut [u8],
    type_: &mut sys::BtdrvHidEventType,
) -> crate::Result<()> {
    let res = unsafe {
        sys::btdrvGetHidReportEventInfo(buffer.as_mut_ptr().cast(), buffer.len(), type_)
    };
    crate::result::check(res)
}
pub fn btdrv_get_hid_report_event_info_sharedmem_addr() -> *mut core::ffi::c_void {
    unsafe { sys::btdrvGetHidReportEventInfoSharedmemAddr() }
}
pub fn btdrv_get_latest_plr(out: &mut sys::BtdrvPlrList) -> crate::Result<()> {
    let res = unsafe { sys::btdrvGetLatestPlr(out) };
    crate::result::check(res)
}
/// Gets LE HID event info into `buffer`.
pub fn btdrv_get_le_hid_event_info(
    buffer: &mut [u8],
    type_: &mut sys::BtdrvBleEventType,
) -> crate::Result<()> {
    let res = unsafe {
        sys::btdrvGetLeHidEventInfo(buffer.as_mut_ptr().cast(), buffer.len(), type_)
    };
    crate::result::check(res)
}
pub fn btdrv_get_service_session() -> *mut sys::Service {
    unsafe { sys::btdrvGetServiceSession() }
}
pub fn btdrv_initialize_ble(out_event: &mut sys::Event) -> crate::Result<()> {
    let res = unsafe { sys::btdrvInitializeBle(out_event) };
    crate::result::check(res)
}
pub fn btdrv_initialize_bluetooth(out_event: &mut sys::Event) -> crate::Result<()> {
    let res = unsafe { sys::btdrvInitializeBluetooth(out_event) };
    crate::result::check(res)
}
pub fn btdrv_initialize_hid(out_event: &mut sys::Event) -> crate::Result<()> {
    let res = unsafe { sys::btdrvInitializeHid(out_event) };
    crate::result::check(res)
}
pub fn btdrv_legacy_get_adapter_properties(properties: &mut sys::BtdrvAdapterPropertyOld) -> crate::Result<()> {
    let res = unsafe { sys::btdrvLegacyGetAdapterProperties(properties) };
    crate::result::check(res)
}
/// Gets a legacy adapter property into `buffer`.
pub fn btdrv_legacy_get_adapter_property(
    type_: sys::BtdrvBluetoothPropertyType,
    buffer: &mut [u8],
) -> crate::Result<()> {
    let res = unsafe {
        sys::btdrvLegacyGetAdapterProperty(type_, buffer.as_mut_ptr().cast(), buffer.len())
    };
    crate::result::check(res)
}
pub fn btdrv_legacy_respond_to_pin_request(addr: sys::BtdrvAddress, flag: bool, pin_code: &sys::BtdrvBluetoothPinCode, length: sys::u8_) -> crate::Result<()> {
    let res = unsafe { sys::btdrvLegacyRespondToPinRequest(addr, flag, pin_code, length) };
    crate::result::check(res)
}
/// Sets a legacy adapter property from `buffer`.
pub fn btdrv_legacy_set_adapter_property(
    type_: sys::BtdrvBluetoothPropertyType,
    buffer: &[u8],
) -> crate::Result<()> {
    let res = unsafe {
        sys::btdrvLegacySetAdapterProperty(type_, buffer.as_ptr().cast(), buffer.len())
    };
    crate::result::check(res)
}
pub fn btdrv_legacy_start_inquiry() -> crate::Result<()> {
    let res = unsafe { sys::btdrvLegacyStartInquiry() };
    crate::result::check(res)
}
pub fn btdrv_read_gatt_characteristic(connection_handle: sys::u32_, is_primary: bool, serv_id: &sys::BtdrvGattId, char_id: &sys::BtdrvGattId, auth_req: sys::u8_) -> crate::Result<()> {
    let res = unsafe { sys::btdrvReadGattCharacteristic(connection_handle, is_primary, serv_id, char_id, auth_req) };
    crate::result::check(res)
}
pub fn btdrv_read_gatt_descriptor(connection_handle: sys::u32_, is_primary: bool, serv_id: &sys::BtdrvGattId, char_id: &sys::BtdrvGattId, desc_id: &sys::BtdrvGattId, auth_req: sys::u8_) -> crate::Result<()> {
    let res = unsafe { sys::btdrvReadGattDescriptor(connection_handle, is_primary, serv_id, char_id, desc_id, auth_req) };
    crate::result::check(res)
}
pub fn btdrv_register_ble_hid_event(out_event: &mut sys::Event) -> crate::Result<()> {
    let res = unsafe { sys::btdrvRegisterBleHidEvent(out_event) };
    crate::result::check(res)
}
pub fn btdrv_register_gatt_client(uuid: &sys::BtdrvGattAttributeUuid) -> crate::Result<()> {
    let res = unsafe { sys::btdrvRegisterGattClient(uuid) };
    crate::result::check(res)
}
pub fn btdrv_register_gatt_data_path(uuid: &sys::BtdrvGattAttributeUuid) -> crate::Result<()> {
    let res = unsafe { sys::btdrvRegisterGattDataPath(uuid) };
    crate::result::check(res)
}
pub fn btdrv_register_gatt_hid_data_path(uuid: &sys::BtdrvGattAttributeUuid) -> crate::Result<()> {
    let res = unsafe { sys::btdrvRegisterGattHidDataPath(uuid) };
    crate::result::check(res)
}
pub fn btdrv_register_gatt_managed_data_path(uuid: &sys::BtdrvGattAttributeUuid) -> crate::Result<()> {
    let res = unsafe { sys::btdrvRegisterGattManagedDataPath(uuid) };
    crate::result::check(res)
}
pub fn btdrv_register_gatt_notification(connection_handle: sys::u32_, is_primary: bool, serv_id: &sys::BtdrvGattId, char_id: &sys::BtdrvGattId) -> crate::Result<()> {
    let res = unsafe { sys::btdrvRegisterGattNotification(connection_handle, is_primary, serv_id, char_id) };
    crate::result::check(res)
}
pub fn btdrv_register_gatt_server(uuid: &sys::BtdrvGattAttributeUuid) -> crate::Result<()> {
    let res = unsafe { sys::btdrvRegisterGattServer(uuid) };
    crate::result::check(res)
}
pub fn btdrv_register_hid_report_event(out_event: &mut sys::Event) -> crate::Result<()> {
    let res = unsafe { sys::btdrvRegisterHidReportEvent(out_event) };
    crate::result::check(res)
}
pub fn btdrv_unregister_all_gatt_clients() -> crate::Result<()> {
    let res = unsafe { sys::btdrvUnregisterAllGattClients() };
    crate::result::check(res)
}
pub fn btdrv_unregister_gatt_client(client_if: sys::u8_) -> crate::Result<()> {
    let res = unsafe { sys::btdrvUnregisterGattClient(client_if) };
    crate::result::check(res)
}
pub fn btdrv_unregister_gatt_data_path(uuid: &sys::BtdrvGattAttributeUuid) -> crate::Result<()> {
    let res = unsafe { sys::btdrvUnregisterGattDataPath(uuid) };
    crate::result::check(res)
}
pub fn btdrv_unregister_gatt_hid_data_path(uuid: &sys::BtdrvGattAttributeUuid) -> crate::Result<()> {
    let res = unsafe { sys::btdrvUnregisterGattHidDataPath(uuid) };
    crate::result::check(res)
}
pub fn btdrv_unregister_gatt_managed_data_path(uuid: &sys::BtdrvGattAttributeUuid) -> crate::Result<()> {
    let res = unsafe { sys::btdrvUnregisterGattManagedDataPath(uuid) };
    crate::result::check(res)
}
pub fn btdrv_unregister_gatt_notification(connection_handle: sys::u32_, is_primary: bool, serv_id: &sys::BtdrvGattId, char_id: &sys::BtdrvGattId) -> crate::Result<()> {
    let res = unsafe { sys::btdrvUnregisterGattNotification(connection_handle, is_primary, serv_id, char_id) };
    crate::result::check(res)
}
pub fn btdrv_unregister_gatt_server(server_if: sys::u8_) -> crate::Result<()> {
    let res = unsafe { sys::btdrvUnregisterGattServer(server_if) };
    crate::result::check(res)
}
/// Writes a GATT characteristic from `buffer`.
#[allow(clippy::too_many_arguments)]
pub fn btdrv_write_gatt_characteristic(
    connection_handle: sys::u32_,
    is_primary: bool,
    serv_id: &sys::BtdrvGattId,
    char_id: &sys::BtdrvGattId,
    buffer: &[u8],
    auth_req: sys::u8_,
    with_response: bool,
) -> crate::Result<()> {
    // length.
    let res = unsafe {
        sys::btdrvWriteGattCharacteristic(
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
/// Writes a GATT descriptor from `buffer`.
#[allow(clippy::too_many_arguments)]
pub fn btdrv_write_gatt_descriptor(
    connection_handle: sys::u32_,
    is_primary: bool,
    serv_id: &sys::BtdrvGattId,
    char_id: &sys::BtdrvGattId,
    desc_id: &sys::BtdrvGattId,
    buffer: &[u8],
    auth_req: sys::u8_,
) -> crate::Result<()> {
    // length.
    let res = unsafe {
        sys::btdrvWriteGattDescriptor(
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
