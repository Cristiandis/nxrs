//! USB host service wrappers from `switch/services/usbhs.h`.
//!
//! [`UsbHs`] is an exclusive guard for the global `usb:hs` service.
//! [`ClientIf`] and [`ClientEp`] wrap interface and endpoint sessions and close
//! them in `Drop`.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::usbhs::UsbHs;
//!
//! let usb = UsbHs::open()?.expect("usbhs already open");
//! let filter = unsafe { core::mem::zeroed() };
//! let mut interfaces = [unsafe { core::mem::zeroed() }; 4];
//! let count = usb.query_available_interfaces(&filter, &mut interfaces)?;
//! # let _ = count;
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use core::mem;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

/// An exclusive guard for the global `usb:hs` service.
pub struct UsbHs {
    _private: (),
}

impl UsbHs {
    /// Initializes the `usb:hs` service.
    ///
    /// Returns `None` when another [`UsbHs`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only `usb:hs` guard.
        let res = unsafe { sys::usbHsInitialize() };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Queries all USB interfaces matching `filter`.
    ///
    /// Returns the total number of output entries.
    pub fn query_all_interfaces(
        &self,
        filter: &sys::UsbHsInterfaceFilter,
        interfaces: &mut [sys::UsbHsInterface],
    ) -> crate::Result<usize> {
        let mut total: sys::s32 = 0;
        let res = unsafe {
            sys::usbHsQueryAllInterfaces(
                filter,
                interfaces.as_mut_ptr(),
                mem::size_of_val(interfaces),
                &mut total,
            )
        };
        crate::result::check(res)?;
        Ok(total.max(0) as usize)
    }

    /// Queries available USB interfaces matching `filter`.
    ///
    /// Returns the total number of output entries.
    pub fn query_available_interfaces(
        &self,
        filter: &sys::UsbHsInterfaceFilter,
        interfaces: &mut [sys::UsbHsInterface],
    ) -> crate::Result<usize> {
        let mut total: sys::s32 = 0;
        let res = unsafe {
            sys::usbHsQueryAvailableInterfaces(
                filter,
                interfaces.as_mut_ptr(),
                mem::size_of_val(interfaces),
                &mut total,
            )
        };
        crate::result::check(res)?;
        Ok(total.max(0) as usize)
    }

    /// Queries acquired USB interfaces.
    ///
    /// Returns the total number of output entries.
    pub fn query_acquired_interfaces(
        &self,
        interfaces: &mut [sys::UsbHsInterface],
    ) -> crate::Result<usize> {
        let mut total: sys::s32 = 0;
        let res = unsafe {
            sys::usbHsQueryAcquiredInterfaces(
                interfaces.as_mut_ptr(),
                mem::size_of_val(interfaces),
                &mut total,
            )
        };
        crate::result::check(res)?;
        Ok(total.max(0) as usize)
    }

    /// Acquires the interface described by `interface`.
    pub fn acquire(&self, interface: &mut sys::UsbHsInterface) -> crate::Result<ClientIf<'_>> {
        let mut raw: sys::UsbHsClientIfSession = unsafe { mem::zeroed() };
        let res = unsafe { sys::usbHsAcquireUsbIf(&mut raw, interface) };
        crate::result::check(res)?;
        Ok(ClientIf {
            raw,
            _guard: core::marker::PhantomData,
        })
    }
}

impl Drop for UsbHs {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `usb:hs` service.
        unsafe {
            sys::usbHsExit();
        }
        OPEN.release();
    }
}

/// An acquired USB interface session.
pub struct ClientIf<'a> {
    raw: sys::UsbHsClientIfSession,
    _guard: core::marker::PhantomData<&'a UsbHs>,
}

impl<'a> ClientIf<'a> {
    /// Selects interface `id` and returns the interface info.
    pub fn set_interface(&mut self, id: u8) -> crate::Result<sys::UsbHsInterfaceInfo> {
        let mut inf: sys::UsbHsInterfaceInfo = unsafe { mem::zeroed() };
        let res = unsafe { sys::usbHsIfSetInterface(&mut self.raw, &mut inf, id) };
        crate::result::check(res)?;
        Ok(inf)
    }

    /// Gets the current interface info.
    pub fn get_interface(&mut self) -> crate::Result<sys::UsbHsInterfaceInfo> {
        let mut inf: sys::UsbHsInterfaceInfo = unsafe { mem::zeroed() };
        let res = unsafe { sys::usbHsIfGetInterface(&mut self.raw, &mut inf) };
        crate::result::check(res)?;
        Ok(inf)
    }

