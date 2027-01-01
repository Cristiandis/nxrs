//! Display service wrapper from `switch/services/vi.h`.
//!
//! [`Vi`] is an exclusive guard for the global `vi` service. Use it to open
//! the default display and create layers. Layers and displays close in `Drop`.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::vi::{ServiceType, Vi};
//!
//! if let Some(vi) = Vi::open(ServiceType::Application)? {
//!     let mut display = vi.open_default_display()?;
//!     let (width, height) = display.resolution()?;
//! #   let _ = (width, height);
//! }
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use core::mem;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

/// The VI service type to initialize.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ServiceType {
    /// Default service type.
    Default,
    /// Application service type.
    Application,
    /// System service type.
    System,
    /// Manager service type.
    Manager,
}

/// Layer scaling modes.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ScalingMode {
    /// No scaling.
    None,
    /// Fit to the layer.
    FitToLayer,
    /// Preserve aspect ratio.
    PreserveAspectRatio,
}

/// Display power states.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum PowerState {
    /// Screen is off.
    Off,
    /// Screen is on but not scanning content.
    NotScanning,
    /// Screen is on.
    On,
}

impl PowerState {
    fn raw(self) -> sys::ViPowerState {
        match self {
            PowerState::Off => sys::ViPowerState_ViPowerState_Off,
            PowerState::NotScanning => sys::ViPowerState_ViPowerState_NotScanning,
            PowerState::On => sys::ViPowerState_ViPowerState_On,
        }
    }
}

impl ScalingMode {
    fn raw(self) -> sys::ViScalingMode {
        match self {
            ScalingMode::None => sys::ViScalingMode_ViScalingMode_None,
            ScalingMode::FitToLayer => sys::ViScalingMode_ViScalingMode_FitToLayer,
            ScalingMode::PreserveAspectRatio => {
                sys::ViScalingMode_ViScalingMode_PreserveAspectRatio
            }
        }
    }
}

/// An exclusive guard for the global VI service.
pub struct Vi {
    _private: (),
}

impl Vi {
    /// Initializes VI and returns a guard.
    ///
    /// Returns `None` when another [`Vi`] guard is already alive.
    pub fn open(service_type: ServiceType) -> crate::Result<Option<Self>> {
        if !OPEN.acquire() {
            return Ok(None);
        }
        let raw_type = match service_type {
            ServiceType::Default => sys::ViServiceType_ViServiceType_Default,
            ServiceType::Application => sys::ViServiceType_ViServiceType_Application,
            ServiceType::System => sys::ViServiceType_ViServiceType_System,
            ServiceType::Manager => sys::ViServiceType_ViServiceType_Manager,
        };
        // SAFETY: this process holds the only VI guard.
        let res = unsafe { sys::viInitialize(raw_type) };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Opens the display named `Default`.
    pub fn open_default_display(&self) -> crate::Result<Display> {
        let mut raw: sys::ViDisplay = unsafe { mem::zeroed() };
        let res = unsafe { sys::viOpenDisplay(c"Default".as_ptr(), &mut raw) };
        crate::result::check(res)?;
        Ok(Display { raw })
    }
}

impl Drop for Vi {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open VI service.
        unsafe {
            sys::viExit();
        }
        OPEN.release();
    }
}

/// An open VI display.
///
/// `Drop` closes the display with `viCloseDisplay`.
pub struct Display {
    raw: sys::ViDisplay,
}

impl Display {
    /// Returns the display resolution in pixels.
    pub fn resolution(&mut self) -> crate::Result<(i32, i32)> {
        let mut width = 0;
        let mut height = 0;
        let res = unsafe { sys::viGetDisplayResolution(&mut self.raw, &mut width, &mut height) };
        crate::result::check(res)?;
        Ok((width, height))
    }

    /// Returns the display logical resolution in pixels.
    pub fn logical_resolution(&mut self) -> crate::Result<(i32, i32)> {
        let mut width = 0;
        let mut height = 0;
        let res =
            unsafe { sys::viGetDisplayLogicalResolution(&mut self.raw, &mut width, &mut height) };
        crate::result::check(res)?;
        Ok((width, height))
    }

    /// Creates a layer on this display.
    ///
    /// Calls `viCreateLayer`. The returned layer closes itself in `Drop`.
    pub fn create_layer(&mut self) -> crate::Result<Layer> {
        let mut raw: sys::ViLayer = unsafe { mem::zeroed() };
        let res = unsafe { sys::viCreateLayer(&self.raw, &mut raw) };
        crate::result::check(res)?;
        Ok(Layer { raw })
    }
}

