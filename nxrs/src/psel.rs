//! User select applet wrappers from `switch/applets/psel.h`.
//!
//! The `show_*` functions launch the user selection applet and return the
//! selected user. [`PselUi`] builds the newer user selection UI and launches
//! it with [`PselUi::show`].

use core::mem;
use nxrs_sys as sys;

/// Launches the Nintendo Account NNID linker.
pub fn show_nintendo_account_nnid_linker(user: sys::AccountUid) -> crate::Result<()> {
    let res = unsafe { sys::pselShowNintendoAccountNnidLinker(user) };
    crate::result::check(res)
}

/// Launches the user creator applet.
pub fn show_user_creator() -> crate::Result<()> {
    let res = unsafe { sys::pselShowUserCreator() };
    crate::result::check(res)
}

/// Launches the user creator applet for the starter flow.
pub fn show_user_creator_for_starter() -> crate::Result<()> {
    let res = unsafe { sys::pselShowUserCreatorForStarter() };
    crate::result::check(res)
}

/// Launches the user icon editor for `user`.
pub fn show_user_icon_editor(user: sys::AccountUid) -> crate::Result<()> {
    let res = unsafe { sys::pselShowUserIconEditor(user) };
    crate::result::check(res)
}

/// Launches the user nickname editor for `user`.
pub fn show_user_nickname_editor(user: sys::AccountUid) -> crate::Result<()> {
    let res = unsafe { sys::pselShowUserNicknameEditor(user) };
    crate::result::check(res)
}

/// Launches the user qualification promoter for `user`.
pub fn show_user_qualification_promoter(user: sys::AccountUid) -> crate::Result<()> {
    let res = unsafe { sys::pselShowUserQualificationPromoter(user) };
    crate::result::check(res)
}

/// Launches the user selector and returns the selected user.
pub fn show_user_selector(
    settings: &sys::PselUserSelectionSettings,
) -> crate::Result<sys::AccountUid> {
    let mut out: sys::AccountUid = unsafe { mem::zeroed() };
    // on success.
    let res = unsafe { sys::pselShowUserSelector(&mut out, settings) };
    crate::result::check(res)?;
    Ok(out)
}

/// Launches the user selector for `application_id` and returns the selected
/// user.
pub fn show_user_selector_for_launcher(
    settings: &sys::PselUserSelectionSettings,
    application_id: u64,
) -> crate::Result<sys::AccountUid> {
    let mut out: sys::AccountUid = unsafe { mem::zeroed() };
    // is a plain value.
    let res = unsafe {
        sys::pselShowUserSelectorForLauncher(&mut out, settings, application_id)
    };
    crate::result::check(res)?;
    Ok(out)
}

/// Launches the user selector for the system service and returns the selected
/// user.
pub fn show_user_selector_for_system(
    settings: &sys::PselUserSelectionSettings,
    settings_system: &sys::PselUserSelectionSettingsForSystemService,
) -> crate::Result<sys::AccountUid> {
    let mut out: sys::AccountUid = unsafe { mem::zeroed() };
    // it on success.
    let res = unsafe {
        sys::pselShowUserSelectorForSystem(&mut out, settings, settings_system)
    };
    crate::result::check(res)?;
    Ok(out)
}

/// A user selection UI configuration.
///
/// The value owns its `PselUiSettings` data. Build it with [`PselUi::new`],
/// change it with the setter methods, then call [`PselUi::show`].
pub struct PselUi {
    raw: sys::PselUiSettings,
}

impl PselUi {
    /// Creates a user selection UI for `mode`.
    pub fn new(mode: sys::PselUiMode) -> crate::Result<Self> {
        let mut raw: sys::PselUiSettings = unsafe { mem::zeroed() };
        let res = unsafe { sys::pselUiCreate(&mut raw, mode) };
        crate::result::check(res)?;
        Ok(Self { raw })
    }

    /// Adds `user_id` to the user list.
    pub fn add_user(&mut self, user_id: sys::AccountUid) {
        // is a plain value.
        unsafe { sys::pselUiAddUser(&mut self.raw, user_id) }
    }

    /// Enables or disables the user creation button.
    ///
    /// Calls libnx's `pselUiSetAllowUserCreation`.
    pub fn set_allow_user_creation(&mut self, flag: bool) {
        unsafe { sys::nxrs_inline_pselUiSetAllowUserCreation(&mut self.raw, flag) }
    }

    /// Sets whether a network service account is required.
    ///
    /// Calls libnx's `pselUiSetNetworkServiceRequired`.
    pub fn set_network_service_required(&mut self, flag: bool) {
        unsafe { sys::nxrs_inline_pselUiSetNetworkServiceRequired(&mut self.raw, flag) }
    }

    /// Enables or disables the skip button.
    ///
    /// Calls libnx's `pselUiSetSkipButtonEnabled`.
    pub fn set_skip_button_enabled(&mut self, flag: bool) {
        unsafe { sys::nxrs_inline_pselUiSetSkipButtonEnabled(&mut self.raw, flag) }
    }

    /// Shows the UI and returns the selected user.
    ///
    /// Calls `pselUiShow`. The value is consumed because the settings
    /// are no longer valid after the applet returns.
    pub fn show(mut self) -> crate::Result<sys::AccountUid> {
        let mut out: sys::AccountUid = unsafe { mem::zeroed() };
        // writable.
        let res = unsafe { sys::pselUiShow(&mut self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }
}
