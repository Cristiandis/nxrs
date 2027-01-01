//! News service wrappers from `switch/services/news.h`.
//!
//! [`News`] is an exclusive guard for the global `news` service. The child
//! services [`DataService`] and [`DatabaseService`] close in `Drop`.
//!
//! [`NewlyArrivedEventHolder`] and [`OverwriteEventHolder`] give out events for
//! changes to the article list.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::news::News;
//!
//! let news = News::open(nxrs_sys::NewsServiceType_NewsServiceType_Manager)?
//!     .expect("news already open");
//! let version = news.database_version()?;
//! # let _ = version;
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use core::ffi::CStr;
use core::mem;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

/// An exclusive guard for the global `news` service.
pub struct News {
    _private: (),
}

impl News {
    /// Initializes the `news` service for `service_type`.
    ///
    /// Returns `None` when another [`News`] guard is already alive.
    pub fn open(service_type: sys::NewsServiceType) -> crate::Result<Option<Self>> {
        if !OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only `news` guard.
        let res = unsafe { sys::newsInitialize(service_type) };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Posts local news data.
    pub fn post_local_news(&self, data: &[u8]) -> crate::Result<()> {
        let res = unsafe { sys::newsPostLocalNews(data.as_ptr().cast(), data.len()) };
        crate::result::check(res)
    }

    /// Sets the passphrase for `program_id`.
    pub fn set_passphrase(&self, program_id: u64, passphrase: &CStr) -> crate::Result<()> {
        let res = unsafe { sys::newsSetPassphrase(program_id, passphrase.as_ptr()) };
        crate::result::check(res)
    }

    /// Gets the subscription status for `filter`.
    pub fn subscription_status(&self, filter: &CStr) -> crate::Result<u32> {
        let mut status: u32 = 0;
        let res = unsafe { sys::newsGetSubscriptionStatus(filter.as_ptr(), &mut status) };
        crate::result::check(res)?;
        Ok(status)
    }

    /// Gets the topic list for `channel` into `out`.
    ///
    /// Returns the number of output topics.
    pub fn topic_list(&self, channel: u32, out: &mut [sys::NewsTopicName]) -> crate::Result<u32> {
        let max = out.len().min(u32::MAX as usize) as u32;
        let mut out_count: u32 = 0;
        let res = unsafe { sys::newsGetTopicList(channel, &mut out_count, out.as_mut_ptr(), max) };
        crate::result::check(res)?;
        Ok(out_count)
    }

    /// Gets savedata usage.
    ///
    /// Returns the current and total sizes.
    pub fn savedata_usage(&self) -> crate::Result<(u64, u64)> {
        let mut current: u64 = 0;
        let mut total: u64 = 0;
        let res = unsafe { sys::newsGetSavedataUsage(&mut current, &mut total) };
        crate::result::check(res)?;
        Ok((current, total))
    }

    /// Returns whether a system update is required.
    pub fn is_system_update_required(&self) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::newsIsSystemUpdateRequired(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the database version.
    pub fn database_version(&self) -> crate::Result<u32> {
        let mut version: u32 = 0;
        let res = unsafe { sys::newsGetDatabaseVersion(&mut version) };
        crate::result::check(res)?;
        Ok(version)
    }

    /// Requests immediate reception for `filter`.
    pub fn request_immediate_reception(&self, filter: &CStr) -> crate::Result<()> {
        let res = unsafe { sys::newsRequestImmediateReception(filter.as_ptr()) };
        crate::result::check(res)
    }

    /// Sets the subscription status for `filter`.
    pub fn set_subscription_status(&self, filter: &CStr, status: u32) -> crate::Result<()> {
        let res = unsafe { sys::newsSetSubscriptionStatus(filter.as_ptr(), status) };
        crate::result::check(res)
    }

    /// Clears the news storage.
    pub fn clear_storage(&self) -> crate::Result<()> {
        let res = unsafe { sys::newsClearStorage() };
        crate::result::check(res)
    }

    /// Clears all subscription status entries.
    pub fn clear_subscription_status_all(&self) -> crate::Result<()> {
        let res = unsafe { sys::newsClearSubscriptionStatusAll() };
        crate::result::check(res)
    }

    /// Gets the news database dump into `buffer`.
    ///
    /// Returns the output size.
    pub fn news_database_dump(&self, buffer: &mut [u8]) -> crate::Result<u64> {
        let mut out: u64 = 0;
        let res = unsafe {
            sys::newsGetNewsDatabaseDump(buffer.as_mut_ptr().cast(), buffer.len() as u64, &mut out)
        };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Creates a news data service session.
    pub fn create_data_service(&self) -> crate::Result<DataService<'_>> {
        let mut raw: sys::NewsDataService = unsafe { mem::zeroed() };
        let res = unsafe { sys::newsCreateNewsDataService(&mut raw) };
        crate::result::check(res)?;
        Ok(DataService {
            raw,
            _guard: core::marker::PhantomData,
        })
    }

    /// Creates a news database service session.
    pub fn create_database_service(&self) -> crate::Result<DatabaseService<'_>> {
        let mut raw: sys::NewsDatabaseService = unsafe { mem::zeroed() };
        let res = unsafe { sys::newsCreateNewsDatabaseService(&mut raw) };
        crate::result::check(res)?;
        Ok(DatabaseService {
            raw,
            _guard: core::marker::PhantomData,
        })
    }
}

impl Drop for News {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `news` service.
        unsafe {
            sys::newsExit();
        }
        OPEN.release();
    }
}

