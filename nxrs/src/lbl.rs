//! Backlight control service wrappers from `switch/services/lbl.h`.
//!
//! [`Lbl`] is an exclusive guard for the global `lbl` service.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::lbl::Lbl;
//!
//! let lbl = Lbl::open()?.expect("lbl already open");
//! let brightness = lbl.current_brightness_setting()?;
//! # let _ = brightness;
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

/// An exclusive guard for the global `lbl` service.
pub struct Lbl {
    _private: (),
}

impl Lbl {
    /// Initializes the `lbl` service.
    ///
    /// Returns `None` when another [`Lbl`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only `lbl` guard.
        let res = unsafe { sys::lblInitialize() };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Saves the current setting.
    pub fn save_current_setting(&self) -> crate::Result<()> {
        let res = unsafe { sys::lblSaveCurrentSetting() };
        crate::result::check(res)
    }

    /// Loads the current setting.
    pub fn load_current_setting(&self) -> crate::Result<()> {
        let res = unsafe { sys::lblLoadCurrentSetting() };
        crate::result::check(res)
    }

    /// Sets the current brightness setting.
    pub fn set_current_brightness_setting(&self, brightness: f32) -> crate::Result<()> {
        let res = unsafe { sys::lblSetCurrentBrightnessSetting(brightness) };
        crate::result::check(res)
    }

    /// Gets the current brightness setting.
    pub fn current_brightness_setting(&self) -> crate::Result<f32> {
        let mut out: f32 = 0.0;
        let res = unsafe { sys::lblGetCurrentBrightnessSetting(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Applies the current brightness setting to the backlight.
    pub fn apply_current_brightness_setting_to_backlight(&self) -> crate::Result<()> {
        let res = unsafe { sys::lblApplyCurrentBrightnessSettingToBacklight() };
        crate::result::check(res)
    }

    /// Gets the brightness setting applied to the backlight.
    pub fn brightness_setting_applied_to_backlight(&self) -> crate::Result<f32> {
        let mut out: f32 = 0.0;
        let res = unsafe { sys::lblGetBrightnessSettingAppliedToBacklight(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Switches the backlight on with `fade_time`.
    pub fn switch_backlight_on(&self, fade_time: u64) -> crate::Result<()> {
        let res = unsafe { sys::lblSwitchBacklightOn(fade_time) };
        crate::result::check(res)
    }

    /// Switches the backlight off with `fade_time`.
    pub fn switch_backlight_off(&self, fade_time: u64) -> crate::Result<()> {
        let res = unsafe { sys::lblSwitchBacklightOff(fade_time) };
        crate::result::check(res)
    }

    /// Gets the backlight switch status.
    pub fn backlight_switch_status(&self) -> crate::Result<sys::LblBacklightSwitchStatus> {
        let mut out: sys::LblBacklightSwitchStatus = 0;
        let res = unsafe { sys::lblGetBacklightSwitchStatus(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Enables dimming.
    pub fn enable_dimming(&self) -> crate::Result<()> {
        let res = unsafe { sys::lblEnableDimming() };
        crate::result::check(res)
    }

    /// Disables dimming.
    pub fn disable_dimming(&self) -> crate::Result<()> {
        let res = unsafe { sys::lblDisableDimming() };
        crate::result::check(res)
    }

    /// Returns whether dimming is enabled.
    pub fn is_dimming_enabled(&self) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::lblIsDimmingEnabled(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Enables auto brightness control.
    pub fn enable_auto_brightness_control(&self) -> crate::Result<()> {
        let res = unsafe { sys::lblEnableAutoBrightnessControl() };
        crate::result::check(res)
    }

    /// Disables auto brightness control.
    pub fn disable_auto_brightness_control(&self) -> crate::Result<()> {
        let res = unsafe { sys::lblDisableAutoBrightnessControl() };
        crate::result::check(res)
    }

    /// Returns whether auto brightness control is enabled.
    pub fn is_auto_brightness_control_enabled(&self) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::lblIsAutoBrightnessControlEnabled(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Sets the ambient light sensor value.
    pub fn set_ambient_light_sensor_value(&self, value: f32) -> crate::Result<()> {
        let res = unsafe { sys::lblSetAmbientLightSensorValue(value) };
        crate::result::check(res)
    }

    /// Gets the ambient light sensor value.
    ///
    /// Returns whether the value is over the limit and the value in lux.
    pub fn ambient_light_sensor_value(&self) -> crate::Result<(bool, f32)> {
        let mut over_limit = false;
        let mut lux: f32 = 0.0;
        let res = unsafe { sys::lblGetAmbientLightSensorValue(&mut over_limit, &mut lux) };
        crate::result::check(res)?;
        Ok((over_limit, lux))
    }

    /// Returns whether the ambient light sensor is available.
    pub fn is_ambient_light_sensor_available(&self) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::lblIsAmbientLightSensorAvailable(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Sets the current brightness setting for VR mode.
    pub fn set_current_brightness_setting_for_vr_mode(&self, brightness: f32) -> crate::Result<()> {
        let res = unsafe { sys::lblSetCurrentBrightnessSettingForVrMode(brightness) };
        crate::result::check(res)
    }

    /// Gets the current brightness setting for VR mode.
    pub fn current_brightness_setting_for_vr_mode(&self) -> crate::Result<f32> {
        let mut out: f32 = 0.0;
        let res = unsafe { sys::lblGetCurrentBrightnessSettingForVrMode(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Enables VR mode.
    pub fn enable_vr_mode(&self) -> crate::Result<()> {
        let res = unsafe { sys::lblEnableVrMode() };
        crate::result::check(res)
    }

    /// Disables VR mode.
    pub fn disable_vr_mode(&self) -> crate::Result<()> {
        let res = unsafe { sys::lblDisableVrMode() };
        crate::result::check(res)
    }

    /// Returns whether VR mode is enabled.
    pub fn is_vr_mode_enabled(&self) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::lblIsVrModeEnabled(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }
}

impl Drop for Lbl {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `lbl` service.
        unsafe {
            sys::lblExit();
        }
        OPEN.release();
    }
}

impl Lbl {
    /// Gets the Service object for the actual lbl service session.
    ///
    /// Calls `lblGetServiceSession`.
    pub fn service_session(&self) -> *mut sys::Service {
        unsafe { sys::lblGetServiceSession() }
    }
}
