//! Audio output devices and their volume (`IAudioDevice`).
//!
//! [`AudDev`] lists the outputs, such as the speaker and the TV.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::auddev::AudDev;
//!
//! let service = AudDev::open()?.expect("auddev is already open");
//! # drop(service);
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

/// An exclusive guard for the `auddev` service.
pub struct AudDev {
    _private: (),
}

impl AudDev {
    /// Opens the service.
    ///
    /// Returns `None` when another [`AudDev`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only guard.
        let res = unsafe { sys::auddevInitialize() };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Writes the device names and returns how many.
    pub fn list_device_names(&self, out: &mut [DeviceName]) -> crate::Result<usize> {
        let mut count = 0;
        // SAFETY: `DeviceName` has the layout of `AudioDeviceName`, and the
        // count passed to libnx is the length of `out`.
        let res = unsafe {
            sys::auddevListAudioDeviceName(
                out.as_mut_ptr().cast(),
                crate::slice_len(out),
                &mut count,
            )
        };
        crate::result::check(res)?;
        Ok(count.max(0) as usize)
    }

    /// Returns the name of the device that is playing sound.
    pub fn active_device_name(&self) -> crate::Result<DeviceName> {
        let mut out = DeviceName::default();
        // SAFETY: `out` is writable and the service is open.
        crate::result::check(unsafe { sys::auddevGetActiveAudioDeviceName(&mut out.0) })?;
        Ok(out)
    }

    /// Returns the volume of a device, where `1.0` is full volume.
    pub fn output_volume(&self, device: &DeviceName) -> crate::Result<f32> {
        let mut volume = 0.0;
        // SAFETY: both pointers are valid and the service is open.
        let res = unsafe { sys::auddevGetAudioDeviceOutputVolume(&device.0, &mut volume) };
        crate::result::check(res)?;
        Ok(volume)
    }

    /// Sets the volume of a device, where `1.0` is full volume.
    pub fn set_output_volume(&self, device: &DeviceName, volume: f32) -> crate::Result<()> {
        // SAFETY: `device` is readable and the service is open.
        crate::result::check(unsafe { sys::auddevSetAudioDeviceOutputVolume(&device.0, volume) })
    }
}

impl Drop for AudDev {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open service.
        unsafe { sys::auddevExit() };
        OPEN.release();
    }
}

/// The name of an audio output device.
#[derive(Copy, Clone)]
#[repr(transparent)]
pub struct DeviceName(sys::AudioDeviceName);

impl DeviceName {
    /// Returns the name, or `None` if it is not valid text.
    pub fn as_str(&self) -> Option<&str> {
        // SAFETY: the name is a plain byte array inside `self`.
        let bytes = unsafe {
            core::slice::from_raw_parts(
                (&raw const self.0).cast::<u8>(),
                core::mem::size_of::<sys::AudioDeviceName>(),
            )
        };
        core::ffi::CStr::from_bytes_until_nul(bytes)
            .ok()?
            .to_str()
            .ok()
    }
}

impl Default for DeviceName {
    fn default() -> Self {
        // SAFETY: zero bytes are a valid, empty name.
        Self(unsafe { core::mem::zeroed() })
    }
}
