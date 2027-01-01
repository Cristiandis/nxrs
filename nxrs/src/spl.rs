//! Security Processor Liaison service wrappers from `switch/services/spl.h`.
//!
//! [`Spl`] is an exclusive guard for the `spl:` session. [`SplCrypto`] is an
//! exclusive guard for the `spl:mig` session. Each guard initializes its
//! service on creation and exits it in `Drop`.
//!
//! # Examples
//!
//! ```rust,ignore
//! use nxrs::spl::Spl;
//!
//! if let Some(spl) = Spl::open()? {
//!     let mut bytes = [0u8; 16];
//!     spl.random_bytes(&mut bytes)?;
//! }
//! # Ok::<(), nxrs::Error>(())
//! ```

use crate::guard::Guard;
use nxrs_sys as sys;

static SPL_OPEN: Guard = Guard::new();
static SPL_CRYPTO_OPEN: Guard = Guard::new();

/// An exclusive guard for the `spl:` session.
pub struct Spl {
    _private: (),
}

impl Spl {
    /// Initializes `spl:` and returns a guard.
    ///
    /// Returns `None` when another [`Spl`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !SPL_OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only `spl:` guard.
        let res = unsafe { sys::splInitialize() };
        if let Err(err) = crate::result::check(res) {
            SPL_OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Returns a configuration value.
    pub fn get_config(&self, item: sys::SplConfigItem) -> crate::Result<u64> {
        let mut out: u64 = 0;
        let res = unsafe { sys::splGetConfig(item, &mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Sets a configuration value.
    pub fn set_config(&self, item: sys::SplConfigItem, value: u64) -> crate::Result<()> {
        let res = unsafe { sys::splSetConfig(item, value) };
        crate::result::check(res)
    }

    /// Fills `out` with random bytes.
    pub fn random_bytes(&self, out: &mut [u8]) -> crate::Result<()> {
        let res = unsafe { sys::splGetRandomBytes(out.as_mut_ptr().cast(), out.len()) };
        crate::result::check(res)
    }

    /// Returns `true` when development mode is active.
    pub fn is_development(&self) -> crate::Result<bool> {
        let mut out = false;
        let res = unsafe { sys::splIsDevelopment(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Sets the boot reason.
    pub fn set_boot_reason(&self, value: u32) -> crate::Result<()> {
        let res = unsafe { sys::splSetBootReason(value) };
        crate::result::check(res)
    }

    /// Returns the boot reason.
    pub fn boot_reason(&self) -> crate::Result<u32> {
        let mut out: u32 = 0;
        let res = unsafe { sys::splGetBootReason(&mut out) };
        crate::result::check(res)?;
        Ok(out)
    }
}

impl Drop for Spl {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `spl:` session.
        unsafe {
            sys::splExit();
        }
        SPL_OPEN.release();
    }
}

/// An exclusive guard for the `spl:mig` crypto session.
pub struct SplCrypto {
    _private: (),
}

impl SplCrypto {
    /// Initializes `spl:mig` and returns a guard.
    ///
    /// Returns `None` when another [`SplCrypto`] guard is already alive.
    pub fn open() -> crate::Result<Option<Self>> {
        if !SPL_CRYPTO_OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only `spl:mig` guard.
        let res = unsafe { sys::splCryptoInitialize() };
        if let Err(err) = crate::result::check(res) {
            SPL_CRYPTO_OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Generates an AES key encryption key.
    pub fn generate_aes_kek(
        &self,
        wrapped_kek: &[u8; 16],
        key_generation: u32,
        option: u32,
    ) -> crate::Result<[u8; 16]> {
        let mut out = [0u8; 16];
        // SAFETY: input and output are 16-byte buffers.
        let res = unsafe {
            sys::splCryptoGenerateAesKek(
                wrapped_kek.as_ptr().cast(),
                key_generation,
                option,
                out.as_mut_ptr().cast(),
            )
        };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Loads an AES key into `keyslot`.
    pub fn load_aes_key(
        &self,
        sealed_kek: &[u8; 16],
        wrapped_key: &[u8; 16],
        keyslot: u32,
    ) -> crate::Result<()> {
        // SAFETY: both key buffers are 16 bytes.
        let res = unsafe {
            sys::splCryptoLoadAesKey(
                sealed_kek.as_ptr().cast(),
                wrapped_key.as_ptr().cast(),
                keyslot,
            )
        };
        crate::result::check(res)
    }

    /// Generates an AES key.
    pub fn generate_aes_key(
        &self,
        sealed_kek: &[u8; 16],
        wrapped_key: &[u8; 16],
    ) -> crate::Result<[u8; 16]> {
        let mut out = [0u8; 16];
        let res = unsafe {
            sys::splCryptoGenerateAesKey(
                sealed_kek.as_ptr().cast(),
                wrapped_key.as_ptr().cast(),
                out.as_mut_ptr().cast(),
            )
        };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Decrypts an AES key.
    pub fn decrypt_aes_key(
        &self,
        wrapped_key: &[u8; 16],
        key_generation: u32,
        option: u32,
    ) -> crate::Result<[u8; 16]> {
        let mut out = [0u8; 16];
        // SAFETY: input and output are 16-byte buffers.
        let res = unsafe {
            sys::splCryptoDecryptAesKey(
                wrapped_key.as_ptr().cast(),
                key_generation,
                option,
                out.as_mut_ptr().cast(),
            )
        };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Encrypts or decrypts `src` into `dst` with AES-CTR.
    ///
    /// # Panics
    ///
    /// Panics if `dst` is shorter than `src`.
    pub fn crypt_aes_ctr(
        &self,
        dst: &mut [u8],
        src: &[u8],
        keyslot: u32,
        ctr: &[u8; 16],
    ) -> crate::Result<()> {
        assert!(dst.len() >= src.len(), "output buffer is too small");
        let res = unsafe {
            sys::splCryptoCryptAesCtr(
                src.as_ptr().cast(),
                dst.as_mut_ptr().cast(),
                src.len(),
                keyslot,
                ctr.as_ptr().cast(),
            )
        };
        crate::result::check(res)
    }

    /// Computes an AES-CMAC with a loaded key slot.
    pub fn compute_cmac(&self, data: &[u8], keyslot: u32) -> crate::Result<[u8; 16]> {
        let mut out = [0u8; 16];
        let res = unsafe {
            sys::splCryptoComputeCmac(
                data.as_ptr().cast(),
                data.len(),
                keyslot,
                out.as_mut_ptr().cast(),
            )
        };
        crate::result::check(res)?;
        Ok(out)
    }

    /// Locks the AES engine and returns the acquired key slot.
    pub fn lock_aes_engine(&self) -> crate::Result<u32> {
        let mut keyslot: u32 = 0;
        let res = unsafe { sys::splCryptoLockAesEngine(&mut keyslot) };
        crate::result::check(res)?;
        Ok(keyslot)
    }

    /// Unlocks the AES engine key slot.
    pub fn unlock_aes_engine(&self, keyslot: u32) -> crate::Result<()> {
        let res = unsafe { sys::splCryptoUnlockAesEngine(keyslot) };
        crate::result::check(res)
    }
}

impl Drop for SplCrypto {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `spl:mig` session.
        unsafe {
            sys::splCryptoExit();
        }
        SPL_CRYPTO_OPEN.release();
    }
}

impl Spl {
    /// Returns the raw `spl:` service session.
    pub fn service_session() -> *mut sys::Service {
        unsafe { sys::splGetServiceSession() }
    }
}

impl SplCrypto {
    /// Returns the raw `spl:mig` service session.
    pub fn service_session() -> *mut sys::Service {
        unsafe { sys::splCryptoGetServiceSession() }
    }
}

static SPL_ES_OPEN: Guard = Guard::new();
static SPL_FS_OPEN: Guard = Guard::new();
static SPL_MANU_OPEN: Guard = Guard::new();
static SPL_SSL_OPEN: Guard = Guard::new();

/// An exclusive guard for the `spl:es` session.
pub struct SplEs {
    _private: (),
}

impl SplEs {
    /// Initializes `spl:es` and returns a guard.
    pub fn open() -> crate::Result<Option<Self>> {
        if !SPL_ES_OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only `spl:es` guard.
        let res = unsafe { sys::splEsInitialize() };
        if let Err(err) = crate::result::check(res) {
            SPL_ES_OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Returns the raw `spl:es` service session.
    pub fn service_session() -> *mut sys::Service {
        unsafe { sys::splEsGetServiceSession() }
    }

    /// Loads an e-license key.
    pub fn load_elicense_key(&self, sealed_key: &[u8; 16], keyslot: u32) -> crate::Result<()> {
        let res = unsafe { sys::splEsLoadElicenseKey(sealed_key.as_ptr().cast(), keyslot) };
        crate::result::check(res)
    }

    /// Loads an RSA-OAEP key.
    pub fn load_rsa_oaep_key(
        &self,
        sealed_kek: &[u8; 16],
        wrapped_key: &[u8; 16],
        wrapped_rsa_key: &[u8],
        version: sys::RsaKeyVersion,
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::splEsLoadRsaOaepKey(
                sealed_kek.as_ptr().cast(),
                wrapped_key.as_ptr().cast(),
                wrapped_rsa_key.as_ptr().cast(),
                wrapped_rsa_key.len(),
                version,
            )
        };
        crate::result::check(res)
    }

    /// Loads a secure exponentiation modulus key.
    pub fn load_secure_exp_mod_key(
        &self,
        sealed_kek: &[u8; 16],
        wrapped_key: &[u8; 16],
        wrapped_rsa_key: &[u8],
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::splEsLoadSecureExpModKey(
                sealed_kek.as_ptr().cast(),
                wrapped_key.as_ptr().cast(),
                wrapped_rsa_key.as_ptr().cast(),
                wrapped_rsa_key.len(),
            )
        };
        crate::result::check(res)
    }

    /// Performs secure exponentiation.
    pub fn secure_exp_mod(
        &self,
        input: &[u8; sys::SPL_RSA_BUFFER_SIZE as usize],
        modulus: &[u8; sys::SPL_RSA_BUFFER_SIZE as usize],
        dst: &mut [u8; sys::SPL_RSA_BUFFER_SIZE as usize],
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::splEsSecureExpMod(
                input.as_ptr().cast(),
                modulus.as_ptr().cast(),
                dst.as_mut_ptr().cast(),
            )
        };
        crate::result::check(res)
    }

    /// Unwraps an AES-wrapped title key.
    pub fn unwrap_aes_wrapped_titlekey(
        &self,
        aes_wrapped_titlekey: &[u8; 16],
        key_generation: u32,
        out_sealed_titlekey: &mut [u8; 16],
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::splEsUnwrapAesWrappedTitlekey(
                aes_wrapped_titlekey.as_ptr().cast(),
                key_generation,
                out_sealed_titlekey.as_mut_ptr().cast(),
            )
        };
        crate::result::check(res)
    }

    /// Unwraps an e-license key.
    pub fn unwrap_elicense_key(
        &self,
        rsa_wrapped_elicense_key: &[u8; sys::SPL_RSA_BUFFER_SIZE as usize],
        modulus: &[u8; sys::SPL_RSA_BUFFER_SIZE as usize],
        label_hash: &[u8],
        key_generation: u32,
        out_sealed_elicense_key: &mut [u8; 16],
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::splEsUnwrapElicenseKey(
                rsa_wrapped_elicense_key.as_ptr().cast(),
                modulus.as_ptr().cast(),
                label_hash.as_ptr().cast(),
                label_hash.len(),
                key_generation,
                out_sealed_elicense_key.as_mut_ptr().cast(),
            )
        };
        crate::result::check(res)
    }

    /// Unwraps an RSA-OAEP-wrapped title key.
    pub fn unwrap_rsa_oaep_wrapped_titlekey(
        &self,
        rsa_wrapped_titlekey: &[u8; sys::SPL_RSA_BUFFER_SIZE as usize],
        modulus: &[u8; sys::SPL_RSA_BUFFER_SIZE as usize],
        label_hash: &[u8],
        key_generation: u32,
        out_sealed_titlekey: &mut [u8; 16],
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::splEsUnwrapRsaOaepWrappedTitlekey(
                rsa_wrapped_titlekey.as_ptr().cast(),
                modulus.as_ptr().cast(),
                label_hash.as_ptr().cast(),
                label_hash.len(),
                key_generation,
                out_sealed_titlekey.as_mut_ptr().cast(),
            )
        };
        crate::result::check(res)
    }
}

impl Drop for SplEs {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `spl:es` session.
        unsafe {
            sys::splEsExit();
        }
        SPL_ES_OPEN.release();
    }
}

/// An exclusive guard for the `spl:fs` session.
pub struct SplFs {
    _private: (),
}

impl SplFs {
    /// Initializes `spl:fs` and returns a guard.
    pub fn open() -> crate::Result<Option<Self>> {
        if !SPL_FS_OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only `spl:fs` guard.
        let res = unsafe { sys::splFsInitialize() };
        if let Err(err) = crate::result::check(res) {
            SPL_FS_OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Returns the raw `spl:fs` service session.
    pub fn service_session() -> *mut sys::Service {
        unsafe { sys::splFsGetServiceSession() }
    }

    /// Generates a specific AES key.
    pub fn generate_specific_aes_key(
        &self,
        wrapped_key: &[u8; 16],
        key_generation: u32,
        option: u32,
        out_sealed_key: &mut [u8; 16],
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::splFsGenerateSpecificAesKey(
                wrapped_key.as_ptr().cast(),
                key_generation,
                option,
                out_sealed_key.as_mut_ptr().cast(),
            )
        };
        crate::result::check(res)
    }

    /// Gets the package2 hash.
    pub fn package2_hash(&self, out_hash: &mut [u8; 32]) -> crate::Result<()> {
        // SAFETY: `out_hash` is a 32-byte buffer, the size libnx expects.
        let res = unsafe { sys::splFsGetPackage2Hash(out_hash.as_mut_ptr().cast()) };
        crate::result::check(res)
    }

    /// Loads a secure exponentiation modulus key.
    pub fn load_secure_exp_mod_key(
        &self,
        sealed_kek: &[u8; 16],
        wrapped_key: &[u8; 16],
        wrapped_rsa_key: &[u8],
        version: sys::RsaKeyVersion,
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::splFsLoadSecureExpModKey(
                sealed_kek.as_ptr().cast(),
                wrapped_key.as_ptr().cast(),
                wrapped_rsa_key.as_ptr().cast(),
                wrapped_rsa_key.len(),
                version,
            )
        };
        crate::result::check(res)
    }

    /// Loads a title key.
    pub fn load_titlekey(&self, sealed_titlekey: &[u8; 16], keyslot: u32) -> crate::Result<()> {
        let res = unsafe { sys::splFsLoadTitlekey(sealed_titlekey.as_ptr().cast(), keyslot) };
        crate::result::check(res)
    }

    /// Performs secure exponentiation.
    pub fn secure_exp_mod(
        &self,
        input: &[u8; sys::SPL_RSA_BUFFER_SIZE as usize],
        modulus: &[u8; sys::SPL_RSA_BUFFER_SIZE as usize],
        dst: &mut [u8; sys::SPL_RSA_BUFFER_SIZE as usize],
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::splFsSecureExpMod(
                input.as_ptr().cast(),
                modulus.as_ptr().cast(),
                dst.as_mut_ptr().cast(),
            )
        };
        crate::result::check(res)
    }
}

impl Drop for SplFs {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `spl:fs` session.
        unsafe {
            sys::splFsExit();
        }
        SPL_FS_OPEN.release();
    }
}

/// An exclusive guard for the `spl:manu` session.
pub struct SplManu {
    _private: (),
}

impl SplManu {
    /// Initializes `spl:manu` and returns a guard.
    pub fn open() -> crate::Result<Option<Self>> {
        if !SPL_MANU_OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only `spl:manu` guard.
        let res = unsafe { sys::splManuInitialize() };
        if let Err(err) = crate::result::check(res) {
            SPL_MANU_OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Returns the raw `spl:manu` service session.
    pub fn service_session() -> *mut sys::Service {
        unsafe { sys::splManuGetServiceSession() }
    }

    /// Encrypts an RSA key for import.
    pub fn encrypt_rsa_key_for_import(
        &self,
        sealed_kek_pre: &[u8; 16],
        wrapped_key_pre: &[u8; 16],
        sealed_kek_post: &[u8; 16],
        wrapped_kek_post: &[u8; 16],
        option: u32,
        wrapped_rsa_key: &[u8],
        out_wrapped_rsa_key: &mut [u8],
        rsa_key_size: usize,
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::splManuEncryptRsaKeyForImport(
                sealed_kek_pre.as_ptr().cast(),
                wrapped_key_pre.as_ptr().cast(),
                sealed_kek_post.as_ptr().cast(),
                wrapped_kek_post.as_ptr().cast(),
                option,
                wrapped_rsa_key.as_ptr().cast(),
                out_wrapped_rsa_key.as_mut_ptr().cast(),
                rsa_key_size,
            )
        };
        crate::result::check(res)
    }
}

impl Drop for SplManu {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `spl:manu` session.
        unsafe {
            sys::splManuExit();
        }
        SPL_MANU_OPEN.release();
    }
}

/// An exclusive guard for the `spl:ssl` session.
pub struct SplSsl {
    _private: (),
}

impl SplSsl {
    /// Initializes `spl:ssl` and returns a guard.
    pub fn open() -> crate::Result<Option<Self>> {
        if !SPL_SSL_OPEN.acquire() {
            return Ok(None);
        }
        // SAFETY: this process holds the only `spl:ssl` guard.
        let res = unsafe { sys::splSslInitialize() };
        if let Err(err) = crate::result::check(res) {
            SPL_SSL_OPEN.release();
            return Err(err);
        }
        Ok(Some(Self { _private: () }))
    }

    /// Returns the raw `spl:ssl` service session.
    pub fn service_session() -> *mut sys::Service {
        unsafe { sys::splSslGetServiceSession() }
    }

    /// Loads a secure exponentiation modulus key.
    pub fn load_secure_exp_mod_key(
        &self,
        sealed_kek: &[u8; 16],
        wrapped_key: &[u8; 16],
        wrapped_rsa_key: &[u8],
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::splSslLoadSecureExpModKey(
                sealed_kek.as_ptr().cast(),
                wrapped_key.as_ptr().cast(),
                wrapped_rsa_key.as_ptr().cast(),
                wrapped_rsa_key.len(),
            )
        };
        crate::result::check(res)
    }

    /// Performs secure exponentiation.
    pub fn secure_exp_mod(
        &self,
        input: &[u8; sys::SPL_RSA_BUFFER_SIZE as usize],
        modulus: &[u8; sys::SPL_RSA_BUFFER_SIZE as usize],
        dst: &mut [u8; sys::SPL_RSA_BUFFER_SIZE as usize],
    ) -> crate::Result<()> {
        let res = unsafe {
            sys::splSslSecureExpMod(
                input.as_ptr().cast(),
                modulus.as_ptr().cast(),
                dst.as_mut_ptr().cast(),
            )
        };
        crate::result::check(res)
    }
}

impl Drop for SplSsl {
    fn drop(&mut self) {
        // SAFETY: this guard owns the open `spl:ssl` session.
        unsafe {
            sys::splSslExit();
        }
        SPL_SSL_OPEN.release();
    }
}

/// Decrypts an RSA private key.
pub fn rsa_decrypt_private_key(
    sealed_kek: &[u8; 16],
    wrapped_key: &[u8; 16],
    wrapped_rsa_key: &[u8],
    version: sys::RsaKeyVersion,
    dst: &mut [u8],
) -> crate::Result<()> {
    let res = unsafe {
        sys::splRsaDecryptPrivateKey(
            sealed_kek.as_ptr().cast(),
            wrapped_key.as_ptr().cast(),
            wrapped_rsa_key.as_ptr().cast(),
            wrapped_rsa_key.len(),
            version,
            dst.as_mut_ptr().cast(),
            dst.len(),
        )
    };
    crate::result::check(res)
}

/// Performs user exponentiation.
pub fn user_exp_mod(
    input: &[u8; sys::SPL_RSA_BUFFER_SIZE as usize],
    modulus: &[u8; sys::SPL_RSA_BUFFER_SIZE as usize],
    exp: &[u8],
    dst: &mut [u8; sys::SPL_RSA_BUFFER_SIZE as usize],
) -> crate::Result<()> {
    // SAFETY: all buffers are the size libnx expects.
    let res = unsafe {
        sys::splUserExpMod(
            input.as_ptr().cast(),
            modulus.as_ptr().cast(),
            exp.as_ptr().cast(),
            exp.len(),
            dst.as_mut_ptr().cast(),
        )
    };
    crate::result::check(res)
}

/// Encrypts an RSA key for import through spl:manu.
pub fn manu_encrypt_rsa_key_for_import(
    sealed_kek_pre: &[u8; 16],
    wrapped_key_pre: &[u8; 16],
    sealed_kek_post: &[u8; 16],
    wrapped_kek_post: &[u8; 16],
    option: u32,
    wrapped_rsa_key: &[u8],
    out_wrapped_rsa_key: &mut [u8],
    rsa_key_size: usize,
) -> crate::Result<()> {
    let res = unsafe {
        sys::splManuEncryptRsaKeyForImport(
            sealed_kek_pre.as_ptr().cast(),
            wrapped_key_pre.as_ptr().cast(),
            sealed_kek_post.as_ptr().cast(),
            wrapped_kek_post.as_ptr().cast(),
            option,
            wrapped_rsa_key.as_ptr().cast(),
            out_wrapped_rsa_key.as_mut_ptr().cast(),
            rsa_key_size,
        )
    };
    crate::result::check(res)
}

impl Spl {
    /// Returns an event that is signaled by the security engine.
    ///
    /// Calls `splCryptoGetSecurityEngineEvent`.
    pub fn crypto_get_security_engine_event(&self) -> crate::Result<crate::sync::Event> {
        // SAFETY: zero is a valid value for this plain struct.
        let mut out_event: sys::Event = unsafe { core::mem::zeroed() };
        let res = unsafe { sys::splCryptoGetSecurityEngineEvent(&mut out_event) };
        crate::result::check(res)?;
        // SAFETY: libnx filled in the event and this is its only owner.
        Ok(unsafe { crate::sync::Event::from_raw(out_event) })
    }
}
