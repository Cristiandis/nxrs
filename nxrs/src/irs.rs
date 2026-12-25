//! IR sensor service wrappers from `switch/services/irs.h`.
//!
//! [`Irs`] is an exclusive guard for the global `irs` service.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::irs::Irs;
//!
//! let irs = Irs::open()?.expect("irs already open");
//! let handle = irs.get_ir_camera_handle(nxrs_sys::HidNpadIdType_HidNpadIdType_Handheld)?;
//! let status = irs.get_ir_camera_status(handle)?;
//! # let _ = status;
//! # Ok::<(), nxrs::Error>(())
//! ```

use core::mem;
use crate::guard::Guard;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

/// An exclusive guard for the global `irs` service.
pub struct Irs {
    _private: (),
}

impl Irs {
    /// Initializes the `irs` service.
    ///
    /// Returns `None` when another [`Irs`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !OPEN.acquire()
        {
            return Ok(None);
        }
        // SAFETY: this process holds the only `irs` guard.
        let res = unsafe { sys::irsInitialize() };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Gets the IR camera handle for controller `id`.
    pub fn get_ir_camera_handle(
        &self,
        id: sys::HidNpadIdType,
    ) -> crate::Result<sys::IrsIrCameraHandle> {
        let mut handle: sys::IrsIrCameraHandle = unsafe { mem::zeroed() };
        let res = unsafe { sys::irsGetIrCameraHandle(&mut handle, id) };
        crate::result::check(res)?;
        Ok(handle)
    }

