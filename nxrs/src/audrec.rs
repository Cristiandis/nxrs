//! Audio recorder service wrappers from `switch/services/audrec.h`.
//!
//! [`Audrec`] is an exclusive guard for the global `audrec` service.
//! [`Recorder`] wraps a recorder session and closes in `Drop`.
//!
//! The buffer event method is not wrapped because an event handle needs its
//! own owner.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::audrec::Audrec;
//!
//! let audrec = Audrec::open()?.expect("audrec already open");
//! # let _ = audrec;
//! # Ok::<(), nxrs::Error>(())
//! ```

use core::marker::PhantomData;
use core::mem;
use crate::guard::Guard;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

/// An exclusive guard for the global `audrec` service.
pub struct Audrec {
    _private: (),
}

impl Audrec {
    /// Initializes the `audrec` service.
    ///
    /// Returns `None` when another [`Audrec`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !OPEN.acquire()
        {
            return Ok(None);
        }
        // SAFETY: this process holds the only `audrec` guard.
        let res = unsafe { sys::audrecInitialize() };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Opens a final output recorder session.
    ///
    /// Returns the recording session and the output parameter.
    pub fn open_final_output_recorder(
        &self,
        param: &mut sys::FinalOutputRecorderParameter,
        aruid: u64,
    ) -> crate::Result<(Recorder<'_>, sys::FinalOutputRecorderParameterInternal)> {
        let mut raw: sys::AudrecRecorder = unsafe { mem::zeroed() };
        let mut out: sys::FinalOutputRecorderParameterInternal =
            unsafe { mem::zeroed() };
        // SAFETY: `raw` and `out` are writable, `param` is valid, and the
        // guard is open.
        let res = unsafe {
            sys::audrecOpenFinalOutputRecorder(&mut raw, param, aruid, &mut out)
        };
        crate::result::check(res)?;
        Ok((
            Recorder {
                raw,
                _guard: PhantomData,
            },
            out,
        ))
    }
}

impl Drop for Audrec {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `audrec` service.
        unsafe {
            sys::audrecExit();
        }
        OPEN.release();
    }
}

/// An owned audio recorder session.
pub struct Recorder<'a> {
    raw: sys::AudrecRecorder,
    _guard: PhantomData<&'a Audrec>,
}

impl Recorder<'_> {
    /// Starts recording.
    pub fn start(&mut self) -> crate::Result<()> {
        // SAFETY: the recorder session is open.
        let res = unsafe { sys::audrecRecorderStart(&mut self.raw) };
        crate::result::check(res)
    }

    /// Stops recording.
    pub fn stop(&mut self) -> crate::Result<()> {
        // SAFETY: the recorder session is open.
        let res = unsafe { sys::audrecRecorderStop(&mut self.raw) };
        crate::result::check(res)
    }

    /// Appends a final output recorder buffer.
    pub fn append_final_output_recorder_buffer(
        &mut self,
        buffer_client_ptr: u64,
        param: &mut sys::FinalOutputRecorderBuffer,
    ) -> crate::Result<()> {
        // SAFETY: `param` is valid and the recorder session is open.
        let res = unsafe {
            sys::audrecRecorderAppendFinalOutputRecorderBuffer(
                &mut self.raw,
                buffer_client_ptr,
                param,
            )
        };
        crate::result::check(res)
    }

    /// Gets released final output recorder buffers into `out_buffers`.
    ///
    /// Returns the updated count and the released output value.
    pub fn released_final_output_recorder_buffers(
        &mut self,
        out_buffers: &mut [u64],
    ) -> crate::Result<(u64, u64)> {
        let mut inout_count = out_buffers.len() as u64;
        let mut out_released: u64 = 0;
        // writable, and the recorder session is open.
        let res = unsafe {
            sys::audrecRecorderGetReleasedFinalOutputRecorderBuffers(
                &mut self.raw,
                out_buffers.as_mut_ptr(),
                &mut inout_count,
                &mut out_released,
            )
        };
        crate::result::check(res)?;
        Ok((inout_count, out_released))
    }
}

impl Drop for Recorder<'_> {
    fn drop(&mut self) {
        // SAFETY: this value owns the recorder session.
        unsafe {
            sys::audrecRecorderClose(&mut self.raw);
        }
    }
}
pub fn audrec_get_service_session() -> *mut sys::Service {
    unsafe { sys::audrecGetServiceSession() }
}
pub fn audrec_recorder_register_buffer_event(recorder: &mut sys::AudrecRecorder, out_event: &mut sys::Event) -> crate::Result<()> {
    let res = unsafe { sys::audrecRecorderRegisterBufferEvent(recorder, out_event) };
    crate::result::check(res)
}
