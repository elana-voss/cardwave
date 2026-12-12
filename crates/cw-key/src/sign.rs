//! ML-DSA-87, the post-quantum signature over each release's installer beside the updater's minisign one (223
//! 2C): a key pair made once (`generate`), the release workflow signing with its private half (`sign`, through
//! the tool `src/bin/mldsa87.rs`), the app checking with its public half before it installs (`verify`, in
//! desktop/src/update.rs). aws-lc-rs's stable `signature` API, wrapped here as cw-key is its one crate.
//!
//! Every key and signature is base64 text: the private key PKCS#8, the public key raw (2,592 bytes), a
//! signature raw (4,627 bytes). What is signed is `message`: the release's version, the feed's platform entry
//! and `floor` together with the installer's bytes, so a release's installer is no other version's or platform's.

use aws_lc_rs::signature::{
    KeyPair, ML_DSA_87, ML_DSA_87_SIGNING, PqdsaKeyPair, UnparsedPublicKey,
};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;

/// What the release signs and the app checks: the installer's bytes for `version` under the feed's platform entry
/// `platform` with the feed's `floor`. A fixed prefix, then each field as its byte length (8 bytes, big-endian)
/// and its bytes, then the installer's bytes to the end: no two different inputs give the same message.
pub fn message(version: &str, platform: &str, floor: &str, installer: &[u8]) -> Vec<u8> {
    const PREFIX: &[u8] = b"cardwave update ML-DSA-87 v1\0";
    let fields = [version, platform, floor];
    let length = fields.iter().map(|field| 8 + field.len()).sum::<usize>();
    let mut message = Vec::with_capacity(PREFIX.len() + length + installer.len());
    message.extend_from_slice(PREFIX);
    for field in fields {
        message.extend_from_slice(&(field.len() as u64).to_be_bytes());
        message.extend_from_slice(field.as_bytes());
    }
    message.extend_from_slice(installer);
    message
}

/// A new key pair: the private key and the public key, each as base64 text.
pub fn generate() -> anyhow::Result<(String, String)> {
    let pair = PqdsaKeyPair::generate(&ML_DSA_87_SIGNING)
        .map_err(|_| anyhow::anyhow!("ML-DSA-87 made no key pair"))?;
    let private = pair
        .to_pkcs8v1()
        .map_err(|_| anyhow::anyhow!("the ML-DSA-87 private key could not be written"))?;
    Ok((
        STANDARD.encode(private.as_ref()),
        STANDARD.encode(pair.public_key().as_ref()),
    ))
}

/// The signature over `message` by `private` (base64 PKCS#8, as `generate` writes it), as base64 text.
pub fn sign(private: &str, message: &[u8]) -> anyhow::Result<String> {
    let der = STANDARD
        .decode(private.trim())
        .map_err(|_| anyhow::anyhow!("the ML-DSA-87 private key is no base64"))?;
    let pair = PqdsaKeyPair::from_pkcs8(&ML_DSA_87_SIGNING, &der)
        .map_err(|_| anyhow::anyhow!("the text is no ML-DSA-87 private key"))?;
    let mut signature = vec![0u8; ML_DSA_87_SIGNING.signature_len()];
    let len = pair
        .sign(message, &mut signature)
        .map_err(|_| anyhow::anyhow!("ML-DSA-87 could not sign"))?;
    signature.truncate(len);
    Ok(STANDARD.encode(signature))
}

/// Whether `signature` (base64) is `public`'s (base64, raw) over exactly `message`. Text that is no base64, a
/// key of another length or a signature of another key or message: false.
pub fn verify(public: &str, message: &[u8], signature: &str) -> bool {
    let (Ok(public), Ok(signature)) = (
        STANDARD.decode(public.trim()),
        STANDARD.decode(signature.trim()),
    ) else {
        return false;
    };
    UnparsedPublicKey::new(&ML_DSA_87, &public)
        .verify(message, &signature)
        .is_ok()
}

#[cfg(test)]
mod tests {
    use super::{generate, message, sign, verify};

    #[test]
    fn fields_moved_between_one_another_or_into_the_bytes_give_another_message() {
        let signed = message("0.6.0", "windows-x86_64", "0.5.0", b"installer");
        assert_ne!(
            signed,
            message("0.6.0w", "indows-x86_64", "0.5.0", b"installer")
        );
        assert_ne!(
            signed,
            message("0.6.0", "windows-x86_64", "", b"0.5.0installer")
        );
        assert_ne!(
            signed,
            message("0.6.0", "windows-x86_64", "0.5.0i", b"nstaller")
        );
    }

    #[test]
    fn only_the_signature_of_this_key_over_these_bytes_verifies() {
        let (private, public) = generate().unwrap();
        let (_, foreign) = generate().unwrap();
        let signature = sign(&private, b"installer").unwrap();
        assert!(verify(&public, b"installer", &signature), "a good one");
        assert!(!verify(&foreign, b"installer", &signature), "another key");
        assert!(!verify(&public, b"installeR", &signature), "other bytes");
        assert!(!verify(&public, b"installer", ""), "none");
        assert!(!verify(&public, b"installer", "not base64!"), "no base64");
        assert!(!verify("", b"installer", &signature), "no key");
    }

    #[test]
    fn a_text_that_is_no_private_key_signs_nothing() {
        assert!(sign("", b"installer").is_err());
        let (_, public) = generate().unwrap();
        assert!(sign(&public, b"installer").is_err(), "a public key");
    }
}