    /// Gets the IR camera status.
    pub fn get_ir_camera_status(
        &self,
        handle: sys::IrsIrCameraHandle,
    ) -> crate::Result<sys::IrsIrCameraStatus> {
        let mut out: sys::IrsIrCameraStatus = 0;
        let res = unsafe { sys::irsGetIrCameraStatus(handle, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns whether a firmware update is needed.
    pub fn check_firmware_update_necessity(
        &self,
        handle: sys::IrsIrCameraHandle,
    ) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::irsCheckFirmwareUpdateNecessity(handle, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the image processor status.
    pub fn get_image_processor_status(
        &self,
        handle: sys::IrsIrCameraHandle,
    ) -> crate::Result<sys::IrsImageProcessorStatus> {
        let mut out: sys::IrsImageProcessorStatus = 0;
        let res = unsafe { sys::irsGetImageProcessorStatus(handle, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Stops the image processor.
    pub fn stop_image_processor(&self, handle: sys::IrsIrCameraHandle) -> crate::Result<()> {
        let res = unsafe { sys::irsStopImageProcessor(handle) };
        crate::result::check(res)
    }

    /// Stops the image processor asynchronously.
    pub fn stop_image_processor_async(
        &self,
        handle: sys::IrsIrCameraHandle,
    ) -> crate::Result<()> {
        let res = unsafe { sys::irsStopImageProcessorAsync(handle) };
        crate::result::check(res)
    }

    /// Runs the moment processor.
    pub fn run_moment_processor(
        &self,
        handle: sys::IrsIrCameraHandle,
        config: &sys::IrsMomentProcessorConfig,
    ) -> crate::Result<()> {
        let res = unsafe { sys::irsRunMomentProcessor(handle, config) };
        crate::result::check(res)
    }

    /// Gets moment processor states into `states`.
    ///
    /// Returns the total number of output entries.
    pub fn get_moment_processor_states(
        &self,
        handle: sys::IrsIrCameraHandle,
        states: &mut [sys::IrsMomentProcessorState],
    ) -> crate::Result<usize> {
        let count = states.len().min(i32::MAX as usize) as sys::s32;
        let mut total: sys::s32 = 0;
        // writable, and the `irs` guard is open.
        let res = unsafe {
            sys::irsGetMomentProcessorStates(
                handle,
                states.as_mut_ptr(),
                count,
                &mut total,
            )
        };
        crate::result::check(res)?;
        Ok(total.max(0) as usize)
    }

    /// Runs the clustering processor.
    pub fn run_clustering_processor(
        &self,
        handle: sys::IrsIrCameraHandle,
        config: &sys::IrsClusteringProcessorConfig,
    ) -> crate::Result<()> {
        let res = unsafe { sys::irsRunClusteringProcessor(handle, config) };
        crate::result::check(res)
    }

    /// Gets clustering processor states into `states`.
    ///
    /// Returns the total number of output entries.
    pub fn get_clustering_processor_states(
        &self,
        handle: sys::IrsIrCameraHandle,
        states: &mut [sys::IrsClusteringProcessorState],
    ) -> crate::Result<usize> {
        let count = states.len().min(i32::MAX as usize) as sys::s32;
        let mut total: sys::s32 = 0;
        // writable, and the `irs` guard is open.
        let res = unsafe {
            sys::irsGetClusteringProcessorStates(
                handle,
                states.as_mut_ptr(),
                count,
                &mut total,
            )
        };
        crate::result::check(res)?;
        Ok(total.max(0) as usize)
    }

    /// Runs the image transfer processor with work buffer size `size`.
    pub fn run_image_transfer_processor(
        &self,
        handle: sys::IrsIrCameraHandle,
        config: &sys::IrsImageTransferProcessorConfig,
        size: usize,
    ) -> crate::Result<()> {
        let res = unsafe { sys::irsRunImageTransferProcessor(handle, config, size) };
        crate::result::check(res)
    }

    /// Runs the extended image transfer processor with work buffer size
    /// `size`.
    pub fn run_image_transfer_ex_processor(
        &self,
        handle: sys::IrsIrCameraHandle,
        config: &sys::IrsImageTransferProcessorExConfig,
        size: usize,
    ) -> crate::Result<()> {
        let res = unsafe { sys::irsRunImageTransferExProcessor(handle, config, size) };
        crate::result::check(res)
    }

    /// Gets the image transfer processor state into `buffer`.
    pub fn get_image_transfer_processor_state(
        &self,
        handle: sys::IrsIrCameraHandle,
        buffer: &mut [u8],
    ) -> crate::Result<sys::IrsImageTransferProcessorState> {
        let mut state: sys::IrsImageTransferProcessorState = unsafe { mem::zeroed() };
        // and the `irs` guard is open.
        let res = unsafe {
            sys::irsGetImageTransferProcessorState(
                handle,
                buffer.as_mut_ptr().cast(),
                buffer.len(),
                &mut state,
            )
        };
        crate::result::check(res)?;
        Ok(state)
    }

    /// Runs the pointing processor.
    pub fn run_pointing_processor(&self, handle: sys::IrsIrCameraHandle) -> crate::Result<()> {
        let res = unsafe { sys::irsRunPointingProcessor(handle) };
        crate::result::check(res)
    }

    /// Gets pointing processor marker states into `states`.
    ///
    /// Returns the total number of output entries.
    pub fn get_pointing_processor_marker_states(
        &self,
        handle: sys::IrsIrCameraHandle,
        states: &mut [sys::IrsPointingProcessorMarkerState],
    ) -> crate::Result<usize> {
        let count = states.len().min(i32::MAX as usize) as sys::s32;
        let mut total: sys::s32 = 0;
        // writable, and the `irs` guard is open.
        let res = unsafe {
            sys::irsGetPointingProcessorMarkerStates(
                handle,
                states.as_mut_ptr(),
                count,
                &mut total,
            )
        };
        crate::result::check(res)?;
        Ok(total.max(0) as usize)
    }

    /// Gets pointing processor states into `states`.
    ///
    /// Returns the total number of output entries.
    pub fn get_pointing_processor_states(
        &self,
        handle: sys::IrsIrCameraHandle,
        states: &mut [sys::IrsPointingProcessorState],
    ) -> crate::Result<usize> {
        let count = states.len().min(i32::MAX as usize) as sys::s32;
        let mut total: sys::s32 = 0;
        // writable, and the `irs` guard is open.
        let res = unsafe {
            sys::irsGetPointingProcessorStates(
                handle,
                states.as_mut_ptr(),
                count,
                &mut total,
            )
        };
        crate::result::check(res)?;
        Ok(total.max(0) as usize)
    }

    /// Runs the TeraPlugin processor.
    pub fn run_tera_plugin_processor(
        &self,
        handle: sys::IrsIrCameraHandle,
        config: &sys::IrsTeraPluginProcessorConfig,
    ) -> crate::Result<()> {
        let res = unsafe { sys::irsRunTeraPluginProcessor(handle, config) };
        crate::result::check(res)
    }

    /// Gets filtered TeraPlugin processor states into `states`.
    ///
    /// Returns the total number of output entries.
    pub fn get_tera_plugin_processor_states(
        &self,
        handle: sys::IrsIrCameraHandle,
        states: &mut [sys::IrsTeraPluginProcessorState],
        sampling_number: i64,
        prefix_data: u32,
        prefix_bitcount: u32,
    ) -> crate::Result<usize> {
        let count = states.len().min(i32::MAX as usize) as sys::s32;
        let mut total: sys::s32 = 0;
        // writable, and the `irs` guard is open.
        let res = unsafe {
            sys::irsGetTeraPluginProcessorStates(
                handle,
                states.as_mut_ptr(),
                count,
                sampling_number,
                prefix_data,
                prefix_bitcount,
                &mut total,
            )
        };
        crate::result::check(res)?;
        Ok(total.max(0) as usize)
    }

    /// Runs the IR LED processor.
    pub fn run_ir_led_processor(
        &self,
        handle: sys::IrsIrCameraHandle,
        config: &sys::IrsIrLedProcessorConfig,
    ) -> crate::Result<()> {
        let res = unsafe { sys::irsRunIrLedProcessor(handle, config) };
        crate::result::check(res)
    }

    /// Runs the adaptive clustering processor.
    pub fn run_adaptive_clustering_processor(
        &self,
        handle: sys::IrsIrCameraHandle,
        config: &sys::IrsAdaptiveClusteringProcessorConfig,
    ) -> crate::Result<()> {
        let res = unsafe { sys::irsRunAdaptiveClusteringProcessor(handle, config) };
        crate::result::check(res)
    }

    /// Runs hand analysis.
    pub fn run_hand_analysis(
        &self,
        handle: sys::IrsIrCameraHandle,
        config: &sys::IrsHandAnalysisConfig,
    ) -> crate::Result<()> {
        let res = unsafe { sys::irsRunHandAnalysis(handle, config) };
        crate::result::check(res)
    }

    /// Gets the default moment processor config.
    pub fn moment_processor_default_config(&self) -> sys::IrsMomentProcessorConfig {
        let mut config: sys::IrsMomentProcessorConfig = unsafe { mem::zeroed() };
        unsafe { sys::irsGetMomentProcessorDefaultConfig(&mut config) };
        config
    }

    /// Gets the default clustering processor config.
    pub fn clustering_processor_default_config(&self) -> sys::IrsClusteringProcessorConfig {
        let mut config: sys::IrsClusteringProcessorConfig = unsafe { mem::zeroed() };
        unsafe { sys::irsGetClusteringProcessorDefaultConfig(&mut config) };
        config
    }

    /// Gets the default image transfer processor config.
    pub fn default_image_transfer_processor_config(
        &self,
    ) -> sys::IrsImageTransferProcessorConfig {
        let mut config: sys::IrsImageTransferProcessorConfig = unsafe { mem::zeroed() };
        unsafe { sys::irsGetDefaultImageTransferProcessorConfig(&mut config) };
        config
    }

    /// Gets the default extended image transfer processor config.
    pub fn default_image_transfer_processor_ex_config(
        &self,
    ) -> sys::IrsImageTransferProcessorExConfig {
        let mut config: sys::IrsImageTransferProcessorExConfig =
            unsafe { mem::zeroed() };
        unsafe { sys::irsGetDefaultImageTransferProcessorExConfig(&mut config) };
        config
    }

    /// Gets the default IR LED processor config.
    pub fn default_ir_led_processor_config(&self) -> sys::IrsIrLedProcessorConfig {
        let mut config: sys::IrsIrLedProcessorConfig = unsafe { mem::zeroed() };
        unsafe { sys::nxrs_inline_irsGetIrLedProcessorDefaultConfig(&mut config) };
        config
    }
}

impl Drop for Irs {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `irs` service.
        unsafe {
            sys::irsExit();
        }
        OPEN.release();
    }
}

/// Calculates a moment statistic from a region of `state`.
pub fn calculate_moment_region_statistic(
    state: &sys::IrsMomentProcessorState,
    rect: sys::IrsRect,
    region_x: i32,
    region_y: i32,
    region_width: i32,
    region_height: i32,
) -> sys::IrsMomentStatistic {
    unsafe {
        sys::irsCalculateMomentRegionStatistic(
            state,
            rect,
            region_x,
            region_y,
            region_width,
            region_height,
        )
    }
}
pub fn irs_get_service_session() -> *mut sys::Service {
    unsafe { sys::irsGetServiceSession() }
}
pub fn irs_get_sharedmem_addr() -> *mut core::ffi::c_void {
    unsafe { sys::irsGetSharedmemAddr() }
}
