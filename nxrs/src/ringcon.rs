//! Ring-Con wrapper from `switch/services/ringcon.h`.
//!
//! [`RingCon`] owns a libnx `RingCon` opened for a controller and closes it in
//! `Drop`. The Ring-Con must be attached to `id` when [`RingCon::open`] runs.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::ringcon::RingCon;
//!
//! let mut ring = RingCon::open(nxrs_sys::HidNpadIdType_HidNpadIdType_No1)?;
//! let (id_l, id_h) = ring.id();
//! let mut data = [nxrs_sys::RingConPollingData { data: 0, sampling_number: 0 }; 4];
//! let count = ring.polling_data(&mut data)?;
//! # let _ = (id_l, id_h, count);
//! # Ok::<(), nxrs::Error>(())
//! ```

use core::mem;
use nxrs_sys as sys;

/// An open Ring-Con.
pub struct RingCon {
    raw: sys::RingCon,
}

impl RingCon {
    /// Opens the Ring-Con attached to controller `id`.
    ///
    /// Calls `ringconCreate`. The device must be attached to `id`. The
    /// device is closed when the value is dropped.
    pub fn open(id: sys::HidNpadIdType) -> crate::Result<Self> {
        // and libnx fills the fields during create.
        let mut raw: sys::RingCon = unsafe { mem::zeroed() };
        let res = unsafe { sys::ringconCreate(&mut raw, id) };
        crate::result::check(res)?;
        Ok(Self { raw })
    }

    /// Returns the device id as a low and high 64-bit word.
    ///
    /// Calls libnx's `ringconGetId`.
    pub fn id(&mut self) -> (u64, u64) {
        let mut low = 0u64;
        let mut high = 0u64;
        unsafe { sys::nxrs_inline_ringconGetId(&mut self.raw, &mut low, &mut high) };
        (low, high)
    }

    /// Returns the device firmware version.
    ///
    /// Calls libnx's `ringconGetFwVersion`.
    pub fn fw_version(&mut self) -> sys::RingConFwVersion {
        unsafe { sys::nxrs_inline_ringconGetFwVersion(&mut self.raw) }
    }

    /// Reads pending polling data into `out`.
    ///
    /// Calls `ringconGetPollingData`. Returns the total number of entries
    /// reported by libnx. libnx writes at most `out.len()` entries.
    pub fn polling_data(
        &mut self,
        out: &mut [sys::RingConPollingData],
    ) -> crate::Result<usize> {
        let count = out.len().min(i32::MAX as usize) as sys::s32;
        let mut total: sys::s32 = 0;
        // and `total` is writable.
        let res = unsafe {
            sys::ringconGetPollingData(&mut self.raw, out.as_mut_ptr(), count, &mut total)
        };
        crate::result::check(res)?;
        Ok(total.max(0) as usize)
    }

    /// Returns the total push count for Multitask Mode.
    ///
    /// Calls libnx's `ringconGetTotalPushCount`.
    pub fn total_push_count(&mut self) -> i32 {
        unsafe { sys::nxrs_inline_ringconGetTotalPushCount(&mut self.raw) }
    }

    /// Resets the repetition counter.
    pub fn reset_rep_count(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::ringconResetRepCount(&mut self.raw) };
        crate::result::check(res)
    }

    /// Returns the raw error flag bits.
    ///
    /// Calls libnx's `ringconGetErrorFlags`.
    pub fn error_flags(&mut self) -> u32 {
        unsafe { sys::nxrs_inline_ringconGetErrorFlags(&mut self.raw) }
    }

    /// Returns `true` when `flag` is set.
    ///
    /// Calls libnx's `ringconGetErrorFlag`.
    /// `flag` is a `RingConErrorFlag` value, for example
    /// `nxrs_sys::RingConErrorFlag_RingConErrorFlag_BadUserCal`.
    pub fn has_error_flag(&mut self, flag: sys::RingConErrorFlag) -> bool {
        unsafe { sys::nxrs_inline_ringconGetErrorFlag(&mut self.raw, flag) }
    }

    /// Returns a copy of the cached manufacturer calibration.
    ///
    /// Calls libnx's `ringconGetManuCal`.
    pub fn manu_cal(&mut self) -> sys::RingConManuCal {
        let mut out: sys::RingConManuCal = unsafe { mem::zeroed() };
        unsafe { sys::nxrs_inline_ringconGetManuCal(&mut self.raw, &mut out) };
        out
    }

    /// Returns a copy of the cached user calibration.
    ///
    /// Calls libnx's `ringconGetUserCal`.
    pub fn user_cal(&mut self) -> sys::RingConUserCal {
        let mut out: sys::RingConUserCal = unsafe { mem::zeroed() };
        unsafe { sys::nxrs_inline_ringconGetUserCal(&mut self.raw, &mut out) };
        out
    }

    /// Returns the cached unknown calibration value.
    ///
    /// Calls libnx's `ringconGetUnkCal`.
    pub fn unknown_cal(&mut self) -> i16 {
        unsafe { sys::nxrs_inline_ringconGetUnkCal(&mut self.raw) }
    }

    /// Writes a user calibration to the device.
    ///
    /// Calls `ringconWriteUserCal`. Use [`RingCon::update_user_cal`]
    /// first to check the calibration value.
    pub fn write_user_cal(&mut self, cal: sys::RingConUserCal) -> crate::Result<()> {
        let res = unsafe { sys::ringconWriteUserCal(&mut self.raw, cal) };
        crate::result::check(res)
    }

    /// Checks a user calibration against the device.
    ///
    /// Calls `ringconUpdateUserCal`. The value is used by
    /// [`RingCon::write_user_cal`].
    pub fn update_user_cal(&mut self, cal: sys::RingConUserCal) -> crate::Result<()> {
        let res = unsafe { sys::ringconUpdateUserCal(&mut self.raw, cal) };
        crate::result::check(res)
    }
}

