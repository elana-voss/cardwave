//! AES-256-GCM, the cipher that seals a key by another (cw-accounts' password
//! seal): the one place naming `aws-lc-rs` (223 2B; 2C's ML-DSA-87 joins it).
//!
//! A seal draws its 96-bit nonce from [`crate::random`] and answers it beside
//! the sealed bytes, which end in GCM's 16-byte tag. Trap: a nonce is never
//! used twice with one key; a random one is safe for the few seals a key makes.

use aws_lc_rs::aead::{AES_256_GCM, Aad, LessSafeKey, NONCE_LEN, Nonce, UnboundKey};
use cw_core::{Code, Fail};

/// The nonce's length in bytes.
pub const NONCE: usize = NONCE_LEN;

fn cipher(key: &[u8; 32]) -> anyhow::Result<LessSafeKey> {
    UnboundKey::new(&AES_256_GCM, key)
        .map(LessSafeKey::new)
        .map_err(|_| anyhow::anyhow!(Fail::said(Code::Internal, "AES-256-GCM refused its key")))
}

/// Seals `plain` by `key`: the nonce drawn for it and the sealed bytes with their tag.
pub fn seal(key: &[u8; 32], plain: &[u8]) -> anyhow::Result<([u8; NONCE], Vec<u8>)> {
    let mut nonce = [0u8; NONCE];
    crate::random(&mut nonce)?;
    let mut sealed = plain.to_vec();
    cipher(key)?
        .seal_in_place_append_tag(
            Nonce::assume_unique_for_key(nonce),
            Aad::empty(),
            &mut sealed,
        )
        .map_err(|_| anyhow::anyhow!(Fail::said(Code::Internal, "the key could not be sealed")))?;
    Ok((nonce, sealed))
}

/// What `sealed` holds, if `key` and `nonce` are those it was sealed with and
/// nothing in it changed; else `None`.
pub fn open(key: &[u8; 32], nonce: [u8; NONCE], sealed: &[u8]) -> anyhow::Result<Option<Vec<u8>>> {
    let mut bytes = sealed.to_vec();
    let opened = cipher(key)?
        .open_in_place(
            Nonce::assume_unique_for_key(nonce),
            Aad::empty(),
            &mut bytes,
        )
        .map(|plain| plain.to_vec());
    Ok(opened.ok())
}
