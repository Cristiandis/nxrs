//! Cryptographic helpers from the libnx `crypto` headers.
//!
//! This module wraps the SHA-256 API from `switch/crypto/sha256.h`. The
//! functions use the console's hardware acceleration and need no service
//! initialization.
//!
//! # Examples
//!
//! ```rust,ignore
//! let digest = nxrs::crypto::sha256(b"hello");
//!
//! let mut hasher = nxrs::crypto::Sha256::new();
//! hasher.update(b"hel");
//! hasher.update(b"lo");
//! assert_eq!(hasher.finalize(), digest);
//! ```

use core::mem;
use nxrs_sys as sys;

/// Size of a SHA-256 digest in bytes.
pub const SHA256_HASH_SIZE: usize = 32;

/// Size of a SHA-1 digest in bytes.
pub const SHA1_HASH_SIZE: usize = 20;

/// Maximum key length for the HMAC wrappers in bytes (one SHA block).
pub const HMAC_KEY_MAX: usize = 64;

/// Computes the SHA-256 digest of `data`.
pub fn sha256(data: &[u8]) -> [u8; SHA256_HASH_SIZE] {
    let mut digest = [0u8; SHA256_HASH_SIZE];
    // SAFETY: the destination is 32 bytes, matching SHA256_HASH_SIZE, and
    // `data` is a readable slice with its length passed to libnx.
    unsafe {
        sys::sha256CalculateHash(
            digest.as_mut_ptr().cast(),
            data.as_ptr().cast(),
            data.len(),
        );
    }
    digest
}

/// An incremental SHA-256 hasher.
///
/// The value owns a libnx `Sha256Context`. `finalize` consumes the value,
/// because libnx finalizes the context before writing the hash.
pub struct Sha256 {
    raw: sys::Sha256Context,
}

impl Sha256 {
    /// Creates a new SHA-256 context.
    pub fn new() -> Self {
        let mut raw: sys::Sha256Context = unsafe { mem::zeroed() };
        unsafe {
            sys::sha256ContextCreate(&mut raw);
        }
        Self { raw }
    }

    /// Adds `data` to the hash.
    ///
    /// Calls `sha256ContextUpdate`. Do not call it after `finalize`,
    /// which consumes the hasher.
    pub fn update(&mut self, data: &[u8]) {
        // and the length comes from that slice.
        unsafe {
            sys::sha256ContextUpdate(&mut self.raw, data.as_ptr().cast(), data.len());
        }
    }

    /// Finalizes the hash and returns the 32-byte digest.
    pub fn finalize(mut self) -> [u8; SHA256_HASH_SIZE] {
        let mut digest = [0u8; SHA256_HASH_SIZE];
        // 32-byte writable buffer, matching SHA256_HASH_SIZE.
        unsafe {
            sys::sha256ContextGetHash(&mut self.raw, digest.as_mut_ptr().cast());
        }
        digest
    }
}

impl Default for Sha256 {
    /// Creates a new SHA-256 context with [`Sha256::new`].
    fn default() -> Self {
        Self::new()
    }
}

/// Computes the SHA-1 digest of `data`.
pub fn sha1(data: &[u8]) -> [u8; SHA1_HASH_SIZE] {
    let mut digest = [0u8; SHA1_HASH_SIZE];
    // SAFETY: the destination is 20 bytes, matching SHA1_HASH_SIZE, and
    // `data` is a readable slice with its length passed to libnx.
    unsafe {
        sys::sha1CalculateHash(
            digest.as_mut_ptr().cast(),
            data.as_ptr().cast(),
            data.len(),
        );
    }
    digest
}

/// An incremental SHA-1 hasher.
///
/// The value owns a libnx `Sha1Context`. `finalize` consumes the value,
/// because libnx finalizes the context before writing the hash.
pub struct Sha1 {
    raw: sys::Sha1Context,
}

impl Sha1 {
    /// Creates a new SHA-1 context.
    pub fn new() -> Self {
        let mut raw: sys::Sha1Context = unsafe { mem::zeroed() };
        unsafe {
            sys::sha1ContextCreate(&mut raw);
        }
        Self { raw }
    }

    /// Adds `data` to the hash.
    pub fn update(&mut self, data: &[u8]) {
        // length comes from that slice.
        unsafe {
            sys::sha1ContextUpdate(&mut self.raw, data.as_ptr().cast(), data.len());
        }
    }

    /// Finalizes the hash and returns the 20-byte digest.
    pub fn finalize(mut self) -> [u8; SHA1_HASH_SIZE] {
        let mut digest = [0u8; SHA1_HASH_SIZE];
        // SAFETY: `self.raw` is initialized and `digest` is a 20-byte buffer.
        unsafe {
            sys::sha1ContextGetHash(&mut self.raw, digest.as_mut_ptr().cast());
        }
        digest
    }
}