/// A news data service session.
pub struct DataService<'a> {
    raw: sys::NewsDataService,
    _guard: core::marker::PhantomData<&'a News>,
}

impl DataService<'_> {
    /// Opens a news file by file name.
    pub fn open(&mut self, file_name: &CStr) -> crate::Result<()> {
        let res = unsafe { sys::newsDataOpen(&mut self.raw, file_name.as_ptr()) };
        crate::result::check(res)
    }

    /// Opens a news file from a V1 record.
    pub fn open_with_news_record_v1(
        &mut self,
        record: &mut sys::NewsRecordV1,
    ) -> crate::Result<()> {
        // SAFETY: `record` is valid and the session is open.
        let res = unsafe { sys::newsDataOpenWithNewsRecordV1(&mut self.raw, record) };
        crate::result::check(res)
    }

    /// Opens a news file from a record.
    pub fn open_with_news_record(&mut self, record: &mut sys::NewsRecord) -> crate::Result<()> {
        // SAFETY: `record` is valid and the session is open.
        let res = unsafe { sys::newsDataOpenWithNewsRecord(&mut self.raw, record) };
        crate::result::check(res)
    }

    /// Reads data at `offset` into `out`.
    ///
    /// Returns the number of bytes read.
    pub fn read(&mut self, offset: u64, out: &mut [u8]) -> crate::Result<u64> {
        let mut bytes_read: u64 = 0;
        let res = unsafe {
            sys::newsDataRead(
                &mut self.raw,
                &mut bytes_read,
                offset,
                out.as_mut_ptr().cast(),
                out.len(),
            )
        };
        crate::result::check(res)?;
        Ok(bytes_read)
    }

    /// Gets the news data size.
    pub fn size(&mut self) -> crate::Result<u64> {
        let mut size: u64 = 0;
        let res = unsafe { sys::newsDataGetSize(&mut self.raw, &mut size) };
        crate::result::check(res)?;
        Ok(size)
    }
}

impl Drop for DataService<'_> {
    fn drop(&mut self) {
        // SAFETY: this value owns the data service session.
        unsafe {
            sys::newsDataClose(&mut self.raw);
        }
    }
}

/// A news database service session.
pub struct DatabaseService<'a> {
    raw: sys::NewsDatabaseService,
    _guard: core::marker::PhantomData<&'a News>,
}

impl DatabaseService<'_> {
    /// Gets V1 records into `out`.
    ///
    /// Returns the number of output records.
    pub fn get_list_v1(
        &mut self,
        out: &mut [sys::NewsRecordV1],
        where_clause: &CStr,
        order: &CStr,
        offset: u32,
    ) -> crate::Result<u32> {
        let max = out.len().min(u32::MAX as usize) as u32;
        let mut count: u32 = 0;
        let res = unsafe {
            sys::newsDatabaseGetListV1(
                &mut self.raw,
                out.as_mut_ptr(),
                max,
                where_clause.as_ptr(),
                order.as_ptr(),
                &mut count,
                offset,
            )
        };
        crate::result::check(res)?;
        Ok(count)
    }

    /// Counts records for `filter`.
    pub fn count(&mut self, filter: &CStr) -> crate::Result<u32> {
        let mut count: u32 = 0;
        let res = unsafe { sys::newsDatabaseCount(&mut self.raw, filter.as_ptr(), &mut count) };
        crate::result::check(res)?;
        Ok(count)
    }

    /// Gets records into `out`.
    ///
    /// Returns the number of output records.
    pub fn get_list(
        &mut self,
        out: &mut [sys::NewsRecord],
        where_clause: &CStr,
        order: &CStr,
        offset: u32,
    ) -> crate::Result<u32> {
        let max = out.len().min(u32::MAX as usize) as u32;
        let mut count: u32 = 0;
        let res = unsafe {
            sys::newsDatabaseGetList(
                &mut self.raw,
                out.as_mut_ptr(),
                max,
                where_clause.as_ptr(),
                order.as_ptr(),
                &mut count,
                offset,
            )
        };
        crate::result::check(res)?;
        Ok(count)
    }
}

