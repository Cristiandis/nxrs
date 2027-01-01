//! Friends applet launchers from `switch/applets/friends_la.h`.
//!
//! These functions launch friends applet screens. Name arguments are plain C
//! structs and can be borrowed; the applet reads them during the call.

use nxrs_sys as sys;

/// Launches the blocked user list screen for `uid`.
pub fn show_blocked_user_list(uid: sys::AccountUid) -> crate::Result<()> {
    let res = unsafe { sys::friendsLaShowBlockedUserList(uid) };
    crate::result::check(res)
}

/// Launches the friend list screen for `uid`.
pub fn show_friend_list(uid: sys::AccountUid) -> crate::Result<()> {
    let res = unsafe { sys::friendsLaShowFriendList(uid) };
    crate::result::check(res)
}

/// Launches the screen that lists ways to send a friend request.
pub fn show_methods_of_sending_friend_request(uid: sys::AccountUid) -> crate::Result<()> {
    let res = unsafe { sys::friendsLaShowMethodsOfSendingFriendRequest(uid) };
    crate::result::check(res)
}

/// Launches the user profile screen for `uid`.
pub fn show_my_profile(uid: sys::AccountUid) -> crate::Result<()> {
    let res = unsafe { sys::friendsLaShowMyProfile(uid) };
    crate::result::check(res)
}

/// Launches the user profile screen for the home menu.
pub fn show_my_profile_for_home_menu(uid: sys::AccountUid) -> crate::Result<()> {
    let res = unsafe { sys::friendsLaShowMyProfileForHomeMenu(uid) };
    crate::result::check(res)
}

/// Launches the received friend request list screen.
pub fn show_received_friend_request_list(uid: sys::AccountUid) -> crate::Result<()> {
    let res = unsafe { sys::friendsLaShowReceivedFriendRequestList(uid) };
    crate::result::check(res)
}

/// Launches the received invitation detail screen.
pub fn show_received_invitation_detail(
    uid: sys::AccountUid,
    invitation_id: sys::FriendsFriendInvitationId,
    invitation_group_id: sys::FriendsFriendInvitationGroupId,
) -> crate::Result<()> {
    let res = unsafe {
        sys::friendsLaShowReceivedInvitationDetail(uid, invitation_id, invitation_group_id)
    };
    crate::result::check(res)
}

/// Launches the user detail screen for a network service account.
///
/// Calls `friendsLaShowUserDetailInfo`. Optional screen names may be
/// `None`, which passes a null pointer.
pub fn show_user_detail_info(
    uid: sys::AccountUid,
    id: sys::AccountNetworkServiceAccountId,
    first_in_app_screen_name: Option<&sys::FriendsInAppScreenName>,
    second_in_app_screen_name: Option<&sys::FriendsInAppScreenName>,
) -> crate::Result<()> {
    let first = match first_in_app_screen_name {
        Some(name) => name as *const sys::FriendsInAppScreenName,
        None => core::ptr::null(),
    };
    let second = match second_in_app_screen_name {
        Some(name) => name as *const sys::FriendsInAppScreenName,
        None => core::ptr::null(),
    };
    // SAFETY: the optional pointers are null or borrow valid structs for the
    // call.
    let res = unsafe { sys::friendsLaShowUserDetailInfo(uid, id, first, second) };
    crate::result::check(res)
}

/// Launches the faced friend request screen for `uid`.
pub fn start_faced_friend_request(uid: sys::AccountUid) -> crate::Result<()> {
    let res = unsafe { sys::friendsLaStartFacedFriendRequest(uid) };
    crate::result::check(res)
}

/// Launches the friend invitation screen.
///
/// # Panics
///
/// Panics if `id_count` is not in `1..=15` or if `userdata` is larger than
/// `0x400` bytes.
pub fn start_friend_invitation(
    uid: sys::AccountUid,
    id_count: i32,
    desc: &sys::FriendsFriendInvitationGameModeDescription,
    userdata: &[u8],
) -> crate::Result<()> {
    assert!((1..=15).contains(&id_count), "id_count must be in 1..=15");
    assert!(
        userdata.len() <= 0x400,
        "userdata must not exceed 0x400 bytes"
    );
    // SAFETY: `desc` and `userdata` are readable for the call and the sizes
    // follow the libnx limits.
    let res = unsafe {
        sys::friendsLaStartFriendInvitation(
            uid,
            id_count,
            desc,
            userdata.as_ptr().cast(),
            userdata.len() as u64,
        )
    };
    crate::result::check(res)
}

/// Launches the screen that sends friend invitations.
///
/// # Panics
///
/// Panics if `id_list` is empty or longer than 15 entries, or if `userdata`
/// is larger than `0x400` bytes.
pub fn start_sending_friend_invitation(
    uid: sys::AccountUid,
    id_list: &[sys::AccountNetworkServiceAccountId],
    desc: &sys::FriendsFriendInvitationGameModeDescription,
    userdata: &[u8],
) -> crate::Result<()> {
    assert!(
        !id_list.is_empty() && id_list.len() <= 15,
        "id_list must have 1 to 15 entries"
    );
    assert!(
        userdata.len() <= 0x400,
        "userdata must not exceed 0x400 bytes"
    );
    let count = id_list.len() as i32;
    // SAFETY: `id_list` has `count` readable entries, `desc` and `userdata`
    // are readable for the call.
    let res = unsafe {
        sys::friendsLaStartSendingFriendInvitation(
            uid,
            id_list.as_ptr(),
            count,
            desc,
            userdata.as_ptr().cast(),
            userdata.len() as u64,
        )
    };
    crate::result::check(res)
}

/// Launches the screen that sends a friend request.
///
/// Calls `friendsLaStartSendingFriendRequest`. Optional screen names
/// may be `None`, which passes a null pointer.
pub fn start_sending_friend_request(
    uid: sys::AccountUid,
    id: sys::AccountNetworkServiceAccountId,
    first_in_app_screen_name: Option<&sys::FriendsInAppScreenName>,
    second_in_app_screen_name: Option<&sys::FriendsInAppScreenName>,
) -> crate::Result<()> {
    let first = match first_in_app_screen_name {
        Some(name) => name as *const sys::FriendsInAppScreenName,
        None => core::ptr::null(),
    };
    let second = match second_in_app_screen_name {
        Some(name) => name as *const sys::FriendsInAppScreenName,
        None => core::ptr::null(),
    };
    // SAFETY: the optional pointers are null or borrow valid structs for the
    // call.
    let res = unsafe { sys::friendsLaStartSendingFriendRequest(uid, id, first, second) };
    crate::result::check(res)
}