impl Default for Sha1 {
    /// Creates a new SHA-1 context with [`Sha1::new`].
    fn default() -> Self {
        Self::new()
    }
}

/// Computes HMAC-SHA-256 over `data` with `key`.
///
///
/// # Panics
///
/// Panics if `key` is longer than [`HMAC_KEY_MAX`] bytes.
pub fn hmac_sha256(key: &[u8], data: &[u8]) -> [u8; SHA256_HASH_SIZE] {
    assert!(
        key.len() <= HMAC_KEY_MAX,
        "HMAC key is longer than one SHA-256 block"
    );
    let mut mac = [0u8; SHA256_HASH_SIZE];
    // SAFETY: both slices are valid for their lengths, and the destination is
    // 32 bytes.
    unsafe {
        sys::hmacSha256CalculateMac(
            mac.as_mut_ptr().cast(),
            key.as_ptr().cast(),
            key.len(),
            data.as_ptr().cast(),
            data.len(),
        );
    }
    mac
}

/// An incremental HMAC-SHA-256 generator.
///
/// The value owns a libnx `HmacSha256Context`.
pub struct HmacSha256 {
    raw: sys::HmacSha256Context,
}

impl HmacSha256 {
    /// Creates a new HMAC-SHA-256 context with `key`.
    ///
    /// # Panics
    ///
    /// Panics if `key` is longer than [`HMAC_KEY_MAX`] bytes.
    pub fn new(key: &[u8]) -> Self {
        assert!(
            key.len() <= HMAC_KEY_MAX,
            "HMAC key is longer than one SHA-256 block"
        );
        let mut raw: sys::HmacSha256Context = unsafe { mem::zeroed() };
        unsafe {
            sys::hmacSha256ContextCreate(&mut raw, key.as_ptr().cast(), key.len());
        }
        Self { raw }
    }

    /// Adds `data` to the MAC.
    pub fn update(&mut self, data: &[u8]) {
        unsafe {
            sys::hmacSha256ContextUpdate(&mut self.raw, data.as_ptr().cast(), data.len());
        }
    }

    /// Finalizes the MAC and returns the 32-byte value.
    pub fn finalize(mut self) -> [u8; SHA256_HASH_SIZE] {
        let mut mac = [0u8; SHA256_HASH_SIZE];
        // SAFETY: `self.raw` is initialized and `mac` is a 32-byte buffer.
        unsafe {
            sys::hmacSha256ContextGetMac(&mut self.raw, mac.as_mut_ptr().cast());
        }
        mac
    }
}

/// Computes HMAC-SHA-1 over `data` with `key`.
///
///
/// # Panics
///
/// Panics if `key` is longer than [`HMAC_KEY_MAX`] bytes.
pub fn hmac_sha1(key: &[u8], data: &[u8]) -> [u8; SHA1_HASH_SIZE] {
    assert!(
        key.len() <= HMAC_KEY_MAX,
        "HMAC key is longer than one SHA-1 block"
    );
    let mut mac = [0u8; SHA1_HASH_SIZE];
    // SAFETY: both slices are valid for their lengths, and the destination is
    // 20 bytes.
    unsafe {
        sys::hmacSha1CalculateMac(
            mac.as_mut_ptr().cast(),
            key.as_ptr().cast(),
            key.len(),
            data.as_ptr().cast(),
            data.len(),
        );
    }
    mac
}

/// An incremental HMAC-SHA-1 generator.
///
/// The value owns a libnx `HmacSha1Context`.
pub struct HmacSha1 {
    raw: sys::HmacSha1Context,
}

impl HmacSha1 {
    /// Creates a new HMAC-SHA-1 context with `key`.
    ///
    /// # Panics
    ///
    /// Panics if `key` is longer than [`HMAC_KEY_MAX`] bytes.
    pub fn new(key: &[u8]) -> Self {
        assert!(
            key.len() <= HMAC_KEY_MAX,
            "HMAC key is longer than one SHA-1 block"
        );
        let mut raw: sys::HmacSha1Context = unsafe { mem::zeroed() };
        unsafe {
            sys::hmacSha1ContextCreate(&mut raw, key.as_ptr().cast(), key.len());
        }
        Self { raw }
    }

    /// Adds `data` to the MAC.
    pub fn update(&mut self, data: &[u8]) {
        unsafe {
            sys::hmacSha1ContextUpdate(&mut self.raw, data.as_ptr().cast(), data.len());
        }
    }

    /// Finalizes the MAC and returns the 20-byte value.
    pub fn finalize(mut self) -> [u8; SHA1_HASH_SIZE] {
        let mut mac = [0u8; SHA1_HASH_SIZE];
        // SAFETY: `self.raw` is initialized and `mac` is a 20-byte buffer.
        unsafe {
            sys::hmacSha1ContextGetMac(&mut self.raw, mac.as_mut_ptr().cast());
        }
        mac
    }
}

