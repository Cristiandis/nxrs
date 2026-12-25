//! Web applet config wrappers from `switch/applets/web.h`.
//!
//! [`WebConfig`] owns a `WebCommonConfig`, the setters write into its TLV
//! storage, and [`WebConfig::show`] consumes it and returns a [`WebReply`].
//! [`WebWifiConfig`] covers the captive portal applet.

use core::ffi::CStr;
use core::mem;
use nxrs_sys as sys;

fn make_config(
    create: unsafe extern "C" fn(*mut sys::WebCommonConfig, *const core::ffi::c_char) -> sys::Result,
    url: &CStr,
) -> crate::Result<WebConfig> {
    let mut raw: sys::WebCommonConfig = unsafe { mem::zeroed() };
    let res = unsafe { create(&mut raw, url.as_ptr()) };
    crate::result::check(res)?;
    Ok(WebConfig { raw })
}

/// A web applet configuration.
pub struct WebConfig {
    raw: sys::WebCommonConfig,
}

impl WebConfig {
    /// Creates a config for the WebApplet with initial URL `url`.
    pub fn page(url: &CStr) -> crate::Result<Self> {
        make_config(sys::webPageCreate, url)
    }

    /// Creates a config for the WebApplet news flow with URL `url`.
    pub fn news(url: &CStr) -> crate::Result<Self> {
        make_config(sys::webNewsCreate, url)
    }

    /// Creates a config for the offline applet.
    pub fn offline(
        doc_kind: sys::WebDocumentKind,
        id: u64,
        doc_path: &CStr,
    ) -> crate::Result<Self> {
        let mut raw: sys::WebCommonConfig = unsafe { mem::zeroed() };
        let res = unsafe { sys::webOfflineCreate(&mut raw, doc_kind, id, doc_path.as_ptr()) };
        crate::result::check(res)?;
        Ok(Self { raw })
    }

    /// Creates a config for the Share applet.
    pub fn share(page: sys::WebShareStartPage) -> crate::Result<Self> {
        let mut raw: sys::WebCommonConfig = unsafe { mem::zeroed() };
        let res = unsafe { sys::webShareCreate(&mut raw, page) };
        crate::result::check(res)?;
        Ok(Self { raw })
    }

    /// Creates a config for the Lobby applet.
    pub fn lobby() -> crate::Result<Self> {
        let mut raw: sys::WebCommonConfig = unsafe { mem::zeroed() };
        let res = unsafe { sys::webLobbyCreate(&mut raw) };
        crate::result::check(res)?;
        Ok(Self { raw })
    }

    /// Creates a config for the YouTube video applet with URL `url`.
    pub fn youtube_video(url: &CStr) -> crate::Result<Self> {
        make_config(sys::webYouTubeVideoCreate, url)
    }

    /// Shows the applet with this config and returns the reply.
    ///
    /// Calls `webConfigShow`. The config is consumed.
    pub fn show(mut self) -> crate::Result<WebReply> {
        let mut reply: sys::WebCommonReply = unsafe { mem::zeroed() };
        let res = unsafe { sys::webConfigShow(&mut self.raw, &mut reply) };
        crate::result::check(res)?;
        Ok(WebReply { raw: reply })
    }

