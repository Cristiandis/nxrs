//! Power state manager wrapper from `switch/services/psm.h`.
//!
//! libnx keeps one global PSM session. [`Psm`] is an exclusive guard for that
//! session: it initializes PSM on creation and exits PSM in `Drop`.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::psm::Psm;
//!
//! if let Some(psm) = Psm::open()? {
//!     let percent = psm.battery_percentage()?;
//! #   let _ = percent;
//! }
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

/// Charger type reported by PSM.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ChargerType {
    /// No charger is connected.
    Unconnected,
    /// Full supported power.
    EnoughPower,
    /// Lower power USB-PD mode.
    LowPower,
    /// No common supported USB-PD modes.
    NotSupported,
    /// A value not known to this wrapper.
    Other(u32),
}

/// Battery voltage state reported by PSM.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum BatteryVoltageState {
    /// Power state should change to shutdown.
    NeedsShutdown,
    /// Power state should change to sleep.
    NeedsSleep,
    /// Performance boost modes cannot be entered.
    NoPerformanceBoost,
    /// Everything is normal.
    Normal,
    /// A value not known to this wrapper.
    Other(u32),
}

/// An exclusive guard for the global PSM session.
pub struct Psm {
    _private: (),
}

impl Psm {
    /// Initializes PSM and returns a guard.
    ///
    /// Returns `None` when another [`Psm`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !OPEN.acquire()
        {
            return Ok(None);
        }
        // SAFETY: this process holds the only PSM guard and PSM is not open.
        let res = unsafe { sys::psmInitialize() };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Returns the battery charge percentage.
    pub fn battery_percentage(&self) -> crate::Result<u32> {
        let mut out = 0;
        let res = unsafe { sys::psmGetBatteryChargePercentage(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns the battery charge percentage as a raw percent value.
    pub fn raw_battery_percentage(&self) -> crate::Result<f64> {
        let mut out = 0.0;
        let res = unsafe { sys::psmGetRawBatteryChargePercentage(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns the battery age percentage.
    pub fn battery_age_percentage(&self) -> crate::Result<f64> {
        let mut out = 0.0;
        let res = unsafe { sys::psmGetBatteryAgePercentage(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns the charger type.
    pub fn charger_type(&self) -> crate::Result<ChargerType> {
        let mut raw: sys::PsmChargerType = 0;
        let res = unsafe { sys::psmGetChargerType(&mut raw) };
        crate::result::check(res)?;
        Ok(match raw {
            sys::PsmChargerType_PsmChargerType_Unconnected => ChargerType::Unconnected,
            sys::PsmChargerType_PsmChargerType_EnoughPower => ChargerType::EnoughPower,
            sys::PsmChargerType_PsmChargerType_LowPower => ChargerType::LowPower,
            sys::PsmChargerType_PsmChargerType_NotSupported => ChargerType::NotSupported,
            other => ChargerType::Other(other),
        })
    }

    /// Returns the battery voltage state.
    pub fn battery_voltage_state(&self) -> crate::Result<BatteryVoltageState> {
        let mut raw: sys::PsmBatteryVoltageState = 0;
        let res = unsafe { sys::psmGetBatteryVoltageState(&mut raw) };
        crate::result::check(res)?;
        Ok(match raw {
            sys::PsmBatteryVoltageState_PsmBatteryVoltageState_NeedsShutdown => {
                BatteryVoltageState::NeedsShutdown
            }
            sys::PsmBatteryVoltageState_PsmBatteryVoltageState_NeedsSleep => {
                BatteryVoltageState::NeedsSleep
            }
            sys::PsmBatteryVoltageState_PsmBatteryVoltageState_NoPerformanceBoost => {
                BatteryVoltageState::NoPerformanceBoost
            }
            sys::PsmBatteryVoltageState_PsmBatteryVoltageState_Normal => {
                BatteryVoltageState::Normal
            }
            other => BatteryVoltageState::Other(other),
        })
    }

    /// Returns `true` when battery charging is enabled.
    pub fn is_battery_charging_enabled(&self) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::psmIsBatteryChargingEnabled(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns `true` when enough power is supplied.
    pub fn is_enough_power_supplied(&self) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::psmIsEnoughPowerSupplied(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Enables battery charging.
    pub fn enable_battery_charging(&self) -> crate::Result<()> {
        let res = unsafe { sys::psmEnableBatteryCharging() };
        crate::result::check(res)
    }

    /// Disables battery charging.
    pub fn disable_battery_charging(&self) -> crate::Result<()> {
        let res = unsafe { sys::psmDisableBatteryCharging() };
        crate::result::check(res)
    }

    /// Enables enough power charge emulation.
    pub fn enable_enough_power_charge_emulation(&self) -> crate::Result<()> {
        let res = unsafe { sys::psmEnableEnoughPowerChargeEmulation() };
        crate::result::check(res)
    }

    /// Disables enough power charge emulation.
    pub fn disable_enough_power_charge_emulation(&self) -> crate::Result<()> {
        let res = unsafe { sys::psmDisableEnoughPowerChargeEmulation() };
        crate::result::check(res)
    }

    /// Enables fast battery charging.
    pub fn enable_fast_battery_charging(&self) -> crate::Result<()> {
        let res = unsafe { sys::psmEnableFastBatteryCharging() };
        crate::result::check(res)
    }

    /// Disables fast battery charging.
    pub fn disable_fast_battery_charging(&self) -> crate::Result<()> {
        let res = unsafe { sys::psmDisableFastBatteryCharging() };
        crate::result::check(res)
    }

    /// Acquires the controller power supply.
    pub fn acquire_controller_power_supply(&self) -> crate::Result<()> {
        let res = unsafe { sys::psmAcquireControllerPowerSupply() };
        crate::result::check(res)
    }

    /// Releases the controller power supply.
    pub fn release_controller_power_supply(&self) -> crate::Result<()> {
        let res = unsafe { sys::psmReleaseControllerPowerSupply() };
        crate::result::check(res)
    }
}

impl Drop for Psm {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open PSM session.
        unsafe {
            sys::psmExit();
        }
        OPEN.release();
    }
}
pub fn psm_bind_state_change_event(s: &mut sys::PsmSession, _charger_type: bool, _power_supply: bool, _battery_voltage: bool) -> crate::Result<()> {
    let res = unsafe { sys::psmBindStateChangeEvent(s, _charger_type, _power_supply, _battery_voltage) };
    crate::result::check(res)
}
pub fn psm_get_battery_charge_calibrated_event(out_event: &mut sys::Event, autoclear: bool) -> crate::Result<()> {
    let res = unsafe { sys::psmGetBatteryChargeCalibratedEvent(out_event, autoclear) };
    crate::result::check(res)
}
pub fn psm_get_battery_charge_info_event(out_event: &mut sys::Event, autoclear: bool) -> crate::Result<()> {
    let res = unsafe { sys::psmGetBatteryChargeInfoEvent(out_event, autoclear) };
    crate::result::check(res)
}
pub fn psm_get_battery_charge_info_fields(out_fields: &mut sys::PsmBatteryChargeInfoFields) -> crate::Result<()> {
    let res = unsafe { sys::psmGetBatteryChargeInfoFields(out_fields) };
    crate::result::check(res)
}
pub fn psm_get_service_session() -> *mut sys::Service {
    unsafe { sys::psmGetServiceSession() }
}
pub fn psm_unbind_state_change_event(s: &mut sys::PsmSession) -> crate::Result<()> {
    let res = unsafe { sys::psmUnbindStateChangeEvent(s) };
    crate::result::check(res)
}
pub fn psm_wait_state_change_event(s: &mut sys::PsmSession, timeout: sys::u64_) -> crate::Result<()> {
    let res = unsafe { sys::psmWaitStateChangeEvent(s, timeout) };
    crate::result::check(res)
}