/// Computes the CRC-32 of `data`.
///
/// Calls libnx's `crc32Calculate`.
pub fn crc32(data: &[u8]) -> u32 {
    // SAFETY: `data` is a readable slice and the length comes from it.
    unsafe { sys::nxrs_inline_crc32Calculate(data.as_ptr().cast(), data.len()) }
}

/// Continues a CRC-32 calculation with `seed`.
///
/// Calls libnx's `crc32CalculateWithSeed`.
pub fn crc32_with_seed(seed: u32, data: &[u8]) -> u32 {
    // SAFETY: `data` is a readable slice and the length comes from it.
    unsafe { sys::nxrs_inline_crc32CalculateWithSeed(seed, data.as_ptr().cast(), data.len()) }
}

/// Computes the CRC-32C (Castagnoli) of `data`.
///
/// Calls libnx's `crc32cCalculate`.
pub fn crc32c(data: &[u8]) -> u32 {
    // SAFETY: `data` is a readable slice and the length comes from it.
    unsafe { sys::nxrs_inline_crc32cCalculate(data.as_ptr().cast(), data.len()) }
}

/// Continues a CRC-32C calculation with `seed`.
///
/// Calls libnx's `crc32cCalculateWithSeed`.
pub fn crc32c_with_seed(seed: u32, data: &[u8]) -> u32 {
    // SAFETY: `data` is a readable slice and the length comes from it.
    unsafe { sys::nxrs_inline_crc32cCalculateWithSeed(seed, data.as_ptr().cast(), data.len()) }
}

/// Encrypts one 16-byte block with AES-128 in ECB mode.
///
/// Calls `aes128ContextCreate` and `aes128EncryptBlock`.
pub fn aes128_encrypt_block(key: &[u8; 16], block: &[u8; 16]) -> [u8; 16] {
    let mut ctx: sys::Aes128Context = unsafe { mem::zeroed() };
    let mut out = [0u8; 16];
    // and writes exactly one block.
    unsafe {
        sys::aes128ContextCreate(&mut ctx, key.as_ptr().cast(), true);
        sys::aes128EncryptBlock(&ctx, out.as_mut_ptr().cast(), block.as_ptr().cast());
    }
    out
}

/// Decrypts one 16-byte block with AES-128 in ECB mode.
///
/// Calls `aes128ContextCreate` and `aes128DecryptBlock`.
pub fn aes128_decrypt_block(key: &[u8; 16], block: &[u8; 16]) -> [u8; 16] {
    let mut ctx: sys::Aes128Context = unsafe { mem::zeroed() };
    let mut out = [0u8; 16];
    // and writes exactly one block.
    unsafe {
        sys::aes128ContextCreate(&mut ctx, key.as_ptr().cast(), false);
        sys::aes128DecryptBlock(&ctx, out.as_mut_ptr().cast(), block.as_ptr().cast());
    }
    out
}

/// Encrypts one 16-byte block with AES-192 in ECB mode.
///
/// Calls `aes192ContextCreate` and `aes192EncryptBlock`.
pub fn aes192_encrypt_block(key: &[u8; 24], block: &[u8; 16]) -> [u8; 16] {
    let mut ctx: sys::Aes192Context = unsafe { mem::zeroed() };
    let mut out = [0u8; 16];
    // SAFETY: the key is 24 bytes, both buffers are 16 bytes, and libnx reads
    // and writes exactly one block.
    unsafe {
        sys::aes192ContextCreate(&mut ctx, key.as_ptr().cast(), true);
        sys::aes192EncryptBlock(&ctx, out.as_mut_ptr().cast(), block.as_ptr().cast());
    }
    out
}

/// Decrypts one 16-byte block with AES-192 in ECB mode.
///
/// Calls `aes192ContextCreate` and `aes192DecryptBlock`.
pub fn aes192_decrypt_block(key: &[u8; 24], block: &[u8; 16]) -> [u8; 16] {
    let mut ctx: sys::Aes192Context = unsafe { mem::zeroed() };
    let mut out = [0u8; 16];
    // SAFETY: the key is 24 bytes, both buffers are 16 bytes, and libnx reads
    // and writes exactly one block.
    unsafe {
        sys::aes192ContextCreate(&mut ctx, key.as_ptr().cast(), false);
        sys::aes192DecryptBlock(&ctx, out.as_mut_ptr().cast(), block.as_ptr().cast());
    }
    out
}

