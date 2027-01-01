//! Application manager wrappers from `switch/services/ns.h`.
//!
//! [`Ns`] is an exclusive guard for the global `ns` service. The module also
//! wraps the `ns:vm`, `ns:dev`, and `ns:su` services and the system update
//! control session.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::ns::Ns;
//!
//! let ns = Ns::open()?.expect("ns already open");
//! let mut records = [unsafe { core::mem::zeroed() }; 8];
//! let total = ns.list_application_record(&mut records, 0)?;
//! # let _ = total;
//! # drop(ns);
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use core::ffi::CStr;
use core::marker::PhantomData;
use core::mem;
use nxrs_sys as sys;

static NS_OPEN: Guard = Guard::new();
static NSVM_OPEN: Guard = Guard::new();
static NSDEV_OPEN: Guard = Guard::new();
static NSSU_OPEN: Guard = Guard::new();

fn request_async_result<F>(call: F) -> crate::Result<AsyncResult>
where
    F: FnOnce(*mut sys::AsyncResult) -> sys::Result,
{
    let mut raw: sys::AsyncResult = unsafe { mem::zeroed() };
    let res = call(&mut raw);
    crate::result::check(res)?;
    Ok(AsyncResult { raw })
}

fn request_async_value<F>(call: F) -> crate::Result<AsyncValue>
where
    F: FnOnce(*mut sys::AsyncValue) -> sys::Result,
{
    let mut raw: sys::AsyncValue = unsafe { mem::zeroed() };
    let res = call(&mut raw);
    crate::result::check(res)?;
    Ok(AsyncValue { raw })
}

fn count_i32(len: usize) -> sys::s32 {
    len.min(sys::s32::MAX as usize) as sys::s32
}

/// An exclusive guard for the global `ns` service.
pub struct Ns {
    _private: (),
}