impl Drop for Display {
    fn drop(&mut self) {
        unsafe {
            let _ = sys::viCloseDisplay(&mut self.raw);
        }
    }
}

/// An open VI layer.
///
/// `Drop` closes the layer with `viCloseLayer`.
pub struct Layer {
    raw: sys::ViLayer,
}

impl Layer {
    /// Sets the layer size in pixels.
    pub fn set_size(&mut self, width: i32, height: i32) -> crate::Result<()> {
        let res =
            unsafe { sys::viSetLayerSize(&mut self.raw, width as sys::s32, height as sys::s32) };
        crate::result::check(res)
    }

    /// Sets the layer Z order.
    pub fn set_z(&mut self, z: i32) -> crate::Result<()> {
        let res = unsafe { sys::viSetLayerZ(&mut self.raw, z as sys::s32) };
        crate::result::check(res)
    }

    /// Sets the layer position.
    pub fn set_position(&mut self, x: f32, y: f32) -> crate::Result<()> {
        let res = unsafe { sys::viSetLayerPosition(&mut self.raw, x, y) };
        crate::result::check(res)
    }

    /// Sets the layer scaling mode.
    pub fn set_scaling_mode(&mut self, mode: ScalingMode) -> crate::Result<()> {
        let res = unsafe { sys::viSetLayerScalingMode(&mut self.raw, mode.raw()) };
        crate::result::check(res)
    }
}

impl Drop for Layer {
    fn drop(&mut self) {
        unsafe {
            let _ = sys::viCloseLayer(&mut self.raw);
        }
    }
}

impl Display {
    /// Sets the display magnification rectangle.
    pub fn set_magnification(
        &mut self,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::viSetDisplayMagnification(
                &mut self.raw,
                x as sys::s32,
                y as sys::s32,
                width as sys::s32,
                height as sys::s32,
            )
        };
        crate::result::check(res)
    }

    /// Sets the display power state.
    pub fn set_power_state(&mut self, state: PowerState) -> crate::Result<()> {
        let res = unsafe { sys::viSetDisplayPowerState(&mut self.raw, state.raw()) };
        crate::result::check(res)
    }

    /// Sets the display alpha.
    pub fn set_alpha(&mut self, alpha: f32) -> crate::Result<()> {
        let res = unsafe { sys::viSetDisplayAlpha(&mut self.raw, alpha) };
        crate::result::check(res)
    }

    /// Returns the minimum Z order for this display.
    pub fn z_order_count_min(&mut self) -> crate::Result<i32> {
        let mut z: sys::s32 = 0;
        let res = unsafe { sys::viGetZOrderCountMin(&mut self.raw, &mut z) };
        crate::result::check(res)?;
        Ok(z as i32)
    }

    /// Returns the maximum Z order for this display.
    pub fn z_order_count_max(&mut self) -> crate::Result<i32> {
        let mut z: sys::s32 = 0;
        let res = unsafe { sys::viGetZOrderCountMax(&mut self.raw, &mut z) };
        crate::result::check(res)?;
        Ok(z as i32)
    }
}

/// Sets whether VI content is visible.
pub fn set_content_visibility(visible: bool) -> crate::Result<()> {
    let res = unsafe { sys::viSetContentVisibility(visible) };
    crate::result::check(res)
}

/// Returns the required memory size and alignment for an indirect layer image.
pub fn indirect_layer_image_required_memory_info(
    width: i32,
    height: i32,
) -> crate::Result<(u64, u64)> {
    let mut size: u64 = 0;
    let mut alignment: u64 = 0;
    // SAFETY: both output pointers are writable and the calls take plain
    // dimensions.
    let res = unsafe {
        sys::viGetIndirectLayerImageRequiredMemoryInfo(
            width as sys::s32,
            height as sys::s32,
            &mut size,
            &mut alignment,
        )
    };
    crate::result::check(res)?;
    Ok((size, alignment))
}

/// Prepares the VI manager fatal screen.
///
/// Calls `viManagerPrepareFatal`. It needs the Manager service type.
pub fn manager_prepare_fatal() -> crate::Result<()> {
    // SAFETY: the caller must hold a Vi guard opened with Manager type.
    let res = unsafe { sys::viManagerPrepareFatal() };
    crate::result::check(res)
}