/// Encrypts one 16-byte block with AES-256 in ECB mode.
///
/// Calls `aes256ContextCreate` and `aes256EncryptBlock`.
pub fn aes256_encrypt_block(key: &[u8; 32], block: &[u8; 16]) -> [u8; 16] {
    let mut ctx: sys::Aes256Context = unsafe { mem::zeroed() };
    let mut out = [0u8; 16];
    // SAFETY: the key is 32 bytes, both buffers are 16 bytes, and libnx reads
    // and writes exactly one block.
    unsafe {
        sys::aes256ContextCreate(&mut ctx, key.as_ptr().cast(), true);
        sys::aes256EncryptBlock(&ctx, out.as_mut_ptr().cast(), block.as_ptr().cast());
    }
    out
}

/// Decrypts one 16-byte block with AES-256 in ECB mode.
///
/// Calls `aes256ContextCreate` and `aes256DecryptBlock`.
pub fn aes256_decrypt_block(key: &[u8; 32], block: &[u8; 16]) -> [u8; 16] {
    let mut ctx: sys::Aes256Context = unsafe { mem::zeroed() };
    let mut out = [0u8; 16];
    // SAFETY: the key is 32 bytes, both buffers are 16 bytes, and libnx reads
    // and writes exactly one block.
    unsafe {
        sys::aes256ContextCreate(&mut ctx, key.as_ptr().cast(), false);
        sys::aes256DecryptBlock(&ctx, out.as_mut_ptr().cast(), block.as_ptr().cast());
    }
    out
}

/// AES-128 CBC context.
pub struct Aes128Cbc {
    raw: sys::Aes128CbcContext,
    encrypting: bool,
}

impl Aes128Cbc {
    /// Creates an AES-128 CBC context for encryption or decryption.
    pub fn new(key: &[u8; 16], iv: &[u8; 16], encrypting: bool) -> Self {
        let mut raw: sys::Aes128CbcContext = unsafe { mem::zeroed() };
        unsafe {
            sys::aes128CbcContextCreate(
                &mut raw,
                key.as_ptr().cast(),
                iv.as_ptr().cast(),
                encrypting,
            );
        }
        Self { raw, encrypting }
    }

    /// Resets the CBC initialization vector.
    pub fn reset_iv(&mut self, iv: &[u8; 16]) {
        unsafe {
            sys::aes128CbcContextResetIv(&mut self.raw, iv.as_ptr().cast());
        }
    }

    /// Encrypts `src` into `dst` and returns the number of bytes written.
    ///
    /// # Panics
    ///
    /// Panics if the context is not an encryptor or `dst` is shorter than
    /// `src`.
    pub fn encrypt(&mut self, dst: &mut [u8], src: &[u8]) -> usize {
        assert!(self.encrypting, "CBC context is a decryptor");
        assert!(dst.len() >= src.len(), "output buffer is too small");
        // initialized for encryption.
        unsafe {
            sys::aes128CbcEncrypt(
                &mut self.raw,
                dst.as_mut_ptr().cast(),
                src.as_ptr().cast(),
                src.len(),
            )
        }
    }

    /// Decrypts `src` into `dst` and returns the number of bytes written.
    ///
    /// # Panics
    ///
    /// Panics if the context is not a decryptor or `dst` is shorter than
    /// `src`.
    pub fn decrypt(&mut self, dst: &mut [u8], src: &[u8]) -> usize {
        assert!(!self.encrypting, "CBC context is an encryptor");
        assert!(dst.len() >= src.len(), "output buffer is too small");
        // initialized for decryption.
        unsafe {
            sys::aes128CbcDecrypt(
                &mut self.raw,
                dst.as_mut_ptr().cast(),
                src.as_ptr().cast(),
                src.len(),
            )
        }
    }
}

/// AES-192 CBC context.
pub struct Aes192Cbc {
    raw: sys::Aes192CbcContext,
    encrypting: bool,
}

impl Aes192Cbc {
    /// Creates an AES-192 CBC context for encryption or decryption.
    pub fn new(key: &[u8; 24], iv: &[u8; 16], encrypting: bool) -> Self {
        let mut raw: sys::Aes192CbcContext = unsafe { mem::zeroed() };
        unsafe {
            sys::aes192CbcContextCreate(
                &mut raw,
                key.as_ptr().cast(),
                iv.as_ptr().cast(),
                encrypting,
            );
        }
        Self { raw, encrypting }
    }

    /// Resets the CBC initialization vector.
    pub fn reset_iv(&mut self, iv: &[u8; 16]) {
        unsafe {
            sys::aes192CbcContextResetIv(&mut self.raw, iv.as_ptr().cast());
        }
    }

    /// Encrypts `src` into `dst` and returns the number of bytes written.
    ///
    /// # Panics
    ///
    /// Panics if the context is not an encryptor or `dst` is shorter than
    /// `src`.
    pub fn encrypt(&mut self, dst: &mut [u8], src: &[u8]) -> usize {
        assert!(self.encrypting, "CBC context is a decryptor");
        assert!(dst.len() >= src.len(), "output buffer is too small");
        // initialized for encryption.
        unsafe {
            sys::aes192CbcEncrypt(
                &mut self.raw,
                dst.as_mut_ptr().cast(),
                src.as_ptr().cast(),
                src.len(),
            )
        }
    }