    /// Gets alternate interface `id` info.
    pub fn get_alternate_interface(&mut self, id: u8) -> crate::Result<sys::UsbHsInterfaceInfo> {
        let mut inf: sys::UsbHsInterfaceInfo = unsafe { mem::zeroed() };
        let res = unsafe { sys::usbHsIfGetAlternateInterface(&mut self.raw, &mut inf, id) };
        crate::result::check(res)?;
        Ok(inf)
    }

    /// Gets the current USB frame number.
    pub fn current_frame(&mut self) -> crate::Result<u32> {
        let mut out: u32 = 0;
        let res = unsafe { sys::usbHsIfGetCurrentFrame(&mut self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Runs a control transfer.
    ///
    /// `w_length` is clamped to the length of `buffer`. Returns the
    /// transferred size.
    pub fn ctrl_xfer(
        &mut self,
        bm_request_type: u8,
        b_request: u8,
        w_value: u16,
        w_index: u16,
        w_length: u16,
        buffer: &mut [u8],
    ) -> crate::Result<u32> {
        let length = w_length.min(buffer.len().min(u16::MAX as usize) as u16);
        let mut transferred: u32 = 0;
        let res = unsafe {
            sys::usbHsIfCtrlXfer(
                &mut self.raw,
                bm_request_type,
                b_request,
                w_value,
                w_index,
                length,
                buffer.as_mut_ptr().cast(),
                &mut transferred,
            )
        };
        crate::result::check(res)?;
        Ok(transferred)
    }

    /// Opens an endpoint session.
    pub fn open_endpoint(
        &mut self,
        max_urb_count: u16,
        max_xfer_size: u32,
        descriptor: &mut sys::usb_endpoint_descriptor,
    ) -> crate::Result<ClientEp<'a>> {
        let mut raw: sys::UsbHsClientEpSession = unsafe { mem::zeroed() };
        let res = unsafe {
            sys::usbHsIfOpenUsbEp(
                &mut self.raw,
                &mut raw,
                max_urb_count,
                max_xfer_size,
                descriptor,
            )
        };
        crate::result::check(res)?;
        Ok(ClientEp {
            raw,
            in_flight: None,
            finished: None,
            smmu_buf: None,
            _guard: core::marker::PhantomData,
        })
    }

    /// Resets the USB device.
    pub fn reset_device(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::usbHsIfResetDevice(&mut self.raw) };
        crate::result::check(res)
    }
}

impl ClientIf<'_> {
    /// Returns the interface ID.
    ///
    /// Calls libnx's `usbHsIfGetID`.
    pub fn id(&mut self) -> i32 {
        unsafe { sys::nxrs_inline_usbHsIfGetID(&mut self.raw) }
    }

    /// Returns `true` when the interface session is active.
    ///
    /// Calls libnx's `usbHsIfIsActive`.
    pub fn is_active(&mut self) -> bool {
        unsafe { sys::nxrs_inline_usbHsIfIsActive(&mut self.raw) }
    }
}

impl Drop for ClientIf<'_> {
    fn drop(&mut self) {
        // SAFETY: this interface session was opened by `usb:hs` and is owned
        // here.
        unsafe {
            sys::usbHsIfClose(&mut self.raw);
        }
    }
}

/// Which transfer reports show that a transfer has finished.
enum Pending {
    /// One report with this transfer id.
    Transfer(u32),
    /// `remaining` more reports with this caller-chosen id.
    Batch { id: u64, remaining: u32 },
}

struct InFlight {
    /// `None` when the transfer uses the SMMU buffer.
    buffer: Option<&'static mut [u8]>,
    pending: Pending,
}

/// An open USB endpoint session.
///
/// # Asynchronous transfers
///
/// The USB controller reads and writes the buffer while a transfer runs, so
/// the endpoint keeps the buffer until the transfer is known to be over:
///
/// 1. Start it with [`post_buffer_async`](Self::post_buffer_async).
/// 2. Wait on [`xfer_wait_token`](Self::xfer_wait_token).
/// 3. Call [`get_xfer_report`](Self::get_xfer_report).
/// 4. Get the buffer back with [`take_buffer`](Self::take_buffer).
///
/// One asynchronous transfer can run at a time. Dropping the endpoint during
/// a transfer gives the buffer up for the rest of the program.
pub struct ClientEp<'a> {
    raw: sys::UsbHsClientEpSession,
    in_flight: Option<InFlight>,
    finished: Option<&'static mut [u8]>,
    smmu_buf: Option<&'static mut [u8]>,
    _guard: core::marker::PhantomData<&'a UsbHs>,
}

