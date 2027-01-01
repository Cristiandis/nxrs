//! Friends service wrappers from `switch/services/friends.h`.

use nxrs_sys as sys;

/// Exit friends.
///
/// Calls `friendsExit`.
pub fn exit() {
    unsafe { sys::friendsExit() };
}

/// Gets the Service object for the friends service session.
///
/// Calls `friendsGetServiceSession`.
pub fn service_session() -> *mut sys::Service {
    unsafe { sys::friendsGetServiceSession() }
}

/// Gets the Service object for the actual IFriendsService service session.
///
/// Calls `friendsGetServiceSession_IFriendsService`.
pub fn service_session_i_friends_service() -> *mut sys::Service {
    unsafe { sys::friendsGetServiceSession_IFriendsService() }
}

/// Gets the `FriendsUserSetting` details.
///
/// Calls `friendsGetUserSetting`.
pub fn user_setting(uid: sys::AccountUid) -> crate::Result<sys::FriendsUserSetting> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut user_setting: sys::FriendsUserSetting = unsafe { core::mem::zeroed() };
    let res = unsafe { sys::friendsGetUserSetting(uid, &mut user_setting) };
    crate::result::check(res)?;
    Ok(user_setting)
}

/// Initialize friends.
///
/// Calls `friendsInitialize`.
pub fn initialize(service_type: sys::FriendsServiceType) -> crate::Result<()> {
    let res = unsafe { sys::friendsInitialize(service_type) };
    crate::result::check(res)
}
/// Pops a friend invitation notification into `buffer` and returns the
/// written size.
pub fn try_pop_friend_invitation_notification_info(
    uid: &mut sys::AccountUid,
    buffer: &mut [u8],
) -> crate::Result<u64> {
    let mut out_size = 0u64;
    let res = unsafe {
        sys::friendsTryPopFriendInvitationNotificationInfo(
            uid,
            buffer.as_mut_ptr().cast(),
            buffer.len() as u64,
            &mut out_size,
        )
    };
    crate::result::check(res)?;
    Ok(out_size)
}

/// Writes the friend invitation notification event into `out_event`.
///
/// Calls libnx's `friendsGetFriendInvitationNotificationEvent`. The event
/// is owned by libnx; the caller must not close it.
pub fn friend_invitation_notification_event() -> crate::Result<crate::sync::Event> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
    let res =
        unsafe { sys::nxrs_inline_friendsGetFriendInvitationNotificationEvent(&mut out_event) };
    crate::result::check(res)?;
    // SAFETY: libnx filled in the event and this is its only owner.
    Ok(unsafe { crate::sync::Event::from_raw(out_event) })
}