/// Low-level read commands on an open Ring-Con.
impl RingCon {
    /// Runs command `0x00020105` and returns its output. Calls
    /// `ringconCmdx00020105`.
    pub fn cmd_x00020105(&mut self) -> crate::Result<u32> {
        let mut out = 0u32;
        let res = unsafe { sys::ringconCmdx00020105(&mut self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Reads the firmware version from the device. Calls
    /// `ringconReadFwVersion`.
    pub fn read_fw_version(&mut self) -> crate::Result<sys::RingConFwVersion> {
        let mut out: sys::RingConFwVersion = unsafe { mem::zeroed() };
        let res = unsafe { sys::ringconReadFwVersion(&mut self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Reads the device id as a low and high 64-bit word. Calls
    /// `ringconReadId`.
    pub fn read_id(&mut self) -> crate::Result<(u64, u64)> {
        let mut low = 0u64;
        let mut high = 0u64;
        let res = unsafe { sys::ringconReadId(&mut self.raw, &mut low, &mut high) };
        crate::result::check(res)?;
        Ok((low, high))
    }

    /// Reads the manufacturer calibration from the device. Calls
    /// `ringconReadManuCal`.
    pub fn read_manu_cal(&mut self) -> crate::Result<sys::RingConManuCal> {
        let mut out: sys::RingConManuCal = unsafe { mem::zeroed() };
        let res = unsafe { sys::ringconReadManuCal(&mut self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Reads the repetition count and its validity flag. Calls
    /// `ringconReadRepCount`.
    pub fn read_rep_count(&mut self) -> crate::Result<(i32, sys::RingConDataValid)> {
        let mut count = 0i32;
        let mut valid: sys::RingConDataValid = 0;
        let res = unsafe {
            sys::ringconReadRepCount(&mut self.raw, &mut count, &mut valid)
        };
        crate::result::check(res)?;
        Ok((count, valid))
    }

    /// Reads the total push count and its validity flag. Calls
    /// `ringconReadTotalPushCount`.
    pub fn read_total_push_count(&mut self) -> crate::Result<(i32, sys::RingConDataValid)> {
        let mut count = 0i32;
        let mut valid: sys::RingConDataValid = 0;
        let res = unsafe {
            sys::ringconReadTotalPushCount(&mut self.raw, &mut count, &mut valid)
        };
        crate::result::check(res)?;
        Ok((count, valid))
    }

    /// Reads the unknown calibration value from the device. Calls
    /// `ringconReadUnkCal`.
    pub fn read_unknown_cal(&mut self) -> crate::Result<i16> {
        let mut out = 0i16;
        let res = unsafe { sys::ringconReadUnkCal(&mut self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Reads the user calibration from the device. Calls
    /// `ringconReadUserCal`.
    pub fn read_user_cal(&mut self) -> crate::Result<sys::RingConUserCal> {
        let mut out: sys::RingConUserCal = unsafe { mem::zeroed() };
        let res = unsafe { sys::ringconReadUserCal(&mut self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }
}

impl Drop for RingCon {
    fn drop(&mut self) {
        unsafe {
            sys::ringconClose(&mut self.raw);
        }
    }
}