impl ClientEp<'_> {
    /// Runs a synchronous data transfer on the endpoint.
    ///
    /// Returns the transferred size.
    ///
    /// # Panics
    ///
    /// Panics if an asynchronous transfer is in flight, because this call
    /// would consume its report, or if `buffer` is longer than `u32::MAX`.
    pub fn post_buffer(&mut self, buffer: &mut [u8]) -> crate::Result<u32> {
        self.assert_idle();
        assert!(buffer.len() <= u32::MAX as usize, "buffer is too long");
        let mut transferred: u32 = 0;
        // SAFETY: `buffer` is writable for its length, the call blocks until
        // the transfer ends, and the endpoint session is open.
        let res = unsafe {
            sys::usbHsEpPostBuffer(
                &mut self.raw,
                buffer.as_mut_ptr().cast(),
                buffer.len() as u32,
                &mut transferred,
            )
        };
        crate::result::check(res)?;
        Ok(transferred)
    }

    /// Gets pending transfer reports.
    ///
    /// Returns the number of entries written. When the reports show that the
    /// asynchronous transfer is over, [`take_buffer`](Self::take_buffer)
    /// returns its buffer.
    pub fn get_xfer_report(
        &mut self,
        reports: &mut [sys::UsbHsXferReport],
    ) -> crate::Result<usize> {
        let max = reports.len().min(u32::MAX as usize) as u32;
        let mut count: u32 = 0;
        let res = unsafe {
            sys::usbHsEpGetXferReport(&mut self.raw, reports.as_mut_ptr(), max, &mut count)
        };
        crate::result::check(res)?;
        let count = (count as usize).min(reports.len());
        self.track_reports(&reports[..count]);
        Ok(count)
    }

    fn assert_idle(&self) {
        assert!(self.in_flight.is_none(), "a transfer is already in flight");
    }

    fn track_reports(&mut self, reports: &[sys::UsbHsXferReport]) {
        for report in reports {
            let Some(transfer) = &mut self.in_flight else {
                return;
            };
            let done = match &mut transfer.pending {
                Pending::Transfer(xfer_id) => report.xferId == *xfer_id,
                Pending::Batch { id, remaining } => {
                    if report.id == *id {
                        *remaining = remaining.saturating_sub(1);
                    }
                    *remaining == 0
                }
            };
            if done {
                self.finished = self.in_flight.take().and_then(|transfer| transfer.buffer);
            }
        }
    }

    /// Returns `true` while an asynchronous transfer is in flight.
    pub fn is_busy(&self) -> bool {
        self.in_flight.is_some()
    }

    /// Returns the buffer of the last finished asynchronous transfer.
    ///
    /// Returns `None` until [`get_xfer_report`](Self::get_xfer_report) has
    /// reported the end of the transfer.
    pub fn take_buffer(&mut self) -> Option<&'static mut [u8]> {
        self.finished.take()
    }
}

impl Drop for ClientEp<'_> {
    fn drop(&mut self) {
        // SAFETY: this endpoint session was opened by `usb:hs` and is owned
        // here.
        unsafe {
            sys::usbHsEpClose(&mut self.raw);
        }
    }
}

impl ClientEp<'_> {
    /// Returns the size of the report ring buffer.
    ///
    /// Calls libnx's `usbHsEpGetReportRingSize`.
    pub fn report_ring_size(&mut self) -> u32 {
        // SAFETY: the endpoint session is open.
        unsafe { sys::nxrs_inline_usbHsEpGetReportRingSize(&mut self.raw) }
    }

    /// Returns a wait token for the transfer event.
    ///
    /// Calls libnx's `usbHsEpGetXferEvent` and
    /// `waiterForEvent`. Returns `None` when libnx has no event.
    pub fn xfer_wait_token(&mut self) -> Option<crate::sync::WaitToken<'_>> {
        // SAFETY: the endpoint session is open.
        let event = unsafe { sys::nxrs_inline_usbHsEpGetXferEvent(&mut self.raw) };
        if event.is_null() {
            return None;
        }
        // SAFETY: `event` points into the open endpoint session and the token
        // borrows `self`.
        let raw = unsafe { sys::nxrs_inline_waiterForEvent(event) };
        Some(crate::sync::WaitToken::from_waitable(raw))
    }
}