    /// Adds an album entry and media data. Calls
    /// `webConfigAddAlbumEntryAndMediaData`.
    pub fn add_album_entry_and_media_data(
        &mut self,
        entry: &sys::CapsAlbumEntry,
        data: &[u8],
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::webConfigAddAlbumEntryAndMediaData(
                &mut self.raw,
                entry,
                data.as_ptr(),
                data.len(),
            )
        };
        crate::result::check(res)
    }

    /// Sets the additional comment text. Calls
    /// `webConfigSetAdditionalCommentText`.
    pub fn set_additional_comment_text(&mut self, text: &CStr) -> crate::Result<()> {
        let res = unsafe {
            sys::webConfigSetAdditionalCommentText(&mut self.raw, text.as_ptr())
        };
        crate::result::check(res)
    }

    /// Sets the additional media data. Calls
    /// `webConfigSetAdditionalMediaData`.
    pub fn set_additional_media_data(&mut self, data: &[u8]) -> crate::Result<()> {
        let res = unsafe {
            sys::webConfigSetAdditionalMediaData(&mut self.raw, data.as_ptr(), data.len())
        };
        crate::result::check(res)
    }

    /// Sets the album entry. Calls `webConfigSetAlbumEntry`.
    pub fn set_album_entry(&mut self, entry: &sys::CapsAlbumEntry) -> crate::Result<()> {
        let res = unsafe { sys::webConfigSetAlbumEntry(&mut self.raw, entry) };
        crate::result::check(res)
    }

    /// Sets the application album entry. Calls
    /// `webConfigSetApplicationAlbumEntry`.
    pub fn set_application_album_entry(
        &mut self,
        entry: &mut sys::CapsApplicationAlbumEntry,
    ) -> crate::Result<()> {
        let res = unsafe { sys::webConfigSetApplicationAlbumEntry(&mut self.raw, entry) };
        crate::result::check(res)
    }

    /// Sets the background kind. Calls `webConfigSetBackgroundKind`.
    pub fn set_background_kind(&mut self, kind: sys::WebBackgroundKind) -> crate::Result<()> {
        let res = unsafe { sys::webConfigSetBackgroundKind(&mut self.raw, kind) };
        crate::result::check(res)
    }

    /// Sets the boot as media player flag. Calls
    /// `webConfigSetBootAsMediaPlayer`.
    pub fn set_boot_as_media_player(&mut self, flag: bool) -> crate::Result<()> {
        let res = unsafe { sys::webConfigSetBootAsMediaPlayer(&mut self.raw, flag) };
        crate::result::check(res)
    }

    /// Sets the boot display kind. Calls `webConfigSetBootDisplayKind`.
    pub fn set_boot_display_kind(&mut self, kind: sys::WebBootDisplayKind) -> crate::Result<()> {
        let res = unsafe { sys::webConfigSetBootDisplayKind(&mut self.raw, kind) };
        crate::result::check(res)
    }

    /// Sets the boot footer button visibility. Calls
    /// `webConfigSetBootFooterButtonVisible`.
    pub fn set_boot_footer_button_visible(
        &mut self,
        button: sys::WebFooterButtonId,
        visible: bool,
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::webConfigSetBootFooterButtonVisible(&mut self.raw, button, visible)
        };
        crate::result::check(res)
    }

    /// Sets the boot loading icon flag. Calls `webConfigSetBootLoadingIcon`.
    pub fn set_boot_loading_icon(&mut self, flag: bool) -> crate::Result<()> {
        let res = unsafe { sys::webConfigSetBootLoadingIcon(&mut self.raw, flag) };
        crate::result::check(res)
    }

    /// Sets the boot mode. Calls `webConfigSetBootMode`.
    pub fn set_boot_mode(&mut self, mode: sys::WebSessionBootMode) -> crate::Result<()> {
        let res = unsafe { sys::webConfigSetBootMode(&mut self.raw, mode) };
        crate::result::check(res)
    }

    /// Sets the callback URL. Calls `webConfigSetCallbackUrl`.
    pub fn set_callback_url(&mut self, url: &CStr) -> crate::Result<()> {
        let res = unsafe { sys::webConfigSetCallbackUrl(&mut self.raw, url.as_ptr()) };
        crate::result::check(res)
    }

    /// Sets the callbackable URL. Calls `webConfigSetCallbackableUrl`.
    pub fn set_callbackable_url(&mut self, url: &CStr) -> crate::Result<()> {
        let res = unsafe { sys::webConfigSetCallbackableUrl(&mut self.raw, url.as_ptr()) };
        crate::result::check(res)
    }

    /// Sets the display URL kind. Calls `webConfigSetDisplayUrlKind`.
    pub fn set_display_url_kind(&mut self, kind: bool) -> crate::Result<()> {
        let res = unsafe { sys::webConfigSetDisplayUrlKind(&mut self.raw, kind) };
        crate::result::check(res)
    }

    /// Sets the EC client cert flag. Calls `webConfigSetEcClientCert`.
    pub fn set_ec_client_cert(&mut self, flag: bool) -> crate::Result<()> {
        let res = unsafe { sys::webConfigSetEcClientCert(&mut self.raw, flag) };
        crate::result::check(res)
    }

    /// Sets the footer flag. Calls `webConfigSetFooter`.
    pub fn set_footer(&mut self, flag: bool) -> crate::Result<()> {
        let res = unsafe { sys::webConfigSetFooter(&mut self.raw, flag) };
        crate::result::check(res)
    }

    /// Sets the footer fixed kind. Calls `webConfigSetFooterFixedKind`.
    pub fn set_footer_fixed_kind(&mut self, kind: sys::WebFooterFixedKind) -> crate::Result<()> {
        let res = unsafe { sys::webConfigSetFooterFixedKind(&mut self.raw, kind) };
        crate::result::check(res)
    }

    /// Sets the JS extension flag. Calls `webConfigSetJsExtension`.
    pub fn set_js_extension(&mut self, flag: bool) -> crate::Result<()> {
        let res = unsafe { sys::webConfigSetJsExtension(&mut self.raw, flag) };
        crate::result::check(res)
    }

    /// Sets the key repeat frames. Calls `webConfigSetKeyRepeatFrame`.
    pub fn set_key_repeat_frame(&mut self, inval0: i32, inval1: i32) -> crate::Result<()> {
        let res = unsafe { sys::webConfigSetKeyRepeatFrame(&mut self.raw, inval0, inval1) };
        crate::result::check(res)
    }

    /// Sets the left stick mode. Calls `webConfigSetLeftStickMode`.
    pub fn set_left_stick_mode(&mut self, mode: sys::WebLeftStickMode) -> crate::Result<()> {
        let res = unsafe { sys::webConfigSetLeftStickMode(&mut self.raw, mode) };
        crate::result::check(res)
    }

    /// Sets the lobby parameter. Calls `webConfigSetLobbyParameter`.
    pub fn set_lobby_parameter(&mut self, value: &CStr) -> crate::Result<()> {
        let res = unsafe { sys::webConfigSetLobbyParameter(&mut self.raw, value.as_ptr()) };
        crate::result::check(res)
    }

    /// Sets the media auto play flag. Calls `webConfigSetMediaAutoPlay`.
    pub fn set_media_auto_play(&mut self, flag: bool) -> crate::Result<()> {
        let res = unsafe { sys::webConfigSetMediaAutoPlay(&mut self.raw, flag) };
        crate::result::check(res)
    }

    /// Sets the media creator application rating age. Calls
    /// `webConfigSetMediaCreatorApplicationRatingAge`.
    pub fn set_media_creator_application_rating_age(
        &mut self,
        data: &[i8; 0x20],
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::webConfigSetMediaCreatorApplicationRatingAge(&mut self.raw, data.as_ptr())
        };
        crate::result::check(res)
    }

    /// Sets the media player auto close flag. Calls
    /// `webConfigSetMediaPlayerAutoClose`.
    pub fn set_media_player_auto_close(&mut self, flag: bool) -> crate::Result<()> {
        let res = unsafe { sys::webConfigSetMediaPlayerAutoClose(&mut self.raw, flag) };
        crate::result::check(res)
    }

    /// Sets the media player speed control flag. Calls
    /// `webConfigSetMediaPlayerSpeedControl`.
    pub fn set_media_player_speed_control(&mut self, flag: bool) -> crate::Result<()> {
        let res = unsafe { sys::webConfigSetMediaPlayerSpeedControl(&mut self.raw, flag) };
        crate::result::check(res)
    }

    /// Sets the media player UI flag. Calls `webConfigSetMediaPlayerUi`.
    pub fn set_media_player_ui(&mut self, flag: bool) -> crate::Result<()> {
        let res = unsafe { sys::webConfigSetMediaPlayerUi(&mut self.raw, flag) };
        crate::result::check(res)
    }

    /// Sets the media player user gesture restriction. Calls
    /// `webConfigSetMediaPlayerUserGestureRestriction`.
    pub fn set_media_player_user_gesture_restriction(
        &mut self,
        flag: bool,
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::webConfigSetMediaPlayerUserGestureRestriction(&mut self.raw, flag)
        };
        crate::result::check(res)
    }

    /// Overrides the media audio volume. Calls
    /// `webConfigSetOverrideMediaAudioVolume`.
    pub fn set_override_media_audio_volume(&mut self, value: f32) -> crate::Result<()> {
        let res = unsafe { sys::webConfigSetOverrideMediaAudioVolume(&mut self.raw, value) };
        crate::result::check(res)
    }

    /// Overrides the web audio volume. Calls
    /// `webConfigSetOverrideWebAudioVolume`.
    pub fn set_override_web_audio_volume(&mut self, value: f32) -> crate::Result<()> {
        let res = unsafe { sys::webConfigSetOverrideWebAudioVolume(&mut self.raw, value) };
        crate::result::check(res)
    }

    /// Sets the page cache flag. Calls `webConfigSetPageCache`.
    pub fn set_page_cache(&mut self, flag: bool) -> crate::Result<()> {
        let res = unsafe { sys::webConfigSetPageCache(&mut self.raw, flag) };
        crate::result::check(res)
    }

    /// Sets the page fade flag. Calls `webConfigSetPageFade`.
    pub fn set_page_fade(&mut self, flag: bool) -> crate::Result<()> {
        let res = unsafe { sys::webConfigSetPageFade(&mut self.raw, flag) };
        crate::result::check(res)
    }

    /// Sets the page scroll indicator flag. Calls
    /// `webConfigSetPageScrollIndicator`.
    pub fn set_page_scroll_indicator(&mut self, flag: bool) -> crate::Result<()> {
        let res = unsafe { sys::webConfigSetPageScrollIndicator(&mut self.raw, flag) };
        crate::result::check(res)
    }

    /// Sets the play report flag. Calls `webConfigSetPlayReport`.
    pub fn set_play_report(&mut self, flag: bool) -> crate::Result<()> {
        let res = unsafe { sys::webConfigSetPlayReport(&mut self.raw, flag) };
        crate::result::check(res)
    }

    /// Sets the pointer flag. Calls `webConfigSetPointer`.
    pub fn set_pointer(&mut self, flag: bool) -> crate::Result<()> {
        let res = unsafe { sys::webConfigSetPointer(&mut self.raw, flag) };
        crate::result::check(res)
    }

    /// Sets the screenshot flag. Calls `webConfigSetScreenShot`.
    pub fn set_screen_shot(&mut self, flag: bool) -> crate::Result<()> {
        let res = unsafe { sys::webConfigSetScreenShot(&mut self.raw, flag) };
        crate::result::check(res)
    }

    /// Sets the shop jump flag. Calls `webConfigSetShopJump`.
    pub fn set_shop_jump(&mut self, flag: bool) -> crate::Result<()> {
        let res = unsafe { sys::webConfigSetShopJump(&mut self.raw, flag) };
        crate::result::check(res)
    }

    /// Sets the touch enabled on contents flag. Calls
    /// `webConfigSetTouchEnabledOnContents`.
    pub fn set_touch_enabled_on_contents(&mut self, flag: bool) -> crate::Result<()> {
        let res = unsafe { sys::webConfigSetTouchEnabledOnContents(&mut self.raw, flag) };
        crate::result::check(res)
    }

    /// Sets the transfer memory flag. Calls `webConfigSetTransferMemory`.
    pub fn set_transfer_memory(&mut self, flag: bool) -> crate::Result<()> {
        let res = unsafe { sys::webConfigSetTransferMemory(&mut self.raw, flag) };
        crate::result::check(res)
    }

    /// Sets the account uid. Calls `webConfigSetUid`.
    pub fn set_uid(&mut self, uid: sys::AccountUid) -> crate::Result<()> {
        let res = unsafe { sys::webConfigSetUid(&mut self.raw, uid) };
        crate::result::check(res)
    }

    /// Sets the user agent additional string. Calls
    /// `webConfigSetUserAgentAdditionalString`.
    pub fn set_user_agent_additional_string(&mut self, text: &CStr) -> crate::Result<()> {
        let res = unsafe {
            sys::webConfigSetUserAgentAdditionalString(&mut self.raw, text.as_ptr())
        };
        crate::result::check(res)
    }

    /// Sets the web audio flag. Calls `webConfigSetWebAudio`.
    pub fn set_web_audio(&mut self, flag: bool) -> crate::Result<()> {
        let res = unsafe { sys::webConfigSetWebAudio(&mut self.raw, flag) };
        crate::result::check(res)
    }

    /// Sets the URL whitelist string. Calls `webConfigSetWhitelist`.
    pub fn set_whitelist(&mut self, whitelist: &CStr) -> crate::Result<()> {
        let res = unsafe { sys::webConfigSetWhitelist(&mut self.raw, whitelist.as_ptr()) };
        crate::result::check(res)
    }
}