impl Drop for DatabaseService<'_> {
    fn drop(&mut self) {
        // SAFETY: this value owns the database service session.
        unsafe {
            sys::newsDatabaseClose(&mut self.raw);
        }
    }
}

impl News {
    /// Gets the service session.
    ///
    /// Calls `newsGetServiceSession`.
    pub fn service_session(&self) -> *mut sys::Service {
        unsafe { sys::newsGetServiceSession() }
    }
}

/// Gives out an event that is signaled when new articles arrive.
///
/// Dropping it calls `newsNewlyArrivedEventHolderClose`.
pub struct NewlyArrivedEventHolder<'a> {
    raw: sys::NewsNewlyArrivedEventHolder,
    _guard: core::marker::PhantomData<&'a News>,
}

impl News {
    /// Opens a [`NewlyArrivedEventHolder`].
    ///
    /// Calls `newsCreateNewlyArrivedEventHolder`.
    pub fn newly_arrived_event_holder(&self) -> crate::Result<NewlyArrivedEventHolder<'_>> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut raw: sys::NewsNewlyArrivedEventHolder = unsafe { core::mem::zeroed() };
        // SAFETY: `raw` is writable and the news service is open.
        crate::result::check(unsafe { sys::newsCreateNewlyArrivedEventHolder(&mut raw) })?;
        Ok(NewlyArrivedEventHolder {
            raw,
            _guard: core::marker::PhantomData,
        })
    }
}

impl NewlyArrivedEventHolder<'_> {
    /// Returns the event.
    ///
    /// Calls `newsNewlyArrivedEventHolderGet`.
    pub fn event(&mut self) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut event: sys::Event = unsafe { core::mem::zeroed() };
        // SAFETY: `raw` is an open session and `event` is writable.
        crate::result::check(unsafe {
            sys::newsNewlyArrivedEventHolderGet(&mut self.raw, &mut event)
        })?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(event) })
    }
}

impl Drop for NewlyArrivedEventHolder<'_> {
    fn drop(&mut self) {
        // SAFETY: this value owns the session.
        unsafe { sys::newsNewlyArrivedEventHolderClose(&mut self.raw) };
    }
}

/// Gives out an event that is signaled when articles are overwritten.
///
/// Dropping it calls `newsOverwriteEventHolderClose`.
pub struct OverwriteEventHolder<'a> {
    raw: sys::NewsOverwriteEventHolder,
    _guard: core::marker::PhantomData<&'a News>,
}

impl News {
    /// Opens a [`OverwriteEventHolder`].
    ///
    /// Calls `newsCreateOverwriteEventHolder`.
    pub fn overwrite_event_holder(&self) -> crate::Result<OverwriteEventHolder<'_>> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut raw: sys::NewsOverwriteEventHolder = unsafe { core::mem::zeroed() };
        // SAFETY: `raw` is writable and the news service is open.
        crate::result::check(unsafe { sys::newsCreateOverwriteEventHolder(&mut raw) })?;
        Ok(OverwriteEventHolder {
            raw,
            _guard: core::marker::PhantomData,
        })
    }
}

impl OverwriteEventHolder<'_> {
    /// Returns the event.
    ///
    /// Calls `newsOverwriteEventHolderGet`.
    pub fn event(&mut self) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut event: sys::Event = unsafe { core::mem::zeroed() };
        // SAFETY: `raw` is an open session and `event` is writable.
        crate::result::check(unsafe {
            sys::newsOverwriteEventHolderGet(&mut self.raw, &mut event)
        })?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(event) })
    }
}

impl Drop for OverwriteEventHolder<'_> {
    fn drop(&mut self) {
        // SAFETY: this value owns the session.
        unsafe { sys::newsOverwriteEventHolderClose(&mut self.raw) };
    }
}