impl UsbHs {
    /// Returns the raw `usb:hs` service session.
    pub fn service_session() -> *mut sys::Service {
        unsafe { sys::usbHsGetServiceSession() }
    }
}

impl ClientEp<'_> {
    /// Posts a buffer asynchronously and returns the transfer id.
    ///
    /// `id` is copied into the transfer report. libnx asks for a page-aligned
    /// buffer; see [`crate::pages`].
    ///
    /// The buffer is not returned when this call fails, because the transfer
    /// may have started before the error.
    ///
    /// # Panics
    ///
    /// Panics if a transfer is already in flight or `buffer` is longer than
    /// `u32::MAX`.
    pub fn post_buffer_async(&mut self, buffer: &'static mut [u8], id: u64) -> crate::Result<u32> {
        self.assert_idle();
        assert!(buffer.len() <= u32::MAX as usize, "buffer is too long");
        // SAFETY: the buffer is `'static` and kept in `in_flight` until the
        // report for this transfer arrives.
        let xfer_id = unsafe { self.post_raw(buffer.as_mut_ptr(), buffer.len() as u32, id) }?;
        self.in_flight = Some(InFlight {
            buffer: Some(buffer),
            pending: Pending::Transfer(xfer_id),
        });
        Ok(xfer_id)
    }

    /// Posts part of the SMMU buffer asynchronously.
    ///
    /// Use [`smmu_buffer`](Self::smmu_buffer) to read or fill the data.
    ///
    /// # Panics
    ///
    /// Panics if there is no SMMU buffer, `range` is outside it, or a
    /// transfer is already in flight.
    pub fn post_smmu_async(
        &mut self,
        range: core::ops::Range<usize>,
        id: u64,
    ) -> crate::Result<u32> {
        self.assert_idle();
        let data = &mut self.smmu_buf.as_mut().expect("no SMMU buffer")[range];
        let (ptr, len) = (data.as_mut_ptr(), data.len() as u32);
        // SAFETY: the SMMU buffer is `'static` and never leaves `self`, and
        // `smmu_buffer` refuses access while a transfer is in flight.
        let xfer_id = unsafe { self.post_raw(ptr, len, id) }?;
        self.in_flight = Some(InFlight {
            buffer: None,
            pending: Pending::Transfer(xfer_id),
        });
        Ok(xfer_id)
    }

    /// # Safety
    ///
    /// `ptr` must stay valid for `len` bytes, with no other access, until the
    /// transfer has finished.
    unsafe fn post_raw(&mut self, ptr: *mut u8, len: u32, id: u64) -> crate::Result<u32> {
        let mut xfer_id: u32 = 0;
        // SAFETY: the caller keeps the buffer valid and the endpoint is open.
        let res = unsafe {
            sys::usbHsEpPostBufferAsync(&mut self.raw, ptr.cast(), len, id, &mut xfer_id)
        };
        crate::result::check(res)?;
        Ok(xfer_id)
    }

    /// Posts a buffer split into several transfers of `urbs` bytes each.
    ///
    /// `unk1` and `unk2` have no known meaning; libnx itself passes `0`. The
    /// buffer is returned after one report per entry in `urbs`, or not at all
    /// if the system sends fewer.
    ///
    /// # Panics
    ///
    /// Panics if `urbs` is empty, its sizes add up to more than `buffer`
    /// holds, or a transfer is already in flight.
    pub fn batch_buffer_async(
        &mut self,
        buffer: &'static mut [u8],
        urbs: &mut [u32],
        id: u64,
        unk1: u32,
        unk2: u32,
    ) -> crate::Result<u32> {
        self.assert_idle();
        assert!(!urbs.is_empty(), "urbs must not be empty");
        let total: u64 = urbs.iter().map(|&size| u64::from(size)).sum();
        assert!(
            total <= buffer.len() as u64,
            "urbs are larger than the buffer"
        );
        let count = u32::try_from(urbs.len()).expect("too many urbs");
        let mut xfer_id: u32 = 0;
        // SAFETY: the sizes in `urbs` fit the buffer, which is `'static` and
        // kept in `in_flight` until every transfer is reported.
        let res = unsafe {
            sys::usbHsEpBatchBufferAsync(
                &mut self.raw,
                buffer.as_mut_ptr().cast(),
                urbs.as_mut_ptr(),
                count,
                id,
                unk1,
                unk2,
                &mut xfer_id,
            )
        };
        crate::result::check(res)?;
        self.in_flight = Some(InFlight {
            buffer: Some(buffer),
            pending: Pending::Batch {
                id,
                remaining: count,
            },
        });
        Ok(xfer_id)
    }

    /// Maps `buffer` for the USB controller, which speeds up transfers that
    /// use it.
    ///
    /// The endpoint keeps the buffer for the rest of the program. Transfer it
    /// with [`post_smmu_async`](Self::post_smmu_async).
    ///
    /// # Panics
    ///
    /// Panics if the endpoint already has an SMMU buffer, or if the buffer's
    /// address or length is not a multiple of 4096.
    pub fn create_smmu_space(&mut self, buffer: &'static mut [u8]) -> crate::Result<()> {
        assert!(self.smmu_buf.is_none(), "an SMMU buffer is already in use");
        assert_pages(buffer);
        let len = u32::try_from(buffer.len()).expect("buffer is too long");
        // SAFETY: the buffer is page-aligned, `'static`, and never returned.
        let res =
            unsafe { sys::usbHsEpCreateSmmuSpace(&mut self.raw, buffer.as_mut_ptr().cast(), len) };
        crate::result::check(res)?;
        self.smmu_buf = Some(buffer);
        Ok(())
    }

    /// Returns the SMMU buffer, or `None` if there is none or a transfer is
    /// in flight.
    pub fn smmu_buffer(&mut self) -> Option<&mut [u8]> {
        if self.in_flight.is_some() {
            return None;
        }
        self.smmu_buf.as_deref_mut()
    }

    /// Receives transfer reports through shared memory instead of a service
    /// call.
    ///
    /// The system keeps writing to the buffer, so it is given up for the rest
    /// of the program. Use [`report_ring_size`](Self::report_ring_size) for
    /// its length.
    ///
    /// # Panics
    ///
    /// Panics if the buffer's address or length is not a multiple of 4096, or
    /// if it is shorter than [`report_ring_size`](Self::report_ring_size).
    pub fn share_report_ring(&mut self, buffer: &'static mut [u8]) -> crate::Result<()> {
        assert_pages(buffer);
        assert!(
            buffer.len() >= self.report_ring_size() as usize,
            "the report ring is too short"
        );
        // SAFETY: the buffer is large enough, page-aligned and never used
        // again by this process except through libnx.
        let res = unsafe {
            sys::usbHsEpShareReportRing(&mut self.raw, buffer.as_mut_ptr().cast(), buffer.len())
        };
        crate::result::check(res)
    }
}