/// The output of [`WebConfig::show`].
pub struct WebReply {
    raw: sys::WebCommonReply,
}

impl WebReply {
    /// Returns the exit reason. Calls `webReplyGetExitReason`.
    pub fn exit_reason(&mut self) -> crate::Result<sys::WebExitReason> {
        let mut out: sys::WebExitReason = 0;
        let res = unsafe { sys::webReplyGetExitReason(&mut self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Copies the last URL into `buffer` and returns the size. Calls
    /// `webReplyGetLastUrl`.
    ///
    /// # Panics
    ///
    /// Panics if `buffer` is empty.
    pub fn last_url(&mut self, buffer: &mut [u8]) -> crate::Result<usize> {
        assert!(!buffer.is_empty(), "reply buffer must not be empty");
        let mut size = 0usize;
        // length, and `size` is writable.
        let res = unsafe {
            sys::webReplyGetLastUrl(
                &mut self.raw,
                buffer.as_mut_ptr().cast(),
                buffer.len(),
                &mut size,
            )
        };
        crate::result::check(res)?;
        Ok(size)
    }

    /// Returns the media player auto closed flag. Calls
    /// `webReplyGetMediaPlayerAutoClosedByCompletion`.
    pub fn media_player_auto_closed_by_completion(&mut self) -> crate::Result<bool> {
        let mut flag = false;
        let res = unsafe {
            sys::webReplyGetMediaPlayerAutoClosedByCompletion(&mut self.raw, &mut flag)
        };
        crate::result::check(res)?;
        Ok(flag)
    }

    /// Copies the post ID into `buffer` and returns the size. Calls
    /// `webReplyGetPostId`.
    ///
    /// # Panics
    ///
    /// Panics if `buffer` is empty.
    pub fn post_id(&mut self, buffer: &mut [u8]) -> crate::Result<usize> {
        assert!(!buffer.is_empty(), "reply buffer must not be empty");
        let mut size = 0usize;
        // length, and `size` is writable.
        let res = unsafe {
            sys::webReplyGetPostId(
                &mut self.raw,
                buffer.as_mut_ptr().cast(),
                buffer.len(),
                &mut size,
            )
        };
        crate::result::check(res)?;
        Ok(size)
    }

    /// Copies the post service name into `buffer` and returns the size.
    ///
    /// # Panics
    ///
    /// Panics if `buffer` is empty.
    pub fn post_service_name(&mut self, buffer: &mut [u8]) -> crate::Result<usize> {
        assert!(!buffer.is_empty(), "reply buffer must not be empty");
        let mut size = 0usize;
        // length, and `size` is writable.
        let res = unsafe {
            sys::webReplyGetPostServiceName(
                &mut self.raw,
                buffer.as_mut_ptr().cast(),
                buffer.len(),
                &mut size,
            )
        };
        crate::result::check(res)?;
        Ok(size)
    }

    /// Returns the share post result. Calls `webReplyGetSharePostResult`.
    pub fn share_post_result(&mut self) -> crate::Result<u32> {
        let mut out = 0u32;
        let res = unsafe { sys::webReplyGetSharePostResult(&mut self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }
}

impl WebConfig {
    /// Requests the running applet to exit. Calls `webConfigRequestExit`.
    ///
    /// The config must be shown again by a caller that runs the applet at the
    /// same time. [`WebConfig::show`] consumes the config, so for concurrent
    /// exit requests use `nxrs_sys::webConfigRequestExit` directly.
    pub fn request_exit(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::webConfigRequestExit(&mut self.raw) };
        crate::result::check(res)
    }

    /// Creates a web applet session that uses this config.
    ///
    /// Calls `webSessionCreate`. Do not call [`WebConfig::show`] when
    /// you use a session. The config is borrowed until the session is
    /// dropped.
    pub fn session(&mut self) -> WebSession<'_> {
        let mut raw: sys::WebSession = unsafe { mem::zeroed() };
        let config: *mut sys::WebCommonConfig = &mut self.raw;
        // outlives the session.
        unsafe { sys::webSessionCreate(&mut raw, config) };
        WebSession {
            raw,
            _config: &mut self.raw,
            exit_event: core::ptr::null_mut(),
        }
    }
}

/// An interactive web applet session created by [`WebConfig::session`].
///
/// `Drop` calls `webSessionClose`. When [`WebSession::start`] succeeds, call
/// [`WebSession::wait_for_exit`] before the session is dropped.
pub struct WebSession<'a> {
    raw: sys::WebSession,
    _config: &'a mut sys::WebCommonConfig,
    exit_event: *mut sys::Event,
}

impl WebSession<'_> {
    /// Launches the applet for this session and stores its exit event.
    ///
    /// Calls `webSessionStart`. Use [`WebSession::wait_token`] to wait
    /// for the exit event.
    pub fn start(&mut self) -> crate::Result<()> {
        let mut event: *mut sys::Event = core::ptr::null_mut();
        let res = unsafe { sys::webSessionStart(&mut self.raw, &mut event) };
        crate::result::check(res)?;
        self.exit_event = event;
        Ok(())
    }

    /// Returns a wait token for the exit event from [`WebSession::start`].
    ///
    /// This uses libnx's `waiterForEvent`. Returns
    /// `None` before a successful call to [`WebSession::start`] or when libnx
    /// has no event.
    pub fn wait_token(&mut self) -> Option<crate::sync::WaitToken<'_>> {
        if self.exit_event.is_null() {
            return None;
        }
        // SAFETY: `self.exit_event` is owned by the session and stays valid
        // while the session is open.
        let raw = unsafe { sys::nxrs_inline_waiterForEvent(self.exit_event) };
        Some(crate::sync::WaitToken::from_waitable(raw))
    }

