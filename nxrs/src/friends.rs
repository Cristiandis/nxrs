//! Friends service wrappers from `switch/services/friends.h`.

use nxrs_sys as sys;

pub fn friends_exit() {
    unsafe { sys::friendsExit() };
}
pub fn friends_get_service_session() -> *mut sys::Service {
    unsafe { sys::friendsGetServiceSession() }
}
pub fn friends_get_service_session_i_friends_service() -> *mut sys::Service {
    unsafe { sys::friendsGetServiceSession_IFriendsService() }
}
pub fn friends_get_user_setting(uid: sys::AccountUid, user_setting: &mut sys::FriendsUserSetting) -> crate::Result<()> {
    let res = unsafe { sys::friendsGetUserSetting(uid, user_setting) };
    crate::result::check(res)
}
pub fn friends_initialize(service_type: sys::FriendsServiceType) -> crate::Result<()> {
    let res = unsafe { sys::friendsInitialize(service_type) };
    crate::result::check(res)
}
/// Pops a friend invitation notification into `buffer` and returns the
/// written size.
pub fn friends_try_pop_friend_invitation_notification_info(
    uid: &mut sys::AccountUid,
    buffer: &mut [u8],
) -> crate::Result<u64> {
    let mut out_size = 0u64;
    // its length.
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
pub fn friend_invitation_notification_event(out_event: &mut sys::Event) -> crate::Result<()> {
    // by libnx.
    let res = unsafe { sys::nxrs_inline_friendsGetFriendInvitationNotificationEvent(out_event) };
    crate::result::check(res)
}