    /// Decrypts `src` into `dst` and returns the number of bytes written.
    ///
    /// # Panics
    ///
    /// Panics if the context is not a decryptor or `dst` is shorter than
    /// `src`.
    pub fn decrypt(&mut self, dst: &mut [u8], src: &[u8]) -> usize {
        assert!(!self.encrypting, "CBC context is an encryptor");
        assert!(dst.len() >= src.len(), "output buffer is too small");
        // initialized for decryption.
        unsafe {
            sys::aes192CbcDecrypt(
                &mut self.raw,
                dst.as_mut_ptr().cast(),
                src.as_ptr().cast(),
                src.len(),
            )
        }
    }
}

/// AES-256 CBC context.
pub struct Aes256Cbc {
    raw: sys::Aes256CbcContext,
    encrypting: bool,
}

impl Aes256Cbc {
    /// Creates an AES-256 CBC context for encryption or decryption.
    pub fn new(key: &[u8; 32], iv: &[u8; 16], encrypting: bool) -> Self {
        let mut raw: sys::Aes256CbcContext = unsafe { mem::zeroed() };
        unsafe {
            sys::aes256CbcContextCreate(
                &mut raw,
                key.as_ptr().cast(),
                iv.as_ptr().cast(),
                encrypting,
            );
        }
        Self { raw, encrypting }
    }

    /// Resets the CBC initialization vector.
    pub fn reset_iv(&mut self, iv: &[u8; 16]) {
        unsafe {
            sys::aes256CbcContextResetIv(&mut self.raw, iv.as_ptr().cast());
        }
    }

    /// Encrypts `src` into `dst` and returns the number of bytes written.
    ///
    /// # Panics
    ///
    /// Panics if the context is not an encryptor or `dst` is shorter than
    /// `src`.
    pub fn encrypt(&mut self, dst: &mut [u8], src: &[u8]) -> usize {
        assert!(self.encrypting, "CBC context is a decryptor");
        assert!(dst.len() >= src.len(), "output buffer is too small");
        // initialized for encryption.
        unsafe {
            sys::aes256CbcEncrypt(
                &mut self.raw,
                dst.as_mut_ptr().cast(),
                src.as_ptr().cast(),
                src.len(),
            )
        }
    }

    /// Decrypts `src` into `dst` and returns the number of bytes written.
    ///
    /// # Panics
    ///
    /// Panics if the context is not a decryptor or `dst` is shorter than
    /// `src`.
    pub fn decrypt(&mut self, dst: &mut [u8], src: &[u8]) -> usize {
        assert!(!self.encrypting, "CBC context is an encryptor");
        assert!(dst.len() >= src.len(), "output buffer is too small");
        // initialized for decryption.
        unsafe {
            sys::aes256CbcDecrypt(
                &mut self.raw,
                dst.as_mut_ptr().cast(),
                src.as_ptr().cast(),
                src.len(),
            )
        }
    }
}

/// AES-128 CTR context.
pub struct Aes128Ctr {
    raw: sys::Aes128CtrContext,
}

impl Aes128Ctr {
    /// Creates an AES-128 CTR context.
    pub fn new(key: &[u8; 16], ctr: &[u8; 16]) -> Self {
        let mut raw: sys::Aes128CtrContext = unsafe { mem::zeroed() };
        unsafe {
            sys::aes128CtrContextCreate(&mut raw, key.as_ptr().cast(), ctr.as_ptr().cast());
        }
        Self { raw }
    }

    /// Resets the CTR counter block.
    pub fn reset_ctr(&mut self, ctr: &[u8; 16]) {
        unsafe {
            sys::aes128CtrContextResetCtr(&mut self.raw, ctr.as_ptr().cast());
        }
    }

    /// Encrypts or decrypts `src` into `dst`.
    ///
    /// # Panics
    ///
    /// Panics if `dst` is shorter than `src`.
    pub fn crypt(&mut self, dst: &mut [u8], src: &[u8]) {
        assert!(dst.len() >= src.len(), "output buffer is too small");
        // initialized.
        unsafe {
            sys::aes128CtrCrypt(
                &mut self.raw,
                dst.as_mut_ptr().cast(),
                src.as_ptr().cast(),
                src.len(),
            );
        }
    }
}

/// AES-192 CTR context.
pub struct Aes192Ctr {
    raw: sys::Aes192CtrContext,
}

impl Aes192Ctr {
    /// Creates an AES-192 CTR context.
    pub fn new(key: &[u8; 24], ctr: &[u8; 16]) -> Self {
        let mut raw: sys::Aes192CtrContext = unsafe { mem::zeroed() };
        unsafe {
            sys::aes192CtrContextCreate(&mut raw, key.as_ptr().cast(), ctr.as_ptr().cast());
        }
        Self { raw }
    }