    /// Waits for the applet to exit and returns the reply.
    pub fn wait_for_exit(&mut self) -> crate::Result<WebReply> {
        let mut reply: sys::WebCommonReply = unsafe { mem::zeroed() };
        let res = unsafe { sys::webSessionWaitForExit(&mut self.raw, &mut reply) };
        crate::result::check(res)?;
        Ok(WebReply { raw: reply })
    }

    /// Requests the applet to exit. Calls `webSessionRequestExit`.
    pub fn request_exit(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::webSessionRequestExit(&mut self.raw) };
        crate::result::check(res)
    }

    /// Requests the applet to appear. Calls `webSessionAppear`.
    pub fn appear(&mut self) -> crate::Result<bool> {
        let mut flag = false;
        let res = unsafe { sys::webSessionAppear(&mut self.raw, &mut flag) };
        crate::result::check(res)?;
        Ok(flag)
    }

    /// Sends a content message and returns whether it was sent. Calls
    /// `webSessionTrySendContentMessage`.
    ///
    /// # Panics
    ///
    /// Panics if the message is larger than `u32::MAX` bytes.
    pub fn try_send_content_message(&mut self, content: &CStr) -> crate::Result<bool> {
        let bytes = content.to_bytes_with_nul();
        assert!(bytes.len() <= u32::MAX as usize, "message too large");
        let mut flag = false;
        // string, and `flag` is writable.
        let res = unsafe {
            sys::webSessionTrySendContentMessage(
                &mut self.raw,
                content.as_ptr(),
                bytes.len() as u32,
                &mut flag,
            )
        };
        crate::result::check(res)?;
        Ok(flag)
    }

    /// Receives a content message into `content`.
    ///
    /// Calls `webSessionTryReceiveContentMessage`. Returns the original
    /// message size and whether a message was received.
    ///
    /// # Panics
    ///
    /// Panics if `content` is empty.
    pub fn try_receive_content_message(
        &mut self,
        content: &mut [u8],
    ) -> crate::Result<(u64, bool)> {
        assert!(!content.is_empty(), "message buffer must not be empty");
        let mut out_size = 0u64;
        let mut flag = false;
        // its length, and the other out pointers are writable.
        let res = unsafe {
            sys::webSessionTryReceiveContentMessage(
                &mut self.raw,
                content.as_mut_ptr().cast(),
                content.len() as u64,
                &mut out_size,
                &mut flag,
            )
        };
        crate::result::check(res)?;
        Ok((out_size, flag))
    }
}

