//! SSL service wrappers from `switch/services/ssl.h`.
//!
//! [`Ssl`] is an exclusive guard for the global `ssl` service. [`Context`]
//! and [`Connection`] wrap libnx `SslContext` and `SslConnection` sessions and
//! close them in `Drop`. A connection borrows its context, and a context
//! borrows the service guard.
//!
//! Event output methods are not wrapped because an event handle needs its
//! own owner.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::ssl::Ssl;
//!
//! let ssl = Ssl::open(3)?.expect("ssl already open");
//! let ctx = ssl.create_context(0)?;
//! let mut conn = ctx.create_connection()?;
//! # let _ = conn;
//! # Ok::<(), nxrs::Error>(())
//! ```

use core::ffi::{CStr, c_char, c_int, c_void};
use core::marker::PhantomData;
use core::mem;
use crate::guard::Guard;
use nxrs_sys as sys;

static OPEN: Guard = Guard::new();

/// An exclusive guard for the global `ssl` service.
pub struct Ssl {
    _private: (),
}

impl Ssl {
    /// Initializes the `ssl` service.
    ///
    /// `num_sessions` must be in the range 1 to 4. A default value of 3
    /// works. Returns `None` when another [`Ssl`] guard is already alive.
    pub fn open(num_sessions: u32) -> crate::Result<Option<Self>> {
        if !OPEN.acquire()
        {
            return Ok(None);
        }
        // SAFETY: this process holds the only `ssl` guard.
        let res = unsafe { sys::sslInitialize(num_sessions) };
        if let Err(err) = crate::result::check(res) {
            OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Gets the number of open contexts.
    pub fn context_count(&self) -> crate::Result<u32> {
        let mut out: u32 = 0;
        let res = unsafe { sys::sslGetContextCount(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the buffer size needed for the requested built in certificates.
    pub fn certificate_buf_size(&self, ca_cert_ids: &[u32]) -> crate::Result<u32> {
        let mut out: u32 = 0;
        // writable, and the guard is open.
        let res = unsafe {
            sys::sslGetCertificateBufSize(
                ca_cert_ids.as_ptr() as *mut u32,
                ca_cert_ids.len() as u32,
                &mut out,
            )
        };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets built in certificates into `buffer`.
    ///
    /// `ca_cert_ids` receives the certificate ids. Returns the total count.
    pub fn certificates(
        &self,
        buffer: &mut [u8],
        ca_cert_ids: &mut [u32],
    ) -> crate::Result<u32> {
        let mut total: u32 = 0;
        // SAFETY: `buffer` and `ca_cert_ids` are writable for their lengths,
        // `total` is writable, and the guard is open.
        let res = unsafe {
            sys::sslGetCertificates(
                buffer.as_mut_ptr().cast(),
                buffer.len() as u32,
                ca_cert_ids.as_mut_ptr(),
                ca_cert_ids.len() as u32,
                &mut total,
            )
        };
        crate::result::check(res)?;
        Ok(total)
    }

    /// Flushes the session cache for `host`.
    pub fn flush_session_cache(
        &self,
        host: &CStr,
        option_type: sys::SslFlushSessionCacheOptionType,
    ) -> crate::Result<u32> {
        let mut out: u32 = 0;
        // guard is open.
        let res = unsafe {
            sys::sslFlushSessionCache(
                host.as_ptr(),
                host.to_bytes_with_nul().len(),
                option_type,
                &mut out,
            )
        };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Sets a debug option from `buffer`.
    pub fn set_debug_option(
        &self,
        buffer: &[u8],
        option_type: sys::SslDebugOptionType,
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::sslSetDebugOption(buffer.as_ptr().cast(), buffer.len(), option_type)
        };
        crate::result::check(res)
    }

    /// Gets a debug option into `buffer`.
    pub fn get_debug_option(
        &self,
        buffer: &mut [u8],
        option_type: sys::SslDebugOptionType,
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::sslGetDebugOption(
                buffer.as_mut_ptr().cast(),
                buffer.len(),
                option_type,
            )
        };
        crate::result::check(res)
    }

    /// Clears the TLS 1.2 fallback flag.
    pub fn clear_tls12_fallback_flag(&self) -> crate::Result<()> {
        let res = unsafe { sys::sslClearTls12FallbackFlag() };
        crate::result::check(res)
    }

    /// Sets the SSL thread core mask.
    pub fn set_thread_core_mask(&self, mask: u64) -> crate::Result<()> {
        let res = unsafe { sys::sslSetThreadCoreMask(mask) };
        crate::result::check(res)
    }

    /// Gets the SSL thread core mask.
    pub fn thread_core_mask(&self) -> crate::Result<u64> {
        let mut out: u64 = 0;
        let res = unsafe { sys::sslGetThreadCoreMask(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Creates an SSL context.
    ///
    /// `ssl_version` is passed to libnx without changes. Use 0 for the
    /// default version.
    pub fn create_context(&self, ssl_version: u32) -> crate::Result<Context<'_>> {
        let mut raw: sys::SslContext = unsafe { mem::zeroed() };
        let res = unsafe { sys::sslCreateContext(&mut raw, ssl_version) };
        crate::result::check(res)?;
        Ok(Context {
            raw,
            _guard: PhantomData,
        })
    }
}

impl Drop for Ssl {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `ssl` service.
        unsafe {
            sys::sslExit();
        }
        OPEN.release();
    }
}

/// An owned SSL context session.
pub struct Context<'a> {
    raw: sys::SslContext,
    _guard: PhantomData<&'a Ssl>,
}

impl Context<'_> {
    /// Sets an option on the context.
    pub fn set_option(
        &mut self,
        option: sys::SslContextOption,
        value: i32,
    ) -> crate::Result<()> {
        // SAFETY: the context session is open.
        let res = unsafe { sys::sslContextSetOption(&mut self.raw, option, value) };
        crate::result::check(res)
    }

    /// Gets an option from the context.
    pub fn option(&mut self, option: sys::SslContextOption) -> crate::Result<i32> {
        let mut out: i32 = 0;
        let res = unsafe { sys::sslContextGetOption(&mut self.raw, option, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the number of connections in this context.
    pub fn connection_count(&mut self) -> crate::Result<u32> {
        let mut out: u32 = 0;
        let res = unsafe {
            sys::sslContextGetConnectionCount(&mut self.raw, &mut out)
        };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Creates a connection in this context.
    pub fn create_connection(&mut self) -> crate::Result<Connection<'_>> {
        let mut raw: sys::SslConnection = unsafe { mem::zeroed() };
        let res = unsafe { sys::sslContextCreateConnection(&mut self.raw, &mut raw) };
        crate::result::check(res)?;
        Ok(Connection {
            raw,
            _guard: PhantomData,
        })
    }

    /// Creates a connection for the system context.
    pub fn create_connection_for_system(&mut self) -> crate::Result<Connection<'_>> {
        let mut raw: sys::SslConnection = unsafe { mem::zeroed() };
        let res = unsafe {
            sys::sslContextCreateConnectionForSystem(&mut self.raw, &mut raw)
        };
        crate::result::check(res)?;
        Ok(Connection {
            raw,
            _guard: PhantomData,
        })
    }

    /// Imports a server certificate.
    ///
    /// Returns the imported certificate id.
    pub fn import_server_pki(
        &mut self,
        buffer: &[u8],
        format: sys::SslCertificateFormat,
    ) -> crate::Result<u64> {
        let mut id: u64 = 0;
        // the context session is open.
        let res = unsafe {
            sys::sslContextImportServerPki(
                &mut self.raw,
                buffer.as_ptr().cast(),
                buffer.len() as u32,
                format,
                &mut id,
            )
        };
        crate::result::check(res)?;
        Ok(id)
    }

    /// Imports a client PKCS#12 bundle.
    ///
    /// Returns the imported certificate id.
    pub fn import_client_pki(
        &mut self,
        pkcs12: &[u8],
        password: Option<&CStr>,
    ) -> crate::Result<u64> {
        let mut id: u64 = 0;
        let (pw, pw_size) = match password {
            Some(pw) => (pw.as_ptr(), pw.to_bytes().len() as u32),
            None => (core::ptr::null(), 0),
        };
        // `pw_size`, `id` is writable, and the context session is open.
        let res = unsafe {
            sys::sslContextImportClientPki(
                &mut self.raw,
                pkcs12.as_ptr().cast(),
                pkcs12.len() as u32,
                pw,
                pw_size,
                &mut id,
            )
        };
        crate::result::check(res)?;
        Ok(id)
    }

    /// Removes imported PKI data by `id`.
    pub fn remove_pki(&mut self, id: u64) -> crate::Result<()> {
        // SAFETY: the context session is open.
        let res = unsafe { sys::sslContextRemovePki(&mut self.raw, id) };
        crate::result::check(res)
    }

    /// Registers internal PKI data.
    ///
    /// Returns the imported certificate id.
    pub fn register_internal_pki(
        &mut self,
        internal_pki: sys::SslInternalPki,
    ) -> crate::Result<u64> {
        let mut id: u64 = 0;
        let res = unsafe {
            sys::sslContextRegisterInternalPki(&mut self.raw, internal_pki, &mut id)
        };
        crate::result::check(res)?;
        Ok(id)
    }

    /// Adds a policy OID to the context.
    pub fn add_policy_oid(&mut self, oid: &CStr) -> crate::Result<()> {
        let res = unsafe {
            sys::sslContextAddPolicyOid(
                &mut self.raw,
                oid.as_ptr(),
                oid.to_bytes().len() as u32,
            )
        };
        crate::result::check(res)
    }

    /// Imports a certificate revocation list.
    ///
    /// Returns the imported CRL id.
    pub fn import_crl(&mut self, buffer: &[u8]) -> crate::Result<u64> {
        let mut id: u64 = 0;
        // the context session is open.
        let res = unsafe {
            sys::sslContextImportCrl(
                &mut self.raw,
                buffer.as_ptr().cast(),
                buffer.len() as u32,
                &mut id,
            )
        };
        crate::result::check(res)?;
        Ok(id)
    }

    /// Imports a client certificate and key.
    ///
    /// Returns the imported certificate id.
    pub fn import_client_cert_key_pki(
        &mut self,
        cert: &[u8],
        key: &[u8],
        format: sys::SslCertificateFormat,
    ) -> crate::Result<u64> {
        let mut id: u64 = 0;
        // SAFETY: both inputs are readable for their lengths, `id` is
        // writable, and the context session is open.
        let res = unsafe {
            sys::sslContextImportClientCertKeyPki(
                &mut self.raw,
                cert.as_ptr().cast(),
                cert.len() as u32,
                key.as_ptr().cast(),
                key.len() as u32,
                format,
                &mut id,
            )
        };
        crate::result::check(res)?;
        Ok(id)
    }

    /// Generates a private key and certificate.
    ///
    /// Returns the certificate size and key size.
    pub fn generate_private_key_and_cert(
        &mut self,
        cert: &mut [u8],
        key: &mut [u8],
        val: u32,
        params: &sys::SslKeyAndCertParams,
    ) -> crate::Result<(u32, u32)> {
        let mut cert_size: u32 = 0;
        let mut key_size: u32 = 0;
        // readable, both size outputs are writable, and the context session
        // is open.
        let res = unsafe {
            sys::sslContextGeneratePrivateKeyAndCert(
                &mut self.raw,
                cert.as_mut_ptr().cast(),
                cert.len() as u32,
                key.as_mut_ptr().cast(),
                key.len() as u32,
                val,
                params,
                &mut cert_size,
                &mut key_size,
            )
        };
        crate::result::check(res)?;
        Ok((cert_size, key_size))
    }
}

impl Drop for Context<'_> {
    fn drop(&mut self) {
        // SAFETY: this value owns the context session.
        unsafe {
            sys::sslContextClose(&mut self.raw);
        }
    }
}

/// An owned SSL connection session.
pub struct Connection<'a> {
    raw: sys::SslConnection,
    _guard: PhantomData<&'a mut Context<'a>>,
}

impl Connection<'_> {
    /// Sets the socket descriptor for the connection.
    ///
    /// Returns the output socket descriptor from libnx.
    pub fn set_socket_descriptor(&mut self, sockfd: c_int) -> crate::Result<c_int> {
        let mut out: c_int = 0;
        let res = unsafe {
            sys::sslConnectionSetSocketDescriptor(&mut self.raw, sockfd, &mut out)
        };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Sets the host name used for verification.
    pub fn set_host_name(&mut self, host: &CStr) -> crate::Result<()> {
        let res = unsafe {
            sys::sslConnectionSetHostName(
                &mut self.raw,
                host.as_ptr(),
                host.to_bytes_with_nul().len() as u32,
            )
        };
        crate::result::check(res)
    }

    /// Sets the certificate verify option.
    pub fn set_verify_option(&mut self, verify_option: u32) -> crate::Result<()> {
        let res = unsafe {
            sys::sslConnectionSetVerifyOption(&mut self.raw, verify_option)
        };
        crate::result::check(res)
    }

    /// Sets the IO mode.
    pub fn set_io_mode(&mut self, mode: sys::SslIoMode) -> crate::Result<()> {
        let res = unsafe { sys::sslConnectionSetIoMode(&mut self.raw, mode) };
        crate::result::check(res)
    }

    /// Gets the socket descriptor.
    pub fn socket_descriptor(&mut self) -> crate::Result<c_int> {
        let mut out: c_int = 0;
        let res = unsafe {
            sys::sslConnectionGetSocketDescriptor(&mut self.raw, &mut out)
        };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the host name into `buffer`.
    ///
    /// Returns the output size.
    pub fn host_name(&mut self, buffer: &mut [c_char]) -> crate::Result<u32> {
        let mut out: u32 = 0;
        // and the connection is open.
        let res = unsafe {
            sys::sslConnectionGetHostName(
                &mut self.raw,
                buffer.as_mut_ptr(),
                buffer.len() as u32,
                &mut out,
            )
        };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the certificate verify option.
    pub fn verify_option(&mut self) -> crate::Result<u32> {
        let mut out: u32 = 0;
        let res = unsafe {
            sys::sslConnectionGetVerifyOption(&mut self.raw, &mut out)
        };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the IO mode.
    pub fn io_mode(&mut self) -> crate::Result<sys::SslIoMode> {
        let mut out: sys::SslIoMode = 0;
        let res = unsafe { sys::sslConnectionGetIoMode(&mut self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Runs the TLS handshake.
    ///
    /// Returns the certificate buffer size and the total certificate count.
    pub fn do_handshake(&mut self, server_certbuf: &mut [u8]) -> crate::Result<(u32, u32)> {
        let mut out_size: u32 = 0;
        let mut total_certs: u32 = 0;
        // are writable, and the connection is open.
        let res = unsafe {
            sys::sslConnectionDoHandshake(
                &mut self.raw,
                &mut out_size,
                &mut total_certs,
                server_certbuf.as_mut_ptr().cast(),
                server_certbuf.len() as u32,
            )
        };
        crate::result::check(res)?;
        Ok((out_size, total_certs))
    }

    /// Reads data into `buffer`.
    ///
    /// Returns the number of bytes read.
    pub fn read(&mut self, buffer: &mut [u8]) -> crate::Result<u32> {
        let mut out_size: u32 = 0;
        // writable, and the connection is open.
        let res = unsafe {
            sys::sslConnectionRead(
                &mut self.raw,
                buffer.as_mut_ptr().cast(),
                buffer.len() as u32,
                &mut out_size,
            )
        };
        crate::result::check(res)?;
        Ok(out_size)
    }

    /// Writes data from `buffer`.
    ///
    /// Returns the number of bytes written.
    pub fn write(&mut self, buffer: &[u8]) -> crate::Result<u32> {
        let mut out_size: u32 = 0;
        // writable, and the connection is open.
        let res = unsafe {
            sys::sslConnectionWrite(
                &mut self.raw,
                buffer.as_ptr().cast(),
                buffer.len() as u32,
                &mut out_size,
            )
        };
        crate::result::check(res)?;
        Ok(out_size)
    }

    /// Returns the number of pending bytes.
    pub fn pending(&mut self) -> crate::Result<i32> {
        let mut out: i32 = 0;
        let res = unsafe { sys::sslConnectionPending(&mut self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Peeks data into `buffer` without removing it from the stream.
    ///
    /// Returns the number of bytes copied.
    pub fn peek(&mut self, buffer: &mut [u8]) -> crate::Result<u32> {
        let mut out_size: u32 = 0;
        // writable, and the connection is open.
        let res = unsafe {
            sys::sslConnectionPeek(
                &mut self.raw,
                buffer.as_mut_ptr().cast(),
                buffer.len() as u32,
                &mut out_size,
            )
        };
        crate::result::check(res)?;
        Ok(out_size)
    }

    /// Polls the connection.
    ///
    /// Returns the output poll event.
    pub fn poll(&mut self, in_pollevent: u32, timeout: u32) -> crate::Result<u32> {
        let mut out: u32 = 0;
        let res = unsafe {
            sys::sslConnectionPoll(&mut self.raw, in_pollevent, &mut out, timeout)
        };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Checks for a certificate verify error.
    ///
    /// A verify error is returned as `Err`.
    pub fn verify_cert_error(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::sslConnectionGetVerifyCertError(&mut self.raw) };
        crate::result::check(res)
    }

    /// Gets the needed server certificate buffer size.
    pub fn needed_server_cert_buffer_size(&mut self) -> crate::Result<u32> {
        let mut out: u32 = 0;
        let res = unsafe {
            sys::sslConnectionGetNeededServerCertBufferSize(&mut self.raw, &mut out)
        };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Sets the session cache mode.
    pub fn set_session_cache_mode(
        &mut self,
        mode: sys::SslSessionCacheMode,
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::sslConnectionSetSessionCacheMode(&mut self.raw, mode)
        };
        crate::result::check(res)
    }

    /// Gets the session cache mode.
    pub fn session_cache_mode(&mut self) -> crate::Result<sys::SslSessionCacheMode> {
        let mut out: sys::SslSessionCacheMode = 0;
        let res = unsafe {
            sys::sslConnectionGetSessionCacheMode(&mut self.raw, &mut out)
        };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Flushes the session cache.
    pub fn flush_session_cache(&mut self) -> crate::Result<()> {
        let res = unsafe { sys::sslConnectionFlushSessionCache(&mut self.raw) };
        crate::result::check(res)
    }

    /// Sets the renegotiation mode.
    pub fn set_renegotiation_mode(
        &mut self,
        mode: sys::SslRenegotiationMode,
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::sslConnectionSetRenegotiationMode(&mut self.raw, mode)
        };
        crate::result::check(res)
    }

    /// Gets the renegotiation mode.
    pub fn renegotiation_mode(&mut self) -> crate::Result<sys::SslRenegotiationMode> {
        let mut out: sys::SslRenegotiationMode = 0;
        let res = unsafe {
            sys::sslConnectionGetRenegotiationMode(&mut self.raw, &mut out)
        };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Sets a connection option flag.
    pub fn set_option(&mut self, option: sys::SslOptionType, flag: bool) -> crate::Result<()> {
        let res = unsafe {
            sys::sslConnectionSetOption(&mut self.raw, option, flag)
        };
        crate::result::check(res)
    }

    /// Gets a connection option flag.
    pub fn option(&mut self, option: sys::SslOptionType) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe {
            sys::sslConnectionGetOption(&mut self.raw, option, &mut out)
        };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets certificate verify errors into `errors`.
    ///
    /// Returns the two output counts.
    pub fn verify_cert_errors(
        &mut self,
        errors: &mut [sys::Result],
    ) -> crate::Result<(u32, u32)> {
        let mut out0: u32 = 0;
        let mut out1: u32 = 0;
        // writable, and the connection is open.
        let res = unsafe {
            sys::sslConnectionGetVerifyCertErrors(
                &mut self.raw,
                &mut out0,
                &mut out1,
                errors.as_mut_ptr(),
                errors.len() as u32,
            )
        };
        crate::result::check(res)?;
        Ok((out0, out1))
    }

    /// Gets cipher information.
    pub fn cipher_info(&mut self) -> crate::Result<sys::SslCipherInfo> {
        let mut out: sys::SslCipherInfo = unsafe { mem::zeroed() };
        let res = unsafe { sys::sslConnectionGetCipherInfo(&mut self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Sets the next ALPN protocol proposal.
    pub fn set_next_alpn_proto(&mut self, buffer: &[u8]) -> crate::Result<()> {
        // open.
        let res = unsafe {
            sys::sslConnectionSetNextAlpnProto(
                &mut self.raw,
                buffer.as_ptr() as *const u8,
                buffer.len() as u32,
            )
        };
        crate::result::check(res)
    }

    /// Gets the next ALPN protocol state and data.
    ///
    /// Returns the output size.
    pub fn get_next_alpn_proto(
        &mut self,
        state: &mut sys::SslAlpnProtoState,
        buffer: &mut [u8],
    ) -> crate::Result<u32> {
        let mut out: u32 = 0;
        // SAFETY: all pointers are valid for their lengths and the
        // connection is open.
        let res = unsafe {
            sys::sslConnectionGetNextAlpnProto(
                &mut self.raw,
                state,
                &mut out,
                buffer.as_mut_ptr() as *mut u8,
                buffer.len() as u32,
            )
        };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Sets the DTLS socket descriptor and cookie data.
    ///
    /// Returns the output socket descriptor from libnx.
    pub fn set_dtls_socket_descriptor(
        &mut self,
        sockfd: c_int,
        cookie: &[u8],
    ) -> crate::Result<c_int> {
        let mut out: c_int = 0;
        // and the connection is open.
        let res = unsafe {
            sys::sslConnectionSetDtlsSocketDescriptor(
                &mut self.raw,
                sockfd,
                cookie.as_ptr().cast(),
                cookie.len(),
                &mut out,
            )
        };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Gets the DTLS handshake timeout.
    pub fn dtls_handshake_timeout(&mut self) -> crate::Result<u64> {
        let mut out: u64 = 0;
        let res = unsafe {
            sys::sslConnectionGetDtlsHandshakeTimeout(&mut self.raw, &mut out)
        };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Sets a private connection option.
    pub fn set_private_option(
        &mut self,
        option: sys::SslPrivateOptionType,
        value: u32,
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::sslConnectionSetPrivateOption(&mut self.raw, option, value)
        };
        crate::result::check(res)
    }

    /// Sets the SRTP cipher list.
    pub fn set_srtp_ciphers(&mut self, ciphers: &[u16]) -> crate::Result<()> {
        // open.
        let res = unsafe {
            sys::sslConnectionSetSrtpCiphers(
                &mut self.raw,
                ciphers.as_ptr(),
                ciphers.len() as u32,
            )
        };
        crate::result::check(res)
    }

    /// Gets the current SRTP cipher.
    pub fn srtp_cipher(&mut self) -> crate::Result<u16> {
        let mut out: u16 = 0;
        let res = unsafe { sys::sslConnectionGetSrtpCipher(&mut self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Exports keying material into `outbuf`.
    pub fn export_keying_material(
        &mut self,
        outbuf: &mut [u8],
        label: &CStr,
        context: &[u8],
    ) -> crate::Result<()> {
        // `context` is readable for its length. The connection is open.
        let res = unsafe {
            sys::sslConnectionExportKeyingMaterial(
                &mut self.raw,
                outbuf.as_mut_ptr() as *mut u8,
                outbuf.len() as u32,
                label.as_ptr(),
                label.to_bytes().len() as u32,
                context.as_ptr().cast(),
                context.len() as u32,
            )
        };
        crate::result::check(res)
    }

    /// Sets the connection IO timeout.
    pub fn set_io_timeout(&mut self, timeout: u32) -> crate::Result<()> {
        let res = unsafe { sys::sslConnectionSetIoTimeout(&mut self.raw, timeout) };
        crate::result::check(res)
    }

    /// Gets the connection IO timeout.
    pub fn io_timeout(&mut self) -> crate::Result<u32> {
        let mut out: u32 = 0;
        let res = unsafe { sys::sslConnectionGetIoTimeout(&mut self.raw, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }
}

impl Drop for Connection<'_> {
    fn drop(&mut self) {
        // SAFETY: this value owns the connection session.
        unsafe {
            sys::sslConnectionClose(&mut self.raw);
        }
    }
}

/// Gets one certificate detail from a server certificate buffer.
///
/// Returns a subslice of `certbuf` and the output certificate size from
/// libnx. Returns `None` when libnx points outside `certbuf`.
pub fn server_cert_detail<'a>(
    certbuf: &'a [u8],
    cert_index: u32,
) -> crate::Result<Option<(&'a [u8], u32)>> {
    let mut cert: *mut c_void = core::ptr::null_mut();
    let mut cert_size: u32 = 0;
    // writable, and the service session is borrowed by `certbuf` usage.
    let res = unsafe {
        sys::sslConnectionGetServerCertDetail(
            certbuf.as_ptr().cast(),
            certbuf.len() as u32,
            cert_index,
            &mut cert,
            &mut cert_size,
        )
    };
    crate::result::check(res)?;
    let base = certbuf.as_ptr() as usize;
    let ptr = cert as usize;
    let size = cert_size as usize;
    if ptr < base {
        return Ok(None);
    }
    let offset = ptr - base;
    let Some(end) = offset.checked_add(size) else {
        return Ok(None);
    };
    if end > certbuf.len() {
        return Ok(None);
    }
    Ok(Some((&certbuf[offset..end], cert_size)))
}
pub fn ssl_get_service_session() -> *mut sys::Service {
    unsafe { sys::sslGetServiceSession() }
}

impl Connection<'_> {
    /// Returns the socket descriptor attached to this connection.
    ///
    /// Calls `socketSslConnectionGetSocketDescriptor` from the socket
    /// driver. Unlike [`Connection::socket_descriptor`], it returns the
    /// descriptor directly and does not report a libnx result code.
    pub fn kernel_socket_descriptor(&mut self) -> i32 {
        unsafe { sys::socketSslConnectionGetSocketDescriptor(&mut self.raw) }
    }

    /// Attaches `sockfd` to this connection.
    ///
    /// Calls `socketSslConnectionSetSocketDescriptor`. Returns the output
    /// socket descriptor on success and -1 on error.
    pub fn attach_socket_descriptor(&mut self, sockfd: i32) -> i32 {
        unsafe { sys::socketSslConnectionSetSocketDescriptor(&mut self.raw, sockfd) }
    }

    /// Attaches a DTLS socket and remote address to this connection.
    ///
    /// Calls `socketSslConnectionSetDtlsSocketDescriptor` from the socket
    /// driver. `addr` holds the encoded socket address bytes. Returns the
    /// output socket descriptor on success and -1 on error. Unlike
    /// [`Connection::set_dtls_socket_descriptor`], `addr` is an encoded socket
    /// address, not a DTLS cookie.
    pub fn set_kernel_dtls_socket_descriptor(&mut self, sockfd: i32, addr: &[u8]) -> i32 {
        let len = addr.len().min(u32::MAX as usize) as sys::socklen_t;
        // `len` bytes.
        unsafe {
            sys::socketSslConnectionSetDtlsSocketDescriptor(
                &mut self.raw,
                sockfd,
                addr.as_ptr().cast(),
                len,
            )
        }
    }
}