    /// Resets the CTR counter block.
    pub fn reset_ctr(&mut self, ctr: &[u8; 16]) {
        unsafe {
            sys::aes192CtrContextResetCtr(&mut self.raw, ctr.as_ptr().cast());
        }
    }

    /// Encrypts or decrypts `src` into `dst`.
    ///
    /// # Panics
    ///
    /// Panics if `dst` is shorter than `src`.
    pub fn crypt(&mut self, dst: &mut [u8], src: &[u8]) {
        assert!(dst.len() >= src.len(), "output buffer is too small");
        // initialized.
        unsafe {
            sys::aes192CtrCrypt(
                &mut self.raw,
                dst.as_mut_ptr().cast(),
                src.as_ptr().cast(),
                src.len(),
            );
        }
    }
}

/// AES-256 CTR context.
pub struct Aes256Ctr {
    raw: sys::Aes256CtrContext,
}

impl Aes256Ctr {
    /// Creates an AES-256 CTR context.
    pub fn new(key: &[u8; 32], ctr: &[u8; 16]) -> Self {
        let mut raw: sys::Aes256CtrContext = unsafe { mem::zeroed() };
        unsafe {
            sys::aes256CtrContextCreate(&mut raw, key.as_ptr().cast(), ctr.as_ptr().cast());
        }
        Self { raw }
    }

    /// Resets the CTR counter block.
    pub fn reset_ctr(&mut self, ctr: &[u8; 16]) {
        unsafe {
            sys::aes256CtrContextResetCtr(&mut self.raw, ctr.as_ptr().cast());
        }
    }

    /// Encrypts or decrypts `src` into `dst`.
    ///
    /// # Panics
    ///
    /// Panics if `dst` is shorter than `src`.
    pub fn crypt(&mut self, dst: &mut [u8], src: &[u8]) {
        assert!(dst.len() >= src.len(), "output buffer is too small");
        // initialized.
        unsafe {
            sys::aes256CtrCrypt(
                &mut self.raw,
                dst.as_mut_ptr().cast(),
                src.as_ptr().cast(),
                src.len(),
            );
        }
    }
}

/// AES-128 XTS context.
pub struct Aes128Xts {
    raw: sys::Aes128XtsContext,
    encrypting: bool,
}

impl Aes128Xts {
    /// Creates an AES-128 XTS context for encryption or decryption.
    pub fn new(key0: &[u8; 16], key1: &[u8; 16], encrypting: bool) -> Self {
        let mut raw: sys::Aes128XtsContext = unsafe { mem::zeroed() };
        unsafe {
            sys::aes128XtsContextCreate(
                &mut raw,
                key0.as_ptr().cast(),
                key1.as_ptr().cast(),
                encrypting,
            );
        }
        Self { raw, encrypting }
    }

    /// Resets the XTS tweak.
    pub fn reset_tweak(&mut self, tweak: &[u8; 16]) {
        unsafe {
            sys::aes128XtsContextResetTweak(&mut self.raw, tweak.as_ptr().cast());
        }
    }

    /// Resets the XTS tweak from a sector number.
    pub fn reset_sector(&mut self, sector: u64, nintendo: bool) {
        // values.
        unsafe {
            sys::aes128XtsContextResetSector(&mut self.raw, sector, nintendo);
        }
    }

    /// Encrypts `src` into `dst` and returns the number of bytes written.
    ///
    /// # Panics
    ///
    /// Panics if the context is not an encryptor or `dst` is shorter than
    /// `src`.
    pub fn encrypt(&mut self, dst: &mut [u8], src: &[u8]) -> usize {
        assert!(self.encrypting, "XTS context is a decryptor");
        assert!(dst.len() >= src.len(), "output buffer is too small");
        // initialized for encryption.
        unsafe {
            sys::aes128XtsEncrypt(
                &mut self.raw,
                dst.as_mut_ptr().cast(),
                src.as_ptr().cast(),
                src.len(),
            )
        }
    }

    /// Decrypts `src` into `dst` and returns the number of bytes written.
    ///
    /// # Panics
    ///
    /// Panics if the context is not a decryptor or `dst` is shorter than
    /// `src`.
    pub fn decrypt(&mut self, dst: &mut [u8], src: &[u8]) -> usize {
        assert!(!self.encrypting, "XTS context is an encryptor");
        assert!(dst.len() >= src.len(), "output buffer is too small");
        // initialized for decryption.
        unsafe {
            sys::aes128XtsDecrypt(
                &mut self.raw,
                dst.as_mut_ptr().cast(),
                src.as_ptr().cast(),
                src.len(),
            )
        }
    }
}