impl Drop for WebSession<'_> {
    fn drop(&mut self) {
        unsafe { sys::webSessionClose(&mut self.raw) }
    }
}

/// A captive portal (WifiWebAuthApplet) configuration.
pub struct WebWifiConfig {
    raw: sys::WebWifiConfig,
}

impl WebWifiConfig {
    /// Creates a captive portal config.
    ///
    /// Calls `webWifiCreate`. `conntest_url` may be `None` to let the
    /// applet test the connection with NIFM.
    pub fn new(
        conntest_url: Option<&CStr>,
        initial_url: &CStr,
        uuid: sys::Uuid,
        rev: u32,
    ) -> Self {
        let mut raw: sys::WebWifiConfig = unsafe { mem::zeroed() };
        let conntest = match conntest_url {
            Some(url) => url.as_ptr(),
            None => core::ptr::null(),
        };
        // strings, and the other arguments are plain values.
        unsafe {
            sys::webWifiCreate(&mut raw, conntest, initial_url.as_ptr(), uuid, rev);
        }
        Self { raw }
    }

    /// Shows the captive portal applet and returns the result.
    ///
    /// Calls `webWifiShow`. The config is consumed.
    pub fn show(mut self) -> crate::Result<sys::WebWifiReturnValue> {
        let mut out: sys::WebWifiReturnValue = unsafe { mem::zeroed() };
        let res = unsafe { sys::webWifiShow(&mut self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }
}