/// Shows the VI manager fatal screen.
///
/// Calls `viManagerShowFatal`. It needs the Manager service type.
pub fn manager_show_fatal() -> crate::Result<()> {
    // SAFETY: the caller must hold a Vi guard opened with Manager type.
    let res = unsafe { sys::viManagerShowFatal() };
    crate::result::check(res)
}

/// Draws a filled rectangle on the VI manager fatal screen.
///
/// Calls `viManagerDrawFatalRectangle`. It needs the Manager service
/// type.
pub fn manager_draw_fatal_rectangle(
    x: i32,
    y: i32,
    end_x: i32,
    end_y: i32,
    color: u16,
) -> crate::Result<()> {
    let res = unsafe {
        sys::viManagerDrawFatalRectangle(
            x as sys::s32,
            y as sys::s32,
            end_x as sys::s32,
            end_y as sys::s32,
            color,
        )
    };
    crate::result::check(res)
}

/// Draws UTF-32 text on the VI manager fatal screen and returns the advance.
///
/// Calls `viManagerDrawFatalText32`. It needs the Manager service type.
pub fn manager_draw_fatal_text32(
    x: i32,
    y: i32,
    codepoints: &[u32],
    scale_x: f32,
    scale_y: f32,
    font_type: sys::PlSharedFontType,
    bg_color: u32,
    fg_color: u32,
    initial_advance: i32,
) -> crate::Result<i32> {
    let mut advance: sys::s32 = 0;
    let res = unsafe {
        sys::viManagerDrawFatalText32(
            &mut advance,
            x as sys::s32,
            y as sys::s32,
            codepoints.as_ptr(),
            codepoints.len(),
            scale_x,
            scale_y,
            font_type,
            bg_color,
            fg_color,
            initial_advance as sys::s32,
        )
    };
    crate::result::check(res)?;
    Ok(advance as i32)
}

impl Display {
    /// Creates a managed layer on this display.
    pub fn create_managed_layer(
        &mut self,
        layer_flags: sys::ViLayerFlags,
        aruid: u64,
    ) -> crate::Result<u64> {
        let mut layer_id: u64 = 0;
        let res =
            unsafe { sys::viCreateManagedLayer(&self.raw, layer_flags, aruid, &mut layer_id) };
        crate::result::check(res)?;
        Ok(layer_id)
    }
}

/// Destroys a managed layer.
pub fn destroy_managed_layer(layer: &mut sys::ViLayer) -> crate::Result<()> {
    let res = unsafe { sys::viDestroyManagedLayer(layer) };
    crate::result::check(res)
}

/// Maps an indirect layer image.
pub fn indirect_layer_image_map(
    buffer: &mut [u8],
    width: i32,
    height: i32,
    consumer_handle: u64,
) -> crate::Result<(u64, u64)> {
    let mut out_size: u64 = 0;
    let mut out_stride: u64 = 0;
    let res = unsafe {
        sys::viGetIndirectLayerImageMap(
            buffer.as_mut_ptr().cast(),
            buffer.len(),
            width as sys::s32,
            height as sys::s32,
            consumer_handle,
            &mut out_size,
            &mut out_stride,
        )
    };
    crate::result::check(res)?;
    Ok((out_size, out_stride))
}

/// Returns the raw application display service session.
pub fn application_display_service_session() -> *mut sys::Service {
    unsafe { sys::viGetSession_IApplicationDisplayService() }
}

/// Returns the raw indirect HOS binder driver session.
pub fn hos_binder_driver_indirect_session() -> *mut sys::Service {
    unsafe { sys::viGetSession_IHOSBinderDriverIndirect() }
}

/// Returns the raw relay HOS binder driver session.
pub fn hos_binder_driver_relay_session() -> *mut sys::Service {
    unsafe { sys::viGetSession_IHOSBinderDriverRelay() }
}

/// Returns the raw manager display service session.
pub fn manager_display_service_session() -> *mut sys::Service {
    unsafe { sys::viGetSession_IManagerDisplayService() }
}

/// Returns the raw system display service session.
pub fn system_display_service_session() -> *mut sys::Service {
    unsafe { sys::viGetSession_ISystemDisplayService() }
}

impl Display {
    /// Gets the display vsync event.
    ///
    /// Calls `viGetDisplayVsyncEvent`.
    pub fn vsync_event(&mut self) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut event_out: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::viGetDisplayVsyncEvent(&mut self.raw, &mut event_out) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(event_out) })
    }
}