fn assert_pages(buffer: &[u8]) {
    assert!(
        buffer.as_ptr() as usize % crate::pages::PAGE_SIZE == 0
            && buffer.len() % crate::pages::PAGE_SIZE == 0,
        "the buffer must be page-aligned; see nxrs::pages"
    );
}

/// Creates an event which is signaled when an interface is available which passes the
/// filtering checks.
///
/// Calls `usbHsCreateInterfaceAvailableEvent`.
pub fn usb_hs_create_interface_available_event(
    autoclear: bool,
    index: sys::u8_,
    filter: &sys::UsbHsInterfaceFilter,
) -> crate::Result<crate::sync::Event> {
    // SAFETY: zero is a valid value for this plain struct.
    let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
    let res = unsafe {
        sys::usbHsCreateInterfaceAvailableEvent(&mut out_event, autoclear, index, filter)
    };
    crate::result::check(res)?;
    // SAFETY: libnx filled in the event and this is its only owner.
    Ok(unsafe { crate::sync::Event::from_raw(out_event) })
}

/// Destroys an event setup by `usbHsCreateInterfaceAvailableEvent`. This *must* be used at
/// some point during cleanup.
///
/// Calls `usbHsDestroyInterfaceAvailableEvent`.
pub fn usb_hs_destroy_interface_available_event(
    event: &mut sys::Event,
    index: sys::u8_,
) -> crate::Result<()> {
    let res = unsafe { sys::usbHsDestroyInterfaceAvailableEvent(event, index) };
    crate::result::check(res)
}

/// Returns the Event loaded during init with autoclear=false. Signaled when a device was
/// removed. When signaled, the user should use `usbHsQueryAcquiredInterfaces` and cleanup
/// state for all interfaces which are not listed in the output interfaces (none of the IDs
/// match `usbHsIfGetID` output).
///
/// Calls `usbHsGetInterfaceStateChangeEvent`.
pub fn usb_hs_get_interface_state_change_event() -> *mut sys::Event {
    unsafe { sys::usbHsGetInterfaceStateChangeEvent() }
}
