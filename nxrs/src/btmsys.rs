//! Bluetooth system service wrappers from `switch/services/btmsys.h`.
//!
//! [`Btmsys`] is an exclusive guard for the global `btmsys` service.
//! Events that the service hands out are returned as owned
//! [`Event`](crate::sync::Event) values.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::btmsys::Btmsys;
//!
//! let btm = Btmsys::open()?.expect("btmsys already open");
//! let radio = btm.radio_on_off()?;
//! # let _ = radio;
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

/// An exclusive guard for the global `btmsys` service.
pub struct Btmsys {
    _private: (),
}

impl Btmsys {
    /// Initializes the `btmsys` service.
    ///
    /// Returns `None` when another [`Btmsys`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only `btmsys` guard.
        let res = unsafe { sys::btmsysInitialize() };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Starts gamepad pairing.
    pub fn start_gamepad_pairing(&self) -> crate::Result<()> {
        let res = unsafe { sys::btmsysStartGamepadPairing() };
        crate::result::check(res)
    }

    /// Cancels gamepad pairing.
    pub fn cancel_gamepad_pairing(&self) -> crate::Result<()> {
        let res = unsafe { sys::btmsysCancelGamepadPairing() };
        crate::result::check(res)
    }

    /// Clears the gamepad pairing database.
    pub fn clear_gamepad_pairing_database(&self) -> crate::Result<()> {
        let res = unsafe { sys::btmsysClearGamepadPairingDatabase() };
        crate::result::check(res)
    }