/// AES-192 XTS context.
pub struct Aes192Xts {
    raw: sys::Aes192XtsContext,
    encrypting: bool,
}

impl Aes192Xts {
    /// Creates an AES-192 XTS context for encryption or decryption.
    pub fn new(key0: &[u8; 24], key1: &[u8; 24], encrypting: bool) -> Self {
        let mut raw: sys::Aes192XtsContext = unsafe { mem::zeroed() };
        unsafe {
            sys::aes192XtsContextCreate(
                &mut raw,
                key0.as_ptr().cast(),
                key1.as_ptr().cast(),
                encrypting,
            );
        }
        Self { raw, encrypting }
    }

    /// Resets the XTS tweak.
    pub fn reset_tweak(&mut self, tweak: &[u8; 16]) {
        unsafe {
            sys::aes192XtsContextResetTweak(&mut self.raw, tweak.as_ptr().cast());
        }
    }

    /// Resets the XTS tweak from a sector number.
    pub fn reset_sector(&mut self, sector: u64, nintendo: bool) {
        // values.
        unsafe {
            sys::aes192XtsContextResetSector(&mut self.raw, sector, nintendo);
        }
    }

    /// Encrypts `src` into `dst` and returns the number of bytes written.
    ///
    /// # Panics
    ///
    /// Panics if the context is not an encryptor or `dst` is shorter than
    /// `src`.
    pub fn encrypt(&mut self, dst: &mut [u8], src: &[u8]) -> usize {
        assert!(self.encrypting, "XTS context is a decryptor");
        assert!(dst.len() >= src.len(), "output buffer is too small");
        // initialized for encryption.
        unsafe {
            sys::aes192XtsEncrypt(
                &mut self.raw,
                dst.as_mut_ptr().cast(),
                src.as_ptr().cast(),
                src.len(),
            )
        }
    }

    /// Decrypts `src` into `dst` and returns the number of bytes written.
    ///
    /// # Panics
    ///
    /// Panics if the context is not a decryptor or `dst` is shorter than
    /// `src`.
    pub fn decrypt(&mut self, dst: &mut [u8], src: &[u8]) -> usize {
        assert!(!self.encrypting, "XTS context is an encryptor");
        assert!(dst.len() >= src.len(), "output buffer is too small");
        // initialized for decryption.
        unsafe {
            sys::aes192XtsDecrypt(
                &mut self.raw,
                dst.as_mut_ptr().cast(),
                src.as_ptr().cast(),
                src.len(),
            )
        }
    }
}

/// AES-256 XTS context.
pub struct Aes256Xts {
    raw: sys::Aes256XtsContext,
    encrypting: bool,
}

impl Aes256Xts {
    /// Creates an AES-256 XTS context for encryption or decryption.
    pub fn new(key0: &[u8; 32], key1: &[u8; 32], encrypting: bool) -> Self {
        let mut raw: sys::Aes256XtsContext = unsafe { mem::zeroed() };
        unsafe {
            sys::aes256XtsContextCreate(
                &mut raw,
                key0.as_ptr().cast(),
                key1.as_ptr().cast(),
                encrypting,
            );
        }
        Self { raw, encrypting }
    }

    /// Resets the XTS tweak.
    pub fn reset_tweak(&mut self, tweak: &[u8; 16]) {
        unsafe {
            sys::aes256XtsContextResetTweak(&mut self.raw, tweak.as_ptr().cast());
        }
    }

    /// Resets the XTS tweak from a sector number.
    pub fn reset_sector(&mut self, sector: u64, nintendo: bool) {
        // values.
        unsafe {
            sys::aes256XtsContextResetSector(&mut self.raw, sector, nintendo);
        }
    }

    /// Encrypts `src` into `dst` and returns the number of bytes written.
    ///
    /// # Panics
    ///
    /// Panics if the context is not an encryptor or `dst` is shorter than
    /// `src`.
    pub fn encrypt(&mut self, dst: &mut [u8], src: &[u8]) -> usize {
        assert!(self.encrypting, "XTS context is a decryptor");
        assert!(dst.len() >= src.len(), "output buffer is too small");
        // initialized for encryption.
        unsafe {
            sys::aes256XtsEncrypt(
                &mut self.raw,
                dst.as_mut_ptr().cast(),
                src.as_ptr().cast(),
                src.len(),
            )
        }
    }

    /// Decrypts `src` into `dst` and returns the number of bytes written.
    ///
    /// # Panics
    ///
    /// Panics if the context is not a decryptor or `dst` is shorter than
    /// `src`.
    pub fn decrypt(&mut self, dst: &mut [u8], src: &[u8]) -> usize {
        assert!(!self.encrypting, "XTS context is an encryptor");
        assert!(dst.len() >= src.len(), "output buffer is too small");
        // initialized for decryption.
        unsafe {
            sys::aes256XtsDecrypt(
                &mut self.raw,
                dst.as_mut_ptr().cast(),
                src.as_ptr().cast(),
                src.len(),
            )
        }
    }
}

