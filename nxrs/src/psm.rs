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
        if !OPEN.acquire() {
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

impl Psm {
    /// Gets the battery charge calibrated event.
    ///
    /// Only available on 3.0.0+.
    ///
    /// Calls `psmGetBatteryChargeCalibratedEvent`.
    pub fn battery_charge_calibrated_event(
        &self,
        autoclear: bool,
    ) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::psmGetBatteryChargeCalibratedEvent(&mut out_event, autoclear) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out_event) })
    }

    /// Gets the battery charge info event.
    ///
    /// Calls `psmGetBatteryChargeInfoEvent`.
    pub fn battery_charge_info_event(&self, autoclear: bool) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::psmGetBatteryChargeInfoEvent(&mut out_event, autoclear) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out_event) })
    }

    /// Gets the battery charge info fields.
    ///
    /// Calls `psmGetBatteryChargeInfoFields`.
    pub fn battery_charge_info_fields(&self) -> crate::Result<sys::PsmBatteryChargeInfoFields> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out_fields: sys::PsmBatteryChargeInfoFields = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::psmGetBatteryChargeInfoFields(&mut out_fields) };
        crate::result::check(res)?;
        Ok(out_fields)
    }

    /// Gets the Service object for the actual psm service session.
    ///
    /// Calls `psmGetServiceSession`.
    pub fn service_session(&self) -> *mut sys::Service {
        unsafe { sys::psmGetServiceSession() }
    }
}

/// Which battery changes signal a [`StateChangeEvent`].
///
/// A change of the battery percentage never signals it.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct StateChanges {
    /// A charger was plugged in, unplugged or changed.
    pub charger_type: bool,
    /// The power supply state changed.
    pub power_supply: bool,
    /// The battery voltage state changed.
    pub battery_voltage: bool,
}

/// An event for battery and charger changes.
///
/// Dropping it calls `psmUnbindStateChangeEvent`.
pub struct StateChangeEvent<'a> {
    raw: sys::PsmSession,
    _guard: core::marker::PhantomData<&'a Psm>,
}

impl Psm {
    /// Creates an event that signals the given `changes`.
    ///
    /// Calls `psmBindStateChangeEvent`.
    pub fn state_change_event(&self, changes: StateChanges) -> crate::Result<StateChangeEvent<'_>> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut raw: sys::PsmSession = unsafe { core::mem::zeroed() };
        // SAFETY: `raw` is writable and the psm service is open.
        let res = unsafe {
            sys::psmBindStateChangeEvent(
                &mut raw,
                changes.charger_type,
                changes.power_supply,
                changes.battery_voltage,
            )
        };
        crate::result::check(res)?;
        Ok(StateChangeEvent {
            raw,
            _guard: core::marker::PhantomData,
        })
    }
}

impl StateChangeEvent<'_> {
    /// Waits up to `timeout` nanoseconds for a change. `u64::MAX` waits forever.
    ///
    /// Calls `psmWaitStateChangeEvent`.
    pub fn wait(&mut self, timeout: u64) -> crate::Result<()> {
        // SAFETY: `raw` is a bound session.
        crate::result::check(unsafe { sys::psmWaitStateChangeEvent(&mut self.raw, timeout) })
    }
}

impl Drop for StateChangeEvent<'_> {
    fn drop(&mut self) {
        // SAFETY: this value owns the bound session.
        unsafe { sys::psmUnbindStateChangeEvent(&mut self.raw) };
    }
}