impl Ns {
    /// Initializes the `ns` services.
    ///
    /// Returns `None` when another [`Ns`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !NS_OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only `ns` guard.
        let res = unsafe { sys::nsInitialize() };
        if let Err(err) = crate::result::check(res) {
            NS_OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Gets the application control data for `application_id`.
    ///
    /// Returns the actual size written.
    pub fn get_application_control_data(
        &self,
        source: sys::NsApplicationControlSource,
        application_id: u64,
        buffer: &mut sys::NsApplicationControlData,
    ) -> crate::Result<u64> {
        let mut actual_size: u64 = 0;
        let res = unsafe {
            sys::nsGetApplicationControlData(
                source,
                application_id,
                buffer,
                mem::size_of_val(buffer),
                &mut actual_size,
            )
        };
        crate::result::check(res)?;
        Ok(actual_size)
    }

    /// Gets the application control data with extra flags.
    ///
    /// Returns the actual size and the unknown output value.
    pub fn get_application_control_data2(
        &self,
        source: sys::NsApplicationControlSource,
        application_id: u64,
        buffer: &mut sys::NsApplicationControlData,
        flag1: u8,
        flag2: u8,
    ) -> crate::Result<(u64, u32)> {
        let mut actual_size: u64 = 0;
        let mut unk: u32 = 0;
        let res = unsafe {
            sys::nsGetApplicationControlData2(
                source,
                application_id,
                buffer,
                mem::size_of_val(buffer),
                flag1,
                flag2,
                &mut actual_size,
                &mut unk,
            )
        };
        crate::result::check(res)?;
        Ok((actual_size, unk))
    }

    /// Selects a language entry for the current system language from `nacp`.
    ///
    /// Returns `None` when libnx finds no matching entry.
    pub fn get_application_desired_language<'a>(
        &self,
        nacp: &'a mut sys::NacpStruct,
    ) -> crate::Result<Option<&'a mut sys::NacpLanguageEntry>> {
        let mut entry: *mut sys::NacpLanguageEntry = core::ptr::null_mut();
        let res = unsafe { sys::nsGetApplicationDesiredLanguage(nacp, &mut entry) };
        crate::result::check(res)?;
        if entry.is_null() {
            return Ok(None);
        }
        // SAFETY: on success libnx points `entry` into `nacp`, so the
        // returned reference has the lifetime of `nacp`.
        Ok(Some(unsafe { &mut *entry }))
    }

    /// Resets the system to factory settings.
    pub fn reset_to_factory_settings(&self) -> crate::Result<()> {
        let res = unsafe { sys::nsResetToFactorySettings() };
        crate::result::check(res)
    }

    /// Resets the system to factory settings without deleting user save data.
    pub fn reset_to_factory_settings_without_user_save_data(&self) -> crate::Result<()> {
        let res = unsafe { sys::nsResetToFactorySettingsWithoutUserSaveData() };
        crate::result::check(res)
    }

    /// Resets the system to factory settings for refurbishment.
    pub fn reset_to_factory_settings_for_refurbishment(&self) -> crate::Result<()> {
        let res = unsafe { sys::nsResetToFactorySettingsForRefurbishment() };
        crate::result::check(res)
    }

    /// Resets the system to factory settings for the platform region.
    pub fn reset_to_factory_settings_with_platform_region(&self) -> crate::Result<()> {
        let res = unsafe { sys::nsResetToFactorySettingsWithPlatformRegion() };
        crate::result::check(res)
    }

    /// Resets the system to factory settings for the platform region after
    /// authentication.
    pub fn reset_to_factory_settings_with_platform_region_authentication(
        &self,
    ) -> crate::Result<()> {
        let res = unsafe { sys::nsResetToFactorySettingsWithPlatformRegionAuthentication() };
        crate::result::check(res)
    }

    /// Lists application records starting at `entry_offset`.
    ///
    /// Returns the total number of output entries.
    pub fn list_application_record(
        &self,
        records: &mut [sys::NsApplicationRecord],
        entry_offset: i32,
    ) -> crate::Result<usize> {
        let count = count_i32(records.len());
        let mut total: sys::s32 = 0;
        let res = unsafe {
            sys::nsListApplicationRecord(records.as_mut_ptr(), count, entry_offset, &mut total)
        };
        crate::result::check(res)?;
        Ok(total.max(0) as usize)
    }

    /// Gets deprecated application views for `application_ids`.
    pub fn get_application_view_deprecated(
        &self,
        views: &mut [sys::NsApplicationViewDeprecated],
        application_ids: &[u64],
    ) -> crate::Result<()> {
        let count = count_i32(views.len().min(application_ids.len()));
        // SAFETY: both slices have at least `count` entries.
        let res = unsafe {
            sys::nsGetApplicationViewDeprecated(views.as_mut_ptr(), application_ids.as_ptr(), count)
        };
        crate::result::check(res)
    }

    /// Deletes the application entity for `application_id`.
    pub fn delete_application_entity(&self, application_id: u64) -> crate::Result<()> {
        let res = unsafe { sys::nsDeleteApplicationEntity(application_id) };
        crate::result::check(res)
    }

    /// Deletes the application completely.
    pub fn delete_application_completely(&self, application_id: u64) -> crate::Result<()> {
        let res = unsafe { sys::nsDeleteApplicationCompletely(application_id) };
        crate::result::check(res)
    }

    /// Deletes redundant application entities.
    pub fn delete_redundant_application_entity(&self) -> crate::Result<()> {
        let res = unsafe { sys::nsDeleteRedundantApplicationEntity() };
        crate::result::check(res)
    }

    /// Returns whether the application entity can move to `storage_id`.
    pub fn is_application_entity_movable(
        &self,
        application_id: u64,
        storage_id: sys::NcmStorageId,
    ) -> crate::Result<bool> {
        let mut out = false;
        let res =
            unsafe { sys::nsIsApplicationEntityMovable(application_id, storage_id, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Moves the application entity to `storage_id`.
    pub fn move_application_entity(
        &self,
        application_id: u64,
        storage_id: sys::NcmStorageId,
    ) -> crate::Result<()> {
        let res = unsafe { sys::nsMoveApplicationEntity(application_id, storage_id) };
        crate::result::check(res)
    }

    /// Requests the application update info.
    pub fn request_application_update_info(
        &self,
        application_id: u64,
    ) -> crate::Result<AsyncValue> {
        request_async_value(|raw| unsafe {
            sys::nsRequestApplicationUpdateInfo(raw, application_id)
        })
    }

    /// Cancels the application download.
    pub fn cancel_application_download(&self, application_id: u64) -> crate::Result<()> {
        let res = unsafe { sys::nsCancelApplicationDownload(application_id) };
        crate::result::check(res)
    }

    /// Resumes the application download.
    pub fn resume_application_download(&self, application_id: u64) -> crate::Result<()> {
        let res = unsafe { sys::nsResumeApplicationDownload(application_id) };
        crate::result::check(res)
    }

    /// Checks the launch version for `application_id`.
    pub fn check_application_launch_version(&self, application_id: u64) -> crate::Result<()> {
        let res = unsafe { sys::nsCheckApplicationLaunchVersion(application_id) };
        crate::result::check(res)
    }

    /// Calculates the space needed to download `application_id`.
    ///
    /// Returns the storage id and the size in bytes.
    pub fn calculate_application_download_required_size(
        &self,
        application_id: u64,
    ) -> crate::Result<(sys::NcmStorageId, i64)> {
        let mut storage_id: sys::NcmStorageId = 0;
        let mut size: i64 = 0;
        let res = unsafe {
            sys::nsCalculateApplicationDownloadRequiredSize(
                application_id,
                &mut storage_id,
                &mut size,
            )
        };
        crate::result::check(res)?;
        Ok((storage_id, size))
    }

    /// Cleans the SD card.
    pub fn cleanup_sd_card(&self) -> crate::Result<()> {
        let res = unsafe { sys::nsCleanupSdCard() };
        crate::result::check(res)
    }

    /// Disables automatic delete for `application_id`.
    pub fn disable_application_auto_delete(&self, application_id: u64) -> crate::Result<()> {
        let res = unsafe { sys::nsDisableApplicationAutoDelete(application_id) };
        crate::result::check(res)
    }

    /// Enables automatic delete for `application_id`.
    pub fn enable_application_auto_delete(&self, application_id: u64) -> crate::Result<()> {
        let res = unsafe { sys::nsEnableApplicationAutoDelete(application_id) };
        crate::result::check(res)
    }

    /// Sets the termination result for `application_id`.
    pub fn set_application_terminate_result(
        &self,
        application_id: u64,
        res: crate::Error,
    ) -> crate::Result<()> {
        let out = unsafe { sys::nsSetApplicationTerminateResult(application_id, res.raw()) };
        crate::result::check(out)
    }

    /// Clears the termination result for `application_id`.
    pub fn clear_application_terminate_result(&self, application_id: u64) -> crate::Result<()> {
        let res = unsafe { sys::nsClearApplicationTerminateResult(application_id) };
        crate::result::check(res)
    }

    /// Gets the last unexpected SD card mount result.
    pub fn get_last_sdcard_mount_unexpected_result(&self) -> crate::Result<()> {
        let res = unsafe { sys::nsGetLastSdCardMountUnexpectedResult() };
        crate::result::check(res)
    }

    /// Opens a request server stopper.
    pub fn get_request_server_stopper(&self) -> crate::Result<RequestServerStopper<'_>> {
        let mut raw: sys::NsRequestServerStopper = unsafe { mem::zeroed() };
        let res = unsafe { sys::nsGetRequestServerStopper(&mut raw) };
        crate::result::check(res)?;
        Ok(RequestServerStopper {
            raw,
            _guard: PhantomData,
        })
    }

    /// Cancels the application apply delta.
    pub fn cancel_application_apply_delta(&self, application_id: u64) -> crate::Result<()> {
        let res = unsafe { sys::nsCancelApplicationApplyDelta(application_id) };
        crate::result::check(res)
    }

    /// Resumes the application apply delta.
    pub fn resume_application_apply_delta(&self, application_id: u64) -> crate::Result<()> {
        let res = unsafe { sys::nsResumeApplicationApplyDelta(application_id) };
        crate::result::check(res)
    }

    /// Calculates the space needed for the application apply delta.
    pub fn calculate_application_apply_delta_required_size(
        &self,
        application_id: u64,
    ) -> crate::Result<(sys::NcmStorageId, i64)> {
        let mut storage_id: sys::NcmStorageId = 0;
        let mut size: i64 = 0;
        let res = unsafe {
            sys::nsCalculateApplicationApplyDeltaRequiredSize(
                application_id,
                &mut storage_id,
                &mut size,
            )
        };
        crate::result::check(res)?;
        Ok((storage_id, size))
    }

    /// Resumes all downloads.
    pub fn resume_all(&self) -> crate::Result<()> {
        let res = unsafe { sys::nsResumeAll() };
        crate::result::check(res)
    }

    /// Returns the total and free storage size for `storage_id`.
    pub fn get_storage_size(&self, storage_id: sys::NcmStorageId) -> crate::Result<(i64, i64)> {
        let mut total: i64 = 0;
        let mut free: i64 = 0;
        let res = unsafe { sys::nsGetStorageSize(storage_id, &mut total, &mut free) };
        crate::result::check(res)?;
        Ok((total, free))
    }

    /// Requests an update for `application_id`.
    pub fn request_update_application2(&self, application_id: u64) -> crate::Result<AsyncResult> {
        request_async_result(|raw| unsafe { sys::nsRequestUpdateApplication2(raw, application_id) })
    }

    /// Deletes all user save data for `uid`.
    ///
    /// Returns a monitor that closes in `Drop`.
    pub fn delete_user_save_data_all(
        &self,
        uid: sys::AccountUid,
    ) -> crate::Result<DeleteUserSaveDataMonitor<'_>> {
        let mut raw: sys::NsProgressMonitorForDeleteUserSaveDataAll = unsafe { mem::zeroed() };
        let res = unsafe { sys::nsDeleteUserSaveDataAll(&mut raw, uid) };
        crate::result::check(res)?;
        Ok(DeleteUserSaveDataMonitor {
            raw,
            _guard: PhantomData,
        })
    }

    /// Deletes user system save data.
    pub fn delete_user_system_save_data(
        &self,
        uid: sys::AccountUid,
        system_save_data_id: u64,
    ) -> crate::Result<()> {
        let res = unsafe { sys::nsDeleteUserSystemSaveData(uid, system_save_data_id) };
        crate::result::check(res)
    }

    /// Deletes save data.
    pub fn delete_save_data(
        &self,
        save_data_space_id: sys::FsSaveDataSpaceId,
        save_data_id: u64,
    ) -> crate::Result<()> {
        let res = unsafe { sys::nsDeleteSaveData(save_data_space_id, save_data_id) };
        crate::result::check(res)
    }

    /// Unregisters the network service account for `uid`.
    pub fn unregister_network_service_account(&self, uid: sys::AccountUid) -> crate::Result<()> {
        let res = unsafe { sys::nsUnregisterNetworkServiceAccount(uid) };
        crate::result::check(res)
    }

    /// Unregisters the network service account and deletes its user save data.
    pub fn unregister_network_service_account_with_user_save_data_deletion(
        &self,
        uid: sys::AccountUid,
    ) -> crate::Result<()> {
        let res = unsafe { sys::nsUnregisterNetworkServiceAccountWithUserSaveDataDeletion(uid) };
        crate::result::check(res)
    }

    /// Requests the application control data download.
    pub fn request_download_application_control_data(
        &self,
        application_id: u64,
    ) -> crate::Result<AsyncResult> {
        request_async_result(|raw| unsafe {
            sys::nsRequestDownloadApplicationControlData(raw, application_id)
        })
    }

    /// Requests a game card registration check.
    pub fn request_check_game_card_registration(
        &self,
        application_id: u64,
    ) -> crate::Result<AsyncResult> {
        request_async_result(|raw| unsafe {
            sys::nsRequestCheckGameCardRegistration(raw, application_id)
        })
    }

    /// Requests game card registration gold points for `uid` and
    /// `application_id`.
    pub fn request_game_card_registration_gold_point(
        &self,
        uid: sys::AccountUid,
        application_id: u64,
    ) -> crate::Result<AsyncValue> {
        request_async_value(|raw| unsafe {
            sys::nsRequestGameCardRegistrationGoldPoint(raw, uid, application_id)
        })
    }

    /// Registers a game card for `uid` and `application_id`.
    ///
    /// libnx does not know what `unknown` means.
    pub fn request_register_game_card(
        &self,
        uid: sys::AccountUid,
        application_id: u64,
        unknown: i32,
    ) -> crate::Result<AsyncResult> {
        request_async_result(|raw| unsafe {
            sys::nsRequestRegisterGameCard(raw, uid, application_id, unknown)
        })
    }

    /// Returns whether a game card is inserted.
    pub fn is_game_card_inserted(&self) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::nsIsGameCardInserted(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Ensures game card access.
    pub fn ensure_game_card_access(&self) -> crate::Result<()> {
        let res = unsafe { sys::nsEnsureGameCardAccess() };
        crate::result::check(res)
    }

    /// Gets the last game card mount failure result.
    pub fn get_last_game_card_mount_failure_result(&self) -> crate::Result<()> {
        let res = unsafe { sys::nsGetLastGameCardMountFailureResult() };
        crate::result::check(res)
    }

    /// Lists application ids on the game card.
    ///
    /// Returns the total number of output entries.
    pub fn list_application_id_on_game_card(
        &self,
        application_ids: &mut [u64],
    ) -> crate::Result<usize> {
        let count = count_i32(application_ids.len());
        let mut total: sys::s32 = 0;
        let res = unsafe {
            sys::nsListApplicationIdOnGameCard(application_ids.as_mut_ptr(), count, &mut total)
        };
        crate::result::check(res)?;
        Ok(total.max(0) as usize)
    }

    /// Touches `application_id`.
    pub fn touch_application(&self, application_id: u64) -> crate::Result<()> {
        let res = unsafe { sys::nsTouchApplication(application_id) };
        crate::result::check(res)
    }

    /// Returns whether an update is requested for `application_id`.
    ///
    /// Returns `None` when the `flag` output is false.
    pub fn is_application_update_requested(
        &self,
        application_id: u64,
    ) -> crate::Result<Option<u32>> {
        let mut flag = false;
        let mut out: u32 = 0;
        let res =
            unsafe { sys::nsIsApplicationUpdateRequested(application_id, &mut flag, &mut out) };
        crate::result::check(res)?;
        Ok(if flag { Some(out) } else { None })
    }

    /// Withdraws the update request for `application_id`.
    pub fn withdraw_application_update_request(&self, application_id: u64) -> crate::Result<()> {
        let res = unsafe { sys::nsWithdrawApplicationUpdateRequest(application_id) };
        crate::result::check(res)
    }

    /// Returns whether any application entity is installed for
    /// `application_id`.
    pub fn is_any_application_entity_installed(&self, application_id: u64) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::nsIsAnyApplicationEntityInstalled(application_id, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Cleans unavailable add-on contents for `application_id` and `uid`.
    pub fn cleanup_unavailable_addon_contents(
        &self,
        application_id: u64,
        uid: sys::AccountUid,
    ) -> crate::Result<()> {
        let res = unsafe { sys::nsCleanupUnavailableAddOnContents(application_id, uid) };
        crate::result::check(res)
    }

    /// Estimates the size needed to move `application_id`.
    pub fn estimate_size_to_move(
        &self,
        storage_ids: &[u8],
        storage_id: sys::NcmStorageId,
        flags: u32,
        application_id: u64,
    ) -> crate::Result<i64> {
        let count = count_i32(storage_ids.len());
        let mut out: i64 = 0;
        let res = unsafe {
            sys::nsEstimateSizeToMove(
                storage_ids.as_ptr().cast_mut(),
                count,
                storage_id,
                flags,
                application_id,
                &mut out,
            )
        };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Formats the SD card.
    pub fn format_sdcard(&self) -> crate::Result<()> {
        let res = unsafe { sys::nsFormatSdCard() };
        crate::result::check(res)
    }

    /// Returns whether a system update is needed to format the SD card.
    pub fn needs_system_update_to_format_sdcard(&self) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::nsNeedsSystemUpdateToFormatSdCard(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the last unexpected SD card format result.
    pub fn get_last_sdcard_format_unexpected_result(&self) -> crate::Result<()> {
        let res = unsafe { sys::nsGetLastSdCardFormatUnexpectedResult() };
        crate::result::check(res)
    }

    /// Gets application views for `application_ids`.
    pub fn get_application_view(
        &self,
        views: &mut [sys::NsApplicationView],
        application_ids: &[u64],
    ) -> crate::Result<()> {
        let count = count_i32(views.len().min(application_ids.len()));
        // SAFETY: both slices have at least `count` entries.
        let res = unsafe {
            sys::nsGetApplicationView(views.as_mut_ptr(), application_ids.as_ptr(), count)
        };
        crate::result::check(res)
    }

    /// Gets the download error context for `application_id`.
    pub fn get_application_view_download_error_context(
        &self,
        application_id: u64,
    ) -> crate::Result<sys::ErrorContext> {
        let mut context: sys::ErrorContext = unsafe { mem::zeroed() };
        let res =
            unsafe { sys::nsGetApplicationViewDownloadErrorContext(application_id, &mut context) };
        crate::result::check(res)?;
        Ok(context)
    }

    /// Gets application views with promotion info for `application_ids`.
    pub fn get_application_view_with_promotion_info(
        &self,
        views: &mut [sys::NsApplicationViewWithPromotionInfo],
        application_ids: &[u64],
    ) -> crate::Result<()> {
        let count = count_i32(views.len().min(application_ids.len()));
        // SAFETY: both slices have at least `count` entries.
        let res = unsafe {
            sys::nsGetApplicationViewWithPromotionInfo(
                views.as_mut_ptr(),
                application_ids.as_ptr(),
                count,
            )
        };
        crate::result::check(res)
    }

    /// Requests prepurchased rights download for `application_id`.
    pub fn request_download_application_prepurchased_rights(
        &self,
        application_id: u64,
    ) -> crate::Result<AsyncResult> {
        request_async_result(|raw| unsafe {
            sys::nsRequestDownloadApplicationPrepurchasedRights(raw, application_id)
        })
    }

    /// Generates the system delivery info.
    pub fn get_system_delivery_info(&self) -> crate::Result<sys::NsSystemDeliveryInfo> {
        let mut info: sys::NsSystemDeliveryInfo = unsafe { mem::zeroed() };
        let res = unsafe { sys::nsGetSystemDeliveryInfo(&mut info) };
        crate::result::check(res)?;
        Ok(info)
    }

    /// Selects the latest system delivery info from `sys_list`.
    ///
    /// Returns the selected index, or `-1` when none matches.
    pub fn select_latest_system_delivery_info(
        &self,
        sys_list: &[sys::NsSystemDeliveryInfo],
        base_info: &sys::NsSystemDeliveryInfo,
        app_list: &[sys::NsApplicationDeliveryInfo],
    ) -> crate::Result<i32> {
        let mut index: sys::s32 = -1;
        // SAFETY: all slices and outputs are valid and the `ns` guard is
        // open.
        let res = unsafe {
            sys::nsSelectLatestSystemDeliveryInfo(
                sys_list.as_ptr(),
                count_i32(sys_list.len()),
                base_info,
                app_list.as_ptr(),
                count_i32(app_list.len()),
                &mut index,
            )
        };
        crate::result::check(res)?;
        Ok(index)
    }

    /// Verifies the delivery protocol version of `info`.
    pub fn verify_delivery_protocol_version(
        &self,
        info: &sys::NsSystemDeliveryInfo,
    ) -> crate::Result<()> {
        let res = unsafe { sys::nsVerifyDeliveryProtocolVersion(info) };
        crate::result::check(res)
    }

    /// Gets application delivery info entries for `application_id`.
    ///
    /// Returns the total number of output entries.
    pub fn get_application_delivery_info(
        &self,
        info: &mut [sys::NsApplicationDeliveryInfo],
        application_id: u64,
        attr: u32,
    ) -> crate::Result<usize> {
        let count = count_i32(info.len());
        let mut total: sys::s32 = 0;
        let res = unsafe {
            sys::nsGetApplicationDeliveryInfo(
                info.as_mut_ptr(),
                count,
                application_id,
                attr,
                &mut total,
            )
        };
        crate::result::check(res)?;
        Ok(total.max(0) as usize)
    }

    /// Returns whether all contents are available to deliver `info`.
    pub fn has_all_contents_to_deliver(
        &self,
        info: &sys::NsApplicationDeliveryInfo,
    ) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::nsHasAllContentsToDeliver(info, 1, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Compares the application versions of two delivery infos.
    pub fn compare_application_delivery_info(
        &self,
        info0: &sys::NsApplicationDeliveryInfo,
        info1: &sys::NsApplicationDeliveryInfo,
    ) -> crate::Result<i32> {
        let mut out: sys::s32 = 0;
        let res = unsafe { sys::nsCompareApplicationDeliveryInfo(info0, 1, info1, 1, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns whether `info1` can deliver to `info0`.
    pub fn can_deliver_application(
        &self,
        info0: Option<&sys::NsApplicationDeliveryInfo>,
        info1: &sys::NsApplicationDeliveryInfo,
    ) -> crate::Result<bool> {
        let mut out = false;
        let (ptr0, count0) = match info0 {
            Some(info) => (info as *const sys::NsApplicationDeliveryInfo, 1),
            None => (core::ptr::null(), 0),
        };
        let res = unsafe { sys::nsCanDeliverApplication(ptr0, count0, info1, 1, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Lists content meta keys to deliver an application.
    ///
    /// Returns the total number of output entries.
    pub fn list_content_meta_key_to_deliver_application(
        &self,
        meta: &mut [sys::NcmContentMetaKey],
        meta_index: i32,
        info: &sys::NsApplicationDeliveryInfo,
    ) -> crate::Result<usize> {
        let count = count_i32(meta.len());
        let mut total: sys::s32 = 0;
        let res = unsafe {
            sys::nsListContentMetaKeyToDeliverApplication(
                meta.as_mut_ptr(),
                count,
                meta_index,
                info,
                1,
                &mut total,
            )
        };
        crate::result::check(res)?;
        Ok(total.max(0) as usize)
    }

    /// Returns whether a system update is needed to deliver the application.
    pub fn needs_system_update_to_deliver_application(
        &self,
        info: &sys::NsApplicationDeliveryInfo,
        sys_info: &sys::NsSystemDeliveryInfo,
    ) -> crate::Result<bool> {
        let mut out = false;
        let res =
            unsafe { sys::nsNeedsSystemUpdateToDeliverApplication(info, 1, sys_info, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Estimates the required size for the content meta keys.
    pub fn estimate_required_size(&self, meta: &[sys::NcmContentMetaKey]) -> crate::Result<i64> {
        let mut out: i64 = 0;
        let res =
            unsafe { sys::nsEstimateRequiredSize(meta.as_ptr(), count_i32(meta.len()), &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Requests receiving an application from a server.
    pub fn request_receive_application(
        &self,
        addr: u32,
        port: u16,
        application_id: u64,
        meta: &[sys::NcmContentMetaKey],
        storage_id: sys::NcmStorageId,
    ) -> crate::Result<AsyncResult> {
        request_async_result(|raw| unsafe {
            sys::nsRequestReceiveApplication(
                raw,
                addr,
                port,
                application_id,
                meta.as_ptr(),
                count_i32(meta.len()),
                storage_id,
            )
        })
    }

    /// Commits the received application.
    pub fn commit_receive_application(&self, application_id: u64) -> crate::Result<()> {
        let res = unsafe { sys::nsCommitReceiveApplication(application_id) };
        crate::result::check(res)
    }

    /// Gets the receive application progress.
    pub fn get_receive_application_progress(
        &self,
        application_id: u64,
    ) -> crate::Result<sys::NsReceiveApplicationProgress> {
        let mut out: sys::NsReceiveApplicationProgress = unsafe { mem::zeroed() };
        let res = unsafe { sys::nsGetReceiveApplicationProgress(application_id, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Requests sending an application to a server.
    pub fn request_send_application(
        &self,
        addr: u32,
        port: u16,
        application_id: u64,
        meta: &[sys::NcmContentMetaKey],
    ) -> crate::Result<AsyncResult> {
        request_async_result(|raw| unsafe {
            sys::nsRequestSendApplication(
                raw,
                addr,
                port,
                application_id,
                meta.as_ptr(),
                count_i32(meta.len()),
            )
        })
    }

    /// Gets the send application progress.
    pub fn get_send_application_progress(
        &self,
        application_id: u64,
    ) -> crate::Result<sys::NsSendApplicationProgress> {
        let mut out: sys::NsSendApplicationProgress = unsafe { mem::zeroed() };
        let res = unsafe { sys::nsGetSendApplicationProgress(application_id, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Compares the system update versions of two delivery infos.
    pub fn compare_system_delivery_info(
        &self,
        info0: &sys::NsSystemDeliveryInfo,
        info1: &sys::NsSystemDeliveryInfo,
    ) -> crate::Result<i32> {
        let mut out: sys::s32 = 0;
        let res = unsafe { sys::nsCompareSystemDeliveryInfo(info0, info1, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Lists not committed content meta entries.
    ///
    /// Returns the total number of output entries.
    ///
    /// libnx does not know what `unknown` means.
    pub fn list_not_committed_content_meta(
        &self,
        meta: &mut [sys::NcmContentMetaKey],
        application_id: u64,
        unknown: i32,
    ) -> crate::Result<usize> {
        let count = count_i32(meta.len());
        let mut total: sys::s32 = 0;
        let res = unsafe {
            sys::nsListNotCommittedContentMeta(
                meta.as_mut_ptr(),
                count,
                application_id,
                unknown,
                &mut total,
            )
        };
        crate::result::check(res)?;
        Ok(total.max(0) as usize)
    }

    /// Calculates the SHA-256 hash of the application delivery info.
    pub fn get_application_delivery_info_hash(
        &self,
        info: &[sys::NsApplicationDeliveryInfo],
        out_hash: &mut [u8; 0x20],
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::nsGetApplicationDeliveryInfoHash(
                info.as_ptr(),
                count_i32(info.len()),
                out_hash.as_mut_ptr(),
            )
        };
        crate::result::check(res)
    }

    /// Gets the termination result for `application_id`.
    ///
    /// Returns `None` when the result code is zero.
    pub fn get_application_terminate_result(
        &self,
        application_id: u64,
    ) -> crate::Result<Option<crate::Error>> {
        let mut out: sys::Result = 0;
        let res = unsafe { sys::nsGetApplicationTerminateResult(application_id, &mut out) };
        crate::result::check(res)?;
        Ok(crate::Error::from_raw(out))
    }

    /// Gets application rights on the client for `application_id`.
    ///
    /// Returns the total number of output entries.
    pub fn get_application_rights_on_client(
        &self,
        rights: &mut [sys::NsApplicationRightsOnClient],
        application_id: u64,
        uid: sys::AccountUid,
        flags: u32,
    ) -> crate::Result<usize> {
        let count = count_i32(rights.len());
        let mut total: sys::s32 = 0;
        let res = unsafe {
            sys::nsGetApplicationRightsOnClient(
                rights.as_mut_ptr(),
                count,
                application_id,
                uid,
                flags,
                &mut total,
            )
        };
        crate::result::check(res)?;
        Ok(total.max(0) as usize)
    }

    /// Requests resolution of a no download rights error.
    pub fn request_no_download_rights_error_resolution(
        &self,
        application_id: u64,
    ) -> crate::Result<AsyncValue> {
        request_async_value(|raw| unsafe {
            sys::nsRequestNoDownloadRightsErrorResolution(raw, application_id)
        })
    }

    /// Requests resolving the no download rights error.
    pub fn request_resolve_no_download_rights_error(
        &self,
        application_id: u64,
    ) -> crate::Result<AsyncValue> {
        request_async_value(|raw| unsafe {
            sys::nsRequestResolveNoDownloadRightsError(raw, application_id)
        })
    }

    /// Gets the promotion info for `application_id` and `uid`.
    pub fn get_promotion_info(
        &self,
        application_id: u64,
        uid: sys::AccountUid,
    ) -> crate::Result<sys::NsPromotionInfo> {
        let mut promotion: sys::NsPromotionInfo = unsafe { mem::zeroed() };
        let res = unsafe { sys::nsGetPromotionInfo(&mut promotion, application_id, uid) };
        crate::result::check(res)?;
        Ok(promotion)
    }

    /// Clears the download task status list.
    pub fn clear_task_status_list(&self) -> crate::Result<()> {
        let res = unsafe { sys::nsClearTaskStatusList() };
        crate::result::check(res)
    }

    /// Requests the download task list.
    pub fn request_download_task_list(&self) -> crate::Result<()> {
        let res = unsafe { sys::nsRequestDownloadTaskList() };
        crate::result::check(res)
    }

    /// Requests ensuring a download task.
    pub fn request_ensure_download_task(&self) -> crate::Result<AsyncResult> {
        request_async_result(|raw| unsafe { sys::nsRequestEnsureDownloadTask(raw) })
    }

    /// Lists download task status entries.
    ///
    /// Returns the total number of output entries.
    pub fn list_download_task_status(
        &self,
        tasks: &mut [sys::NsDownloadTaskStatus],
    ) -> crate::Result<usize> {
        let count = count_i32(tasks.len());
        let mut total: sys::s32 = 0;
        let res = unsafe { sys::nsListDownloadTaskStatus(tasks.as_mut_ptr(), count, &mut total) };
        crate::result::check(res)?;
        Ok(total.max(0) as usize)
    }

    /// Requests the download task list data.
    pub fn request_download_task_list_data(&self) -> crate::Result<AsyncValue> {
        request_async_value(|raw| unsafe { sys::nsRequestDownloadTaskListData(raw) })
    }

    /// Tries to commit the current application download task.
    pub fn try_commit_current_application_download_task(&self) -> crate::Result<()> {
        let res = unsafe { sys::nsTryCommitCurrentApplicationDownloadTask() };
        crate::result::check(res)
    }

    /// Enables download task auto commit.
    pub fn enable_auto_commit(&self) -> crate::Result<()> {
        let res = unsafe { sys::nsEnableAutoCommit() };
        crate::result::check(res)
    }

    /// Disables download task auto commit.
    pub fn disable_auto_commit(&self) -> crate::Result<()> {
        let res = unsafe { sys::nsDisableAutoCommit() };
        crate::result::check(res)
    }

    /// Triggers the dynamic commit event.
    pub fn trigger_dynamic_commit_event(&self) -> crate::Result<()> {
        let res = unsafe { sys::nsTriggerDynamicCommitEvent() };
        crate::result::check(res)
    }

    /// Calculates the occupied size for `application_id`.
    pub fn calculate_application_occupied_size(
        &self,
        application_id: u64,
    ) -> crate::Result<sys::NsApplicationOccupiedSize> {
        let mut out: sys::NsApplicationOccupiedSize = unsafe { mem::zeroed() };
        let res = unsafe { sys::nsCalculateApplicationOccupiedSize(application_id, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Checks the SD card mount status.
    pub fn check_sdcard_mount_status(&self) -> crate::Result<()> {
        let res = unsafe { sys::nsCheckSdCardMountStatus() };
        crate::result::check(res)
    }

    /// Gets the total space size for `storage_id`.
    pub fn get_total_space_size(&self, storage_id: sys::NcmStorageId) -> crate::Result<i64> {
        let mut size: i64 = 0;
        let res = unsafe { sys::nsGetTotalSpaceSize(storage_id, &mut size) };
        crate::result::check(res)?;
        Ok(size)
    }

    /// Gets the free space size for `storage_id`.
    pub fn get_free_space_size(&self, storage_id: sys::NcmStorageId) -> crate::Result<i64> {
        let mut size: i64 = 0;
        let res = unsafe { sys::nsGetFreeSpaceSize(storage_id, &mut size) };
        crate::result::check(res)?;
        Ok(size)
    }

    /// Counts application content meta entries.
    pub fn count_application_content_meta(&self, application_id: u64) -> crate::Result<i32> {
        let mut out: sys::s32 = 0;
        let res = unsafe { sys::nsCountApplicationContentMeta(application_id, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Lists application content meta status entries.
    ///
    /// Returns the total number of output entries.
    pub fn list_application_content_meta_status(
        &self,
        application_id: u64,
        index: i32,
        list: &mut [sys::NsApplicationContentMetaStatus],
    ) -> crate::Result<usize> {
        let count = count_i32(list.len());
        let mut total: sys::s32 = 0;
        let res = unsafe {
            sys::nsListApplicationContentMetaStatus(
                application_id,
                index,
                list.as_mut_ptr(),
                count,
                &mut total,
            )
        };
        crate::result::check(res)?;
        Ok(total.max(0) as usize)
    }

    /// Returns whether any application is running.
    pub fn is_any_application_running(&self) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::nsIsAnyApplicationRunning(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Requests linking a device to `uid`.
    pub fn request_link_device(&self, uid: sys::AccountUid) -> crate::Result<AsyncResult> {
        request_async_result(|raw| unsafe { sys::nsRequestLinkDevice(raw, uid) })
    }

    /// Requests a rights sync.
    pub fn request_sync_rights(&self) -> crate::Result<AsyncResult> {
        request_async_result(|raw| unsafe { sys::nsRequestSyncRights(raw) })
    }

    /// Requests unlinking a device from `uid`.
    pub fn request_unlink_device(&self, uid: sys::AccountUid) -> crate::Result<AsyncResult> {
        request_async_result(|raw| unsafe { sys::nsRequestUnlinkDevice(raw, uid) })
    }
}

impl Drop for Ns {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `ns` service.
        unsafe {
            sys::nsExit();
        }
        NS_OPEN.release();
    }
}

/// A request server stopper child session.
pub struct RequestServerStopper<'a> {
    raw: sys::NsRequestServerStopper,
    _guard: PhantomData<&'a Ns>,
}

impl Drop for RequestServerStopper<'_> {
    fn drop(&mut self) {
        // SAFETY: this session was opened by the `ns` service and is owned
        // here.
        unsafe {
            sys::nsRequestServerStopperClose(&mut self.raw);
        }
    }
}

/// A progress monitor for deleting all user save data.
pub struct DeleteUserSaveDataMonitor<'a> {
    raw: sys::NsProgressMonitorForDeleteUserSaveDataAll,
    _guard: PhantomData<&'a Ns>,
}

impl DeleteUserSaveDataMonitor<'_> {
    /// Returns whether the operation finished.
    pub fn is_finished(&mut self) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe {
            sys::nsProgressMonitorForDeleteUserSaveDataAllIsFinished(&mut self.raw, &mut out)
        };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns the operation result when it is finished.
    pub fn get_result(&mut self) -> crate::Result<()> {
        // SAFETY: the monitor is open.
        let res = unsafe { sys::nsProgressMonitorForDeleteUserSaveDataAllGetResult(&mut self.raw) };
        crate::result::check(res)
    }

    /// Gets the progress of the operation.
    pub fn get_progress(&mut self) -> crate::Result<sys::NsProgressForDeleteUserSaveDataAll> {
        let mut progress: sys::NsProgressForDeleteUserSaveDataAll = unsafe { mem::zeroed() };
        let res = unsafe {
            sys::nsProgressMonitorForDeleteUserSaveDataAllGetProgress(&mut self.raw, &mut progress)
        };
        crate::result::check(res)?;
        Ok(progress)
    }
}

impl Drop for DeleteUserSaveDataMonitor<'_> {
    fn drop(&mut self) {
        // SAFETY: this monitor was opened by `delete_user_save_data_all` and
        // is owned here.
        let _ = unsafe { sys::nsProgressMonitorForDeleteUserSaveDataAllClose(&mut self.raw) };
    }
}

/// An asynchronous result session opened by an `ns` or `ns:su` request.
pub struct AsyncResult {
    raw: sys::AsyncResult,
}

impl AsyncResult {
    /// Waits for the operation to finish.
    pub fn wait(&mut self, timeout_ns: u64) -> crate::Result<()> {
        let res = unsafe { sys::asyncResultWait(&mut self.raw, timeout_ns) };
        crate::result::check(res)
    }

    /// Waits for the operation to finish and gets its result.
    pub fn get(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::asyncResultGet(&mut self.raw) };
        crate::result::check(res)
    }

    /// Cancels the operation.
    pub fn cancel(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::asyncResultCancel(&mut self.raw) };
        crate::result::check(res)
    }

    /// Gets the error context from the operation.
    pub fn error_context(&mut self) -> crate::Result<sys::ErrorContext> {
        let mut context: sys::ErrorContext = unsafe { mem::zeroed() };
        let res = unsafe { sys::asyncResultGetErrorContext(&mut self.raw, &mut context) };
        crate::result::check(res)?;
        Ok(context)
    }
}

impl Drop for AsyncResult {
    fn drop(&mut self) {
        // SAFETY: this async session was opened by an `ns` request and is
        // owned here.
        unsafe {
            sys::asyncResultClose(&mut self.raw);
        }
    }
}

/// An asynchronous value session opened by an `ns` or `ns:su` request.
pub struct AsyncValue {
    raw: sys::AsyncValue,
}

impl AsyncValue {
    /// Waits for the operation to finish.
    pub fn wait(&mut self, timeout_ns: u64) -> crate::Result<()> {
        let res = unsafe { sys::asyncValueWait(&mut self.raw, timeout_ns) };
        crate::result::check(res)
    }

    /// Gets the value size in bytes.
    pub fn size(&mut self) -> crate::Result<u64> {
        let mut size: u64 = 0;
        let res = unsafe { sys::asyncValueGetSize(&mut self.raw, &mut size) };
        crate::result::check(res)?;
        Ok(size)
    }

    /// Gets the value into `buffer`.
    pub fn get(&mut self, buffer: &mut [u8]) -> crate::Result<()> {
        let res =
            unsafe { sys::asyncValueGet(&mut self.raw, buffer.as_mut_ptr().cast(), buffer.len()) };
        crate::result::check(res)
    }

    /// Cancels the operation.
    pub fn cancel(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::asyncValueCancel(&mut self.raw) };
        crate::result::check(res)
    }

    /// Gets the error context from the operation.
    pub fn error_context(&mut self) -> crate::Result<sys::ErrorContext> {
        let mut context: sys::ErrorContext = unsafe { mem::zeroed() };
        let res = unsafe { sys::asyncValueGetErrorContext(&mut self.raw, &mut context) };
        crate::result::check(res)?;
        Ok(context)
    }
}

impl Drop for AsyncValue {
    fn drop(&mut self) {
        // SAFETY: this async session was opened by an `ns` request and is
        // owned here.
        unsafe {
            sys::asyncValueClose(&mut self.raw);
        }
    }
}

/// An exclusive guard for the global `ns:vm` service.
pub struct Nsvm {
    _private: (),
}

impl Nsvm {
    /// Initializes the `ns:vm` service.
    ///
    /// Returns `None` when another [`Nsvm`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !NSVM_OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only `ns:vm` guard.
        let res = unsafe { sys::nsvmInitialize() };
        if let Err(err) = crate::result::check(res) {
            NSVM_OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Returns whether the update vulnerability is needed.
    pub fn needs_update_vulnerability(&self) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::nsvmNeedsUpdateVulnerability(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the safe system version.
    pub fn get_safe_system_version(&self) -> crate::Result<sys::NcmContentMetaKey> {
        let mut out: sys::NcmContentMetaKey = unsafe { mem::zeroed() };
        let res = unsafe { sys::nsvmGetSafeSystemVersion(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }
}

impl Drop for Nsvm {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `ns:vm` service.
        unsafe {
            sys::nsvmExit();
        }
        NSVM_OPEN.release();
    }
}

/// An exclusive guard for the global `ns:dev` service.
pub struct Nsdev {
    _private: (),
}

impl Nsdev {
    /// Initializes the `ns:dev` service.
    ///
    /// Returns `None` when another [`Nsdev`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !NSDEV_OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only `ns:dev` guard.
        let res = unsafe { sys::nsdevInitialize() };
        if let Err(err) = crate::result::check(res) {
            NSDEV_OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Launches a program from `properties`.
    pub fn launch_program(
        &self,
        properties: &sys::NsLaunchProperties,
        flags: u32,
    ) -> crate::Result<u64> {
        let mut pid: u64 = 0;
        let res = unsafe { sys::nsdevLaunchProgram(&mut pid, properties, flags) };
        crate::result::check(res)?;
        Ok(pid)
    }

    /// Terminates the process with `pid`.
    pub fn terminate_process(&self, pid: u64) -> crate::Result<()> {
        let res = unsafe { sys::nsdevTerminateProcess(pid) };
        crate::result::check(res)
    }

    /// Terminates the program with `tid`.
    pub fn terminate_program(&self, tid: u64) -> crate::Result<()> {
        let res = unsafe { sys::nsdevTerminateProgram(tid) };
        crate::result::check(res)
    }

    /// Gets the shell event info.
    pub fn get_shell_event_info(&self) -> crate::Result<sys::NsShellEventInfo> {
        let mut out: sys::NsShellEventInfo = unsafe { mem::zeroed() };
        let res = unsafe { sys::nsdevGetShellEventInfo(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Terminates the application.
    pub fn terminate_application(&self) -> crate::Result<()> {
        let res = unsafe { sys::nsdevTerminateApplication() };
        crate::result::check(res)
    }

    /// Prepares launch properties from a host path.
    pub fn prepare_launch_program_from_host(
        &self,
        path: &CStr,
    ) -> crate::Result<sys::NsLaunchProperties> {
        let mut out: sys::NsLaunchProperties = unsafe { mem::zeroed() };
        let res = unsafe {
            sys::nsdevPrepareLaunchProgramFromHost(&mut out, path.as_ptr(), path.to_bytes().len())
        };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Launches an application for development.
    pub fn launch_application_for_develop(
        &self,
        application_id: u64,
        flags: u32,
    ) -> crate::Result<u64> {
        let mut pid: u64 = 0;
        let res = unsafe { sys::nsdevLaunchApplicationForDevelop(&mut pid, application_id, flags) };
        crate::result::check(res)?;
        Ok(pid)
    }

    /// Launches an application from a host path.
    pub fn launch_application_from_host(&self, path: &CStr, flags: u32) -> crate::Result<u64> {
        let mut pid: u64 = 0;
        let res = unsafe {
            sys::nsdevLaunchApplicationFromHost(
                &mut pid,
                path.as_ptr(),
                path.to_bytes().len(),
                flags,
            )
        };
        crate::result::check(res)?;
        Ok(pid)
    }

    /// Launches an application for development with explicit storage ids.
    pub fn launch_application_with_storage_id_for_develop(
        &self,
        application_id: u64,
        flags: u32,
        app_storage_id: u8,
        patch_storage_id: u8,
    ) -> crate::Result<u64> {
        let mut pid: u64 = 0;
        let res = unsafe {
            sys::nsdevLaunchApplicationWithStorageIdForDevelop(
                &mut pid,
                application_id,
                flags,
                app_storage_id,
                patch_storage_id,
            )
        };
        crate::result::check(res)?;
        Ok(pid)
    }

    /// Returns whether the system memory resource limit is boosted.
    pub fn is_system_memory_resource_limit_boosted(&self) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::nsdevIsSystemMemoryResourceLimitBoosted(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the running application process id for development.
    pub fn get_running_application_process_id_for_develop(&self) -> crate::Result<u64> {
        let mut pid: u64 = 0;
        let res = unsafe { sys::nsdevGetRunningApplicationProcessIdForDevelop(&mut pid) };
        crate::result::check(res)?;
        Ok(pid)
    }

    /// Sets whether the current application rights environment can be active.
    pub fn set_current_application_rights_environment_can_be_active(
        &self,
        can_be_active: bool,
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::nsdevSetCurrentApplicationRightsEnvironmentCanBeActiveForDevelop(can_be_active)
        };
        crate::result::check(res)
    }
}

impl Drop for Nsdev {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `ns:dev` service.
        unsafe {
            sys::nsdevExit();
        }
        NSDEV_OPEN.release();
    }
}

/// An exclusive guard for the global `ns:su` service.
pub struct Nssu {
    _private: (),
}

impl Nssu {
    /// Initializes the `ns:su` service.
    ///
    /// Returns `None` when another [`Nssu`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !NSSU_OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only `ns:su` guard.
        let res = unsafe { sys::nssuInitialize() };
        if let Err(err) = crate::result::check(res) {
            NSSU_OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Gets the background network update state.
    pub fn get_background_network_update_state(
        &self,
    ) -> crate::Result<sys::NsBackgroundNetworkUpdateState> {
        let mut out: sys::NsBackgroundNetworkUpdateState = 0;
        let res = unsafe { sys::nssuGetBackgroundNetworkUpdateState(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Opens a system update control session.
    pub fn open_system_update_control(&self) -> crate::Result<SystemUpdateControl<'_>> {
        let mut raw: sys::NsSystemUpdateControl = unsafe { mem::zeroed() };
        let res = unsafe { sys::nssuOpenSystemUpdateControl(&mut raw) };
        crate::result::check(res)?;
        Ok(SystemUpdateControl {
            raw,
            _guard: PhantomData,
        })
    }

    /// Notifies that the exFAT driver is required.
    pub fn notify_exfat_driver_required(&self) -> crate::Result<()> {
        let res = unsafe { sys::nssuNotifyExFatDriverRequired() };
        crate::result::check(res)
    }

    /// Clears the exFAT driver status for debug.
    pub fn clear_exfat_driver_status_for_debug(&self) -> crate::Result<()> {
        let res = unsafe { sys::nssuClearExFatDriverStatusForDebug() };
        crate::result::check(res)
    }

    /// Requests a background network update.
    pub fn request_background_network_update(&self) -> crate::Result<()> {
        let res = unsafe { sys::nssuRequestBackgroundNetworkUpdate() };
        crate::result::check(res)
    }

    /// Notifies a background network update for `key`.
    pub fn notify_background_network_update(
        &self,
        key: &sys::NcmContentMetaKey,
    ) -> crate::Result<()> {
        let res = unsafe { sys::nssuNotifyBackgroundNetworkUpdate(key) };
        crate::result::check(res)
    }

    /// Notifies that the exFAT driver is downloaded for debug.
    pub fn notify_exfat_driver_downloaded_for_debug(&self) -> crate::Result<()> {
        let res = unsafe { sys::nssuNotifyExFatDriverDownloadedForDebug() };
        crate::result::check(res)
    }

    /// Notifies a system update for content delivery.
    pub fn notify_system_update_for_content_delivery(&self) -> crate::Result<()> {
        let res = unsafe { sys::nssuNotifySystemUpdateForContentDelivery() };
        crate::result::check(res)
    }

    /// Prepares for shutdown.
    pub fn prepare_shutdown(&self) -> crate::Result<()> {
        let res = unsafe { sys::nssuPrepareShutdown() };
        crate::result::check(res)
    }

    /// Destroys the system update task.
    pub fn destroy_system_update_task(&self) -> crate::Result<()> {
        let res = unsafe { sys::nssuDestroySystemUpdateTask() };
        crate::result::check(res)
    }

    /// Requests sending a system update to a server.
    pub fn request_send_system_update(
        &self,
        addr: u32,
        port: u16,
        info: &mut sys::NsSystemDeliveryInfo,
    ) -> crate::Result<AsyncResult> {
        request_async_result(|raw| unsafe {
            sys::nssuRequestSendSystemUpdate(raw, addr, port, info)
        })
    }

    /// Gets the send system update progress.
    pub fn get_send_system_update_progress(&self) -> crate::Result<sys::NsSystemUpdateProgress> {
        let mut out: sys::NsSystemUpdateProgress = unsafe { mem::zeroed() };
        let res = unsafe { sys::nssuGetSendSystemUpdateProgress(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }
}

impl Drop for Nssu {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `ns:su` service.
        unsafe {
            sys::nssuExit();
        }
        NSSU_OPEN.release();
    }
}

/// A system update control session from the `ns:su` service.
pub struct SystemUpdateControl<'a> {
    raw: sys::NsSystemUpdateControl,
    _guard: PhantomData<&'a Nssu>,
}

impl SystemUpdateControl<'_> {
    /// Returns whether a downloaded update is pending install.
    pub fn has_downloaded(&mut self) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::nssuControlHasDownloaded(&mut self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Requests a check for the latest update.
    pub fn request_check_latest_update(&mut self) -> crate::Result<AsyncValue> {
        request_async_value(|raw| unsafe {
            sys::nssuControlRequestCheckLatestUpdate(&mut self.raw, raw)
        })
    }

    /// Requests a download of the latest update.
    pub fn request_download_latest_update(&mut self) -> crate::Result<AsyncResult> {
        request_async_result(|raw| unsafe {
            sys::nssuControlRequestDownloadLatestUpdate(&mut self.raw, raw)
        })
    }

    /// Gets the download progress.
    pub fn get_download_progress(&mut self) -> crate::Result<sys::NsSystemUpdateProgress> {
        let mut out: sys::NsSystemUpdateProgress = unsafe { mem::zeroed() };
        let res = unsafe { sys::nssuControlGetDownloadProgress(&mut self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Applies the downloaded update.
    pub fn apply_downloaded_update(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::nssuControlApplyDownloadedUpdate(&mut self.raw) };
        crate::result::check(res)
    }

    /// Requests preparing a card update.
    pub fn request_prepare_card_update(&mut self) -> crate::Result<AsyncResult> {
        request_async_result(|raw| unsafe {
            sys::nssuControlRequestPrepareCardUpdate(&mut self.raw, raw)
        })
    }

    /// Gets the prepare card update progress.
    pub fn get_prepare_card_update_progress(
        &mut self,
    ) -> crate::Result<sys::NsSystemUpdateProgress> {
        let mut out: sys::NsSystemUpdateProgress = unsafe { mem::zeroed() };
        let res = unsafe { sys::nssuControlGetPrepareCardUpdateProgress(&mut self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Returns whether a card update was prepared.
    pub fn has_prepared_card_update(&mut self) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::nssuControlHasPreparedCardUpdate(&mut self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Applies the prepared card update.
    pub fn apply_card_update(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::nssuControlApplyCardUpdate(&mut self.raw) };
        crate::result::check(res)
    }

    /// Gets the size of downloaded EULA data at `path`.
    pub fn get_downloaded_eula_data_size(&mut self, path: &CStr) -> crate::Result<u64> {
        let mut filesize: u64 = 0;
        let res = unsafe {
            sys::nssuControlGetDownloadedEulaDataSize(&mut self.raw, path.as_ptr(), &mut filesize)
        };
        crate::result::check(res)?;
        Ok(filesize)
    }

    /// Gets downloaded EULA data at `path` into `buffer`.
    ///
    /// Returns the file size.
    pub fn get_downloaded_eula_data(
        &mut self,
        path: &CStr,
        buffer: &mut [u8],
    ) -> crate::Result<u64> {
        let mut filesize: u64 = 0;
        let res = unsafe {
            sys::nssuControlGetDownloadedEulaData(
                &mut self.raw,
                path.as_ptr(),
                buffer.as_mut_ptr().cast(),
                buffer.len(),
                &mut filesize,
            )
        };
        crate::result::check(res)?;
        Ok(filesize)
    }

    /// Sets up a card update with an automatically allocated transfer memory
    /// buffer.
    pub fn setup_card_update(&mut self) -> crate::Result<()> {
        // SAFETY: a null buffer with the default size lets libnx allocate the
        // transfer memory buffer.
        let res = unsafe {
            sys::nssuControlSetupCardUpdate(
                &mut self.raw,
                core::ptr::null_mut(),
                sys::NSSU_CARDUPDATE_TMEM_SIZE_DEFAULT as usize,
            )
        };
        crate::result::check(res)
    }

    /// Gets the size of prepared card update EULA data at `path`.
    pub fn get_prepared_card_update_eula_data_size(&mut self, path: &CStr) -> crate::Result<u64> {
        let mut filesize: u64 = 0;
        let res = unsafe {
            sys::nssuControlGetPreparedCardUpdateEulaDataSize(
                &mut self.raw,
                path.as_ptr(),
                &mut filesize,
            )
        };
        crate::result::check(res)?;
        Ok(filesize)
    }

    /// Gets prepared card update EULA data at `path` into `buffer`.
    ///
    /// Returns the file size.
    pub fn get_prepared_card_update_eula_data(
        &mut self,
        path: &CStr,
        buffer: &mut [u8],
    ) -> crate::Result<u64> {
        let mut filesize: u64 = 0;
        let res = unsafe {
            sys::nssuControlGetPreparedCardUpdateEulaData(
                &mut self.raw,
                path.as_ptr(),
                buffer.as_mut_ptr().cast(),
                buffer.len(),
                &mut filesize,
            )
        };
        crate::result::check(res)?;
        Ok(filesize)
    }

    /// Sets up a card update through the system updater with an automatically
    /// allocated transfer memory buffer.
    pub fn setup_card_update_via_system_updater(&mut self) -> crate::Result<()> {
        // SAFETY: a null buffer with the default size lets libnx allocate the
        // transfer memory buffer.
        let res = unsafe {
            sys::nssuControlSetupCardUpdateViaSystemUpdater(
                &mut self.raw,
                core::ptr::null_mut(),
                sys::NSSU_CARDUPDATE_TMEM_SIZE_DEFAULT as usize,
            )
        };
        crate::result::check(res)
    }

    /// Returns whether a system update was received.
    pub fn has_received(&mut self) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::nssuControlHasReceived(&mut self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Requests receiving a system update from a server.
    pub fn request_receive_system_update(
        &mut self,
        addr: u32,
        port: u16,
        info: &mut sys::NsSystemDeliveryInfo,
    ) -> crate::Result<AsyncResult> {
        request_async_result(|raw| unsafe {
            sys::nssuControlRequestReceiveSystemUpdate(&mut self.raw, raw, addr, port, info)
        })
    }

    /// Gets the receive progress.
    pub fn get_receive_progress(&mut self) -> crate::Result<sys::NsSystemUpdateProgress> {
        let mut out: sys::NsSystemUpdateProgress = unsafe { mem::zeroed() };
        let res = unsafe { sys::nssuControlGetReceiveProgress(&mut self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Applies the received update.
    pub fn apply_received_update(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::nssuControlApplyReceivedUpdate(&mut self.raw) };
        crate::result::check(res)
    }

    /// Gets the size of received EULA data at `path`.
    pub fn get_received_eula_data_size(&mut self, path: &CStr) -> crate::Result<u64> {
        let mut filesize: u64 = 0;
        let res = unsafe {
            sys::nssuControlGetReceivedEulaDataSize(&mut self.raw, path.as_ptr(), &mut filesize)
        };
        crate::result::check(res)?;
        Ok(filesize)
    }

    /// Gets received EULA data at `path` into `buffer`.
    ///
    /// Returns the file size.
    pub fn get_received_eula_data(&mut self, path: &CStr, buffer: &mut [u8]) -> crate::Result<u64> {
        let mut filesize: u64 = 0;
        let res = unsafe {
            sys::nssuControlGetReceivedEulaData(
                &mut self.raw,
                path.as_ptr(),
                buffer.as_mut_ptr().cast(),
                buffer.len(),
                &mut filesize,
            )
        };
        crate::result::check(res)?;
        Ok(filesize)
    }

    /// Sets up the control session to receive a system update.
    pub fn setup_to_receive_system_update(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::nssuControlSetupToReceiveSystemUpdate(&mut self.raw) };
        crate::result::check(res)
    }

    /// Requests a check for the latest update with rebootless update info.
    pub fn request_check_latest_update_includes_rebootless_update(
        &mut self,
    ) -> crate::Result<AsyncValue> {
        request_async_value(|raw| unsafe {
            sys::nssuControlRequestCheckLatestUpdateIncludesRebootlessUpdate(&mut self.raw, raw)
        })
    }
}

impl Drop for SystemUpdateControl<'_> {
    fn drop(&mut self) {
        // SAFETY: this control session was opened by the `ns:su` service and
        // is owned here.
        unsafe {
            sys::nssuControlClose(&mut self.raw);
        }
    }
}

impl Ns {
    /// Returns the raw application manager interface service session.
    pub fn application_manager_interface_session() -> *mut sys::Service {
        unsafe { sys::nsGetServiceSession_ApplicationManagerInterface() }
    }

    /// Returns the raw getter interface service session.
    pub fn getter_interface_session() -> *mut sys::Service {
        unsafe { sys::nsGetServiceSession_GetterInterface() }
    }
}

/// Requests an interface handle for account proxy operations.
pub fn account_proxy_interface() -> crate::Result<sys::Service> {
    let mut srv: sys::Service = unsafe { mem::zeroed() };
    let res = unsafe { sys::nsGetAccountProxyInterface(&mut srv) };
    crate::result::check(res)?;
    Ok(srv)
}

/// Requests an interface handle for application management.
pub fn application_manager_interface() -> crate::Result<sys::Service> {
    let mut srv: sys::Service = unsafe { mem::zeroed() };
    let res = unsafe { sys::nsGetApplicationManagerInterface(&mut srv) };
    crate::result::check(res)?;
    Ok(srv)
}

/// Requests an interface handle for application version data.
pub fn application_version_interface() -> crate::Result<sys::Service> {
    let mut srv: sys::Service = unsafe { mem::zeroed() };
    let res = unsafe { sys::nsGetApplicationVersionInterface(&mut srv) };
    crate::result::check(res)?;
    Ok(srv)
}

/// Requests an interface handle for content management.
pub fn content_management_interface() -> crate::Result<sys::Service> {
    let mut srv: sys::Service = unsafe { mem::zeroed() };
    let res = unsafe { sys::nsGetContentManagementInterface(&mut srv) };
    crate::result::check(res)?;
    Ok(srv)
}

/// Requests an interface handle for document operations.
pub fn document_interface() -> crate::Result<sys::Service> {
    let mut srv: sys::Service = unsafe { mem::zeroed() };
    let res = unsafe { sys::nsGetDocumentInterface(&mut srv) };
    crate::result::check(res)?;
    Ok(srv)
}

/// Requests an interface handle for download tasks.
pub fn download_task_interface() -> crate::Result<sys::Service> {
    let mut srv: sys::Service = unsafe { mem::zeroed() };
    let res = unsafe { sys::nsGetDownloadTaskInterface(&mut srv) };
    crate::result::check(res)?;
    Ok(srv)
}

/// Requests an interface handle for dynamic rights.
pub fn dynamic_rights_interface() -> crate::Result<sys::Service> {
    let mut srv: sys::Service = unsafe { mem::zeroed() };
    let res = unsafe { sys::nsGetDynamicRightsInterface(&mut srv) };
    crate::result::check(res)?;
    Ok(srv)
}

/// Requests an interface handle for e-commerce operations.
pub fn ecommerce_interface() -> crate::Result<sys::Service> {
    let mut srv: sys::Service = unsafe { mem::zeroed() };
    let res = unsafe { sys::nsGetECommerceInterface(&mut srv) };
    crate::result::check(res)?;
    Ok(srv)
}

/// Requests an interface handle for factory reset.
pub fn factory_reset_interface() -> crate::Result<sys::Service> {
    let mut srv: sys::Service = unsafe { mem::zeroed() };
    let res = unsafe { sys::nsGetFactoryResetInterface(&mut srv) };
    crate::result::check(res)?;
    Ok(srv)
}

/// Requests an interface handle for read-only application control data.
pub fn read_only_application_control_data_interface() -> crate::Result<sys::Service> {
    let mut srv: sys::Service = unsafe { mem::zeroed() };
    let res = unsafe { sys::nsGetReadOnlyApplicationControlDataInterface(&mut srv) };
    crate::result::check(res)?;
    Ok(srv)
}

/// Requests an interface handle for read-only application records.
pub fn read_only_application_record_interface() -> crate::Result<sys::Service> {
    let mut srv: sys::Service = unsafe { mem::zeroed() };
    let res = unsafe { sys::nsGetReadOnlyApplicationRecordInterface(&mut srv) };
    crate::result::check(res)?;
    Ok(srv)
}

impl AsyncValue {
    /// Lists application icon data.
    pub fn list_application_icon(
        &mut self,
        source: sys::NsApplicationControlSource,
        application_ids: &[u64],
        buffer: &mut [u8],
    ) -> crate::Result<()> {
        // SAFETY: all inputs are valid for their lengths.
        let res = unsafe {
            sys::nsListApplicationIcon(
                &mut self.raw,
                source,
                application_ids.as_ptr(),
                application_ids.len() as sys::s32,
                buffer.as_mut_ptr().cast(),
                buffer.len(),
            )
        };
        crate::result::check(res)
    }

    /// Lists application title data.
    pub fn list_application_title(
        &mut self,
        source: sys::NsApplicationControlSource,
        application_ids: &[u64],
        buffer: &mut [u8],
    ) -> crate::Result<()> {
        // SAFETY: all inputs are valid for their lengths.
        let res = unsafe {
            sys::nsListApplicationTitle(
                &mut self.raw,
                source,
                application_ids.as_ptr(),
                application_ids.len() as sys::s32,
                buffer.as_mut_ptr().cast(),
                buffer.len(),
            )
        };
        crate::result::check(res)
    }
}

impl Nsdev {
    /// Returns the raw `ns:dev` service session.
    pub fn service_session(&self) -> *mut sys::Service {
        unsafe { sys::nsdevGetServiceSession() }
    }

    /// Gets the shell event.
    ///
    /// Calls `nsdevGetShellEvent`.
    pub fn shell_event(&self) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::nsdevGetShellEvent(&mut out_event) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out_event) })
    }
}

impl Nssu {
    /// Returns the raw `ns:su` service session.
    pub fn service_session(&self) -> *mut sys::Service {
        unsafe { sys::nssuGetServiceSession() }
    }

    /// Gets an Event which can be signaled by `nssuNotifySystemUpdateForContentDelivery`.
    ///
    /// Calls `nssuGetSystemUpdateNotificationEventForContentDelivery`.
    pub fn system_update_notification_event_for_content_delivery(
        &self,
    ) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
        let res =
            unsafe { sys::nssuGetSystemUpdateNotificationEventForContentDelivery(&mut out_event) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out_event) })
    }
}

impl Nsvm {
    /// Returns the raw `ns:vm` service session.
    pub fn service_session(&self) -> *mut sys::Service {
        unsafe { sys::nsvmGetServiceSession() }
    }
}

impl Ns {
    /// Gets the application record update system event.
    ///
    /// Calls `nsGetApplicationRecordUpdateSystemEvent`.
    pub fn application_record_update_system_event(&self) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::nsGetApplicationRecordUpdateSystemEvent(&mut out_event) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out_event) })
    }

    /// Gets the game card mount failure event.
    ///
    /// Only available on 3.0.0+.
    ///
    /// Calls `nsGetGameCardMountFailureEvent`.
    pub fn game_card_mount_failure_event(&self) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::nsGetGameCardMountFailureEvent(&mut out_event) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out_event) })
    }

    /// Gets the game card update detection event.
    ///
    /// Calls `nsGetGameCardUpdateDetectionEvent`.
    pub fn game_card_update_detection_event(&self) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::nsGetGameCardUpdateDetectionEvent(&mut out_event) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out_event) })
    }

    /// Gets the sd card mount status changed event.
    ///
    /// Calls `nsGetSdCardMountStatusChangedEvent`.
    pub fn sd_card_mount_status_changed_event(&self) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::nsGetSdCardMountStatusChangedEvent(&mut out_event) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out_event) })
    }
}

impl DeleteUserSaveDataMonitor<'_> {
    /// Gets the system event.
    ///
    /// Calls `nsProgressMonitorForDeleteUserSaveDataAllGetSystemEvent`.
    pub fn system_event(&mut self) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe {
            sys::nsProgressMonitorForDeleteUserSaveDataAllGetSystemEvent(
                &mut self.raw,
                &mut out_event,
            )
        };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out_event) })
    }
}

/// A running verification that reports its progress.
///
/// Get one from [`Ns::request_verify_application`] or
/// [`Ns::request_verify_add_on_contents_rights`]. Dropping it calls
/// `nsProgressAsyncResultClose`.
pub struct ProgressAsyncResult {
    raw: sys::NsProgressAsyncResult,
}

impl ProgressAsyncResult {
    /// Cancels a progress async result.
    pub fn cancel(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::nsProgressAsyncResultCancel(&mut self.raw) };
        crate::result::check(res)
    }

    /// Gets a progress async result.
    pub fn result(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::nsProgressAsyncResultGet(&mut self.raw) };
        crate::result::check(res)
    }

    /// Gets the detail result of a progress async result.
    pub fn detail_result(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::nsProgressAsyncResultGetDetailResult(&mut self.raw) };
        crate::result::check(res)
    }

    /// Gets the error context of a progress async result.
    pub fn error_context(&mut self) -> crate::Result<sys::ErrorContext> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut context: sys::ErrorContext = unsafe { core::mem::zeroed() };
        // SAFETY: both pointers are valid.
        let res = unsafe { sys::nsProgressAsyncResultGetErrorContext(&mut self.raw, &mut context) };
        crate::result::check(res)?;
        Ok(context)
    }

    /// Gets the progress data of a progress async result.
    pub fn progress(&mut self, buffer: &mut [u8]) -> crate::Result<()> {
        let res = unsafe {
            sys::nsProgressAsyncResultGetProgress(
                &mut self.raw,
                buffer.as_mut_ptr().cast(),
                buffer.len(),
            )
        };
        crate::result::check(res)
    }

    /// Waits for a progress async result.
    pub fn wait(&mut self, timeout: u64) -> crate::Result<()> {
        let res = unsafe { sys::nsProgressAsyncResultWait(&mut self.raw, timeout) };
        crate::result::check(res)
    }
}

impl Drop for ProgressAsyncResult {
    fn drop(&mut self) {
        // SAFETY: this value owns the session.
        unsafe { sys::nsProgressAsyncResultClose(&mut self.raw) };
    }
}

impl Ns {
    /// Starts verifying the rights of an application's add-on contents.
    ///
    /// Only available on 3.0.0-9.2.0.
    ///
    /// Calls `nsRequestVerifyAddOnContentsRights`.
    pub fn request_verify_add_on_contents_rights(
        &self,
        application_id: u64,
    ) -> crate::Result<ProgressAsyncResult> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut raw: sys::NsProgressAsyncResult = unsafe { mem::zeroed() };
        // SAFETY: `raw` is writable and the ns service is open.
        let res = unsafe { sys::nsRequestVerifyAddOnContentsRights(&mut raw, application_id) };
        crate::result::check(res)?;
        Ok(ProgressAsyncResult { raw })
    }

    /// Starts verifying an installed application.
    ///
    /// `flags` is unknown to libnx; the Home Menu passes 7. The service keeps
    /// using `work` while it verifies, so the memory must live forever; see
    /// [`crate::pages`]. The Home Menu passes 0x100000 bytes.
    ///
    /// Calls `nsRequestVerifyApplication`.
    ///
    /// # Panics
    ///
    /// Panics if the address or length of `work` is not a multiple of 4096.
    pub fn request_verify_application(
        &self,
        application_id: u64,
        flags: u32,
        work: &'static mut [u8],
    ) -> crate::Result<ProgressAsyncResult> {
        let page = crate::pages::PAGE_SIZE;
        assert!(
            work.as_ptr() as usize % page == 0 && work.len() % page == 0,
            "the work buffer must consist of whole pages"
        );
        // SAFETY: zero is a valid value for this plain struct.
        let mut raw: sys::NsProgressAsyncResult = unsafe { mem::zeroed() };
        // SAFETY: `work` is page aligned and this call has the only reference
        // to it for the rest of the program.
        let res = unsafe {
            sys::nsRequestVerifyApplication(
                &mut raw,
                application_id,
                flags,
                work.as_mut_ptr().cast(),
                work.len(),
            )
        };
        crate::result::check(res)?;
        Ok(ProgressAsyncResult { raw })
    }
}