/// Computes the AES-128-CMAC of `data` with `key`.
pub fn cmac_aes128(key: &[u8; 16], data: &[u8]) -> [u8; 16] {
    let mut mac = [0u8; 16];
    // SAFETY: key, data, and mac are valid for their lengths.
    unsafe {
        sys::cmacAes128CalculateMac(
            mac.as_mut_ptr().cast(),
            key.as_ptr().cast(),
            data.as_ptr().cast(),
            data.len(),
        );
    }
    mac
}

/// Incremental AES-128-CMAC generator.
pub struct CmacAes128 {
    raw: sys::Aes128CmacContext,
}

impl CmacAes128 {
    /// Creates an AES-128-CMAC context with `key`.
    pub fn new(key: &[u8; 16]) -> Self {
        let mut raw: sys::Aes128CmacContext = unsafe { mem::zeroed() };
        unsafe {
            sys::cmacAes128ContextCreate(&mut raw, key.as_ptr().cast());
        }
        Self { raw }
    }

    /// Adds `data` to the MAC.
    pub fn update(&mut self, data: &[u8]) {
        unsafe {
            sys::cmacAes128ContextUpdate(&mut self.raw, data.as_ptr().cast(), data.len());
        }
    }

    /// Finalizes the MAC and returns the 16-byte value.
    pub fn finalize(mut self) -> [u8; 16] {
        let mut mac = [0u8; 16];
        unsafe {
            sys::cmacAes128ContextGetMac(&mut self.raw, mac.as_mut_ptr().cast());
        }
        mac
    }
}

/// Computes the AES-192-CMAC of `data` with `key`.
pub fn cmac_aes192(key: &[u8; 24], data: &[u8]) -> [u8; 16] {
    let mut mac = [0u8; 16];
    // SAFETY: key, data, and mac are valid for their lengths.
    unsafe {
        sys::cmacAes192CalculateMac(
            mac.as_mut_ptr().cast(),
            key.as_ptr().cast(),
            data.as_ptr().cast(),
            data.len(),
        );
    }
    mac
}

/// Incremental AES-192-CMAC generator.
pub struct CmacAes192 {
    raw: sys::Aes192CmacContext,
}

impl CmacAes192 {
    /// Creates an AES-192-CMAC context with `key`.
    pub fn new(key: &[u8; 24]) -> Self {
        let mut raw: sys::Aes192CmacContext = unsafe { mem::zeroed() };
        unsafe {
            sys::cmacAes192ContextCreate(&mut raw, key.as_ptr().cast());
        }
        Self { raw }
    }

    /// Adds `data` to the MAC.
    pub fn update(&mut self, data: &[u8]) {
        unsafe {
            sys::cmacAes192ContextUpdate(&mut self.raw, data.as_ptr().cast(), data.len());
        }
    }

    /// Finalizes the MAC and returns the 16-byte value.
    pub fn finalize(mut self) -> [u8; 16] {
        let mut mac = [0u8; 16];
        unsafe {
            sys::cmacAes192ContextGetMac(&mut self.raw, mac.as_mut_ptr().cast());
        }
        mac
    }
}

/// Computes the AES-256-CMAC of `data` with `key`.
pub fn cmac_aes256(key: &[u8; 32], data: &[u8]) -> [u8; 16] {
    let mut mac = [0u8; 16];
    // SAFETY: key, data, and mac are valid for their lengths.
    unsafe {
        sys::cmacAes256CalculateMac(
            mac.as_mut_ptr().cast(),
            key.as_ptr().cast(),
            data.as_ptr().cast(),
            data.len(),
        );
    }
    mac
}

/// Incremental AES-256-CMAC generator.
pub struct CmacAes256 {
    raw: sys::Aes256CmacContext,
}

impl CmacAes256 {
    /// Creates an AES-256-CMAC context with `key`.
    pub fn new(key: &[u8; 32]) -> Self {
        let mut raw: sys::Aes256CmacContext = unsafe { mem::zeroed() };
        unsafe {
            sys::cmacAes256ContextCreate(&mut raw, key.as_ptr().cast());
        }
        Self { raw }
    }

    /// Adds `data` to the MAC.
    pub fn update(&mut self, data: &[u8]) {
        unsafe {
            sys::cmacAes256ContextUpdate(&mut self.raw, data.as_ptr().cast(), data.len());
        }
    }

    /// Finalizes the MAC and returns the 16-byte value.
    pub fn finalize(mut self) -> [u8; 16] {
        let mut mac = [0u8; 16];
        unsafe {
            sys::cmacAes256ContextGetMac(&mut self.raw, mac.as_mut_ptr().cast());
        }
        mac
    }
}