    /// Gets the paired gamepad count.
    pub fn paired_gamepad_count(&self) -> crate::Result<u8> {
        let mut out: u8 = 0;
        let res = unsafe { sys::btmsysGetPairedGamepadCount(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Enables the radio.
    pub fn enable_radio(&self) -> crate::Result<()> {
        let res = unsafe { sys::btmsysEnableRadio() };
        crate::result::check(res)
    }

    /// Disables the radio.
    pub fn disable_radio(&self) -> crate::Result<()> {
        let res = unsafe { sys::btmsysDisableRadio() };
        crate::result::check(res)
    }

    /// Returns whether the radio is on.
    pub fn radio_on_off(&self) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::btmsysGetRadioOnOff(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns whether gamepad pairing has started.
    pub fn is_gamepad_pairing_started(&self) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::btmsysIsGamepadPairingStarted(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Starts audio device discovery.
    pub fn start_audio_device_discovery(&self) -> crate::Result<()> {
        let res = unsafe { sys::btmsysStartAudioDeviceDiscovery() };
        crate::result::check(res)
    }

    /// Stops audio device discovery.
    pub fn stop_audio_device_discovery(&self) -> crate::Result<()> {
        let res = unsafe { sys::btmsysStopAudioDeviceDiscovery() };
        crate::result::check(res)
    }

    /// Returns whether audio device discovery is active.
    pub fn is_discovering_audio_device(&self) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::btmsysIsDiscoveryingAudioDevice(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets discovered audio devices.
    ///
    /// Returns the total number of output entries.
    pub fn discovered_audio_devices(
        &self,
        out: &mut [sys::BtmAudioDevice],
    ) -> crate::Result<usize> {
        let count = out.len().min(i32::MAX as usize) as i32;
        let mut total: i32 = 0;
        let res =
            unsafe { sys::btmsysGetDiscoveredAudioDevice(out.as_mut_ptr(), count, &mut total) };
        crate::result::check(res)?;
        Ok(total.max(0) as usize)
    }

    /// Connects an audio device.
    pub fn connect_audio_device(&self, addr: sys::BtdrvAddress) -> crate::Result<()> {
        let res = unsafe { sys::btmsysConnectAudioDevice(addr) };
        crate::result::check(res)
    }

    /// Returns whether an audio device is connecting.
    pub fn is_connecting_audio_device(&self) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::btmsysIsConnectingAudioDevice(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets connected audio devices.
    ///
    /// Returns the total number of output entries.
    pub fn connected_audio_devices(&self, out: &mut [sys::BtmAudioDevice]) -> crate::Result<usize> {
        let count = out.len().min(i32::MAX as usize) as i32;
        let mut total: i32 = 0;
        let res =
            unsafe { sys::btmsysGetConnectedAudioDevices(out.as_mut_ptr(), count, &mut total) };
        crate::result::check(res)?;
        Ok(total.max(0) as usize)
    }

    /// Disconnects an audio device.
    pub fn disconnect_audio_device(&self, addr: sys::BtdrvAddress) -> crate::Result<()> {
        let res = unsafe { sys::btmsysDisconnectAudioDevice(addr) };
        crate::result::check(res)
    }

    /// Gets paired audio devices.
    ///
    /// Returns the total number of output entries.
    pub fn paired_audio_devices(&self, out: &mut [sys::BtmAudioDevice]) -> crate::Result<usize> {
        let count = out.len().min(i32::MAX as usize) as i32;
        let mut total: i32 = 0;
        let res = unsafe { sys::btmsysGetPairedAudioDevices(out.as_mut_ptr(), count, &mut total) };
        crate::result::check(res)?;
        Ok(total.max(0) as usize)
    }

    /// Removes an audio device pairing.
    pub fn remove_audio_device_pairing(&self, addr: sys::BtdrvAddress) -> crate::Result<()> {
        let res = unsafe { sys::btmsysRemoveAudioDevicePairing(addr) };
        crate::result::check(res)
    }

    /// Requests audio device connection rejection.
    pub fn request_audio_device_connection_rejection(&self) -> crate::Result<()> {
        let res = unsafe { sys::btmsysRequestAudioDeviceConnectionRejection() };
        crate::result::check(res)
    }

    /// Cancels audio device connection rejection.
    pub fn cancel_audio_device_connection_rejection(&self) -> crate::Result<()> {
        let res = unsafe { sys::btmsysCancelAudioDeviceConnectionRejection() };
        crate::result::check(res)
    }
}

impl Drop for Btmsys {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `btmsys` service.
        unsafe {
            sys::btmsysExit();
        }
        OPEN.release();
    }
}

/// Gets the Service object for the actual btm:sys service session. This object must be closed
/// by the user once finished using cmds with this.
///
/// Calls `btmsysGetServiceSession`.
pub fn open_service_session() -> crate::Result<sys::Service> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut raw: sys::Service = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::btmsysGetServiceSession(&mut raw) };
    crate::result::check(res)?;
    Ok(raw)
}

impl Btmsys {
    /// Acquires the audio device connection event.
    ///
    /// Only available on 13.0.0+.
    ///
    /// Calls `btmsysAcquireAudioDeviceConnectionEvent`.
    pub fn acquire_audio_device_connection_event(&self) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::btmsysAcquireAudioDeviceConnectionEvent(&mut out_event) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out_event) })
    }

    /// Acquires the gamepad pairing event.
    ///
    /// Only available on 3.0.0+.
    ///
    /// Calls `btmsysAcquireGamepadPairingEvent`.
    pub fn acquire_gamepad_pairing_event(&self) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::btmsysAcquireGamepadPairingEvent(&mut out_event) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out_event) })
    }

    /// Acquires the paired audio device info changed event.
    ///
    /// Only available on 13.0.0+.
    ///
    /// Calls `btmsysAcquirePairedAudioDeviceInfoChangedEvent`.
    pub fn acquire_paired_audio_device_info_changed_event(
        &self,
    ) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::btmsysAcquirePairedAudioDeviceInfoChangedEvent(&mut out_event) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out_event) })
    }

    /// Acquires the radio event.
    ///
    /// Only available on 3.0.0+.
    ///
    /// Calls `btmsysAcquireRadioEvent`.
    pub fn acquire_radio_event(&self) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::btmsysAcquireRadioEvent(&mut out_event) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out_event) })
    }

    /// Gets the Service object for IBtmSystemCore.
    ///
    /// Calls `btmsysGetServiceSession_IBtmSystemCore`.
    pub fn service_session_i_btm_system_core(&self) -> *mut sys::Service {
        unsafe { sys::btmsysGetServiceSession_IBtmSystemCore() }
    }
}
