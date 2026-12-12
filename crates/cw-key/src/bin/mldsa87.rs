//! The release's ML-DSA-87 signing (223 2C), run by tools/updater_sign.sh:
//!   mldsa87 generate <private key file> <public key file>   a new key pair, base64 text; refuses existing files
//!   mldsa87 sign <version> <platform> <floor> <installer>   `<installer>.mldsa87` beside it, by the private key
//!                                                           in CARDWAVE_MLDSA87_KEY, over `cw_key::sign::message`:
//!                                                           the bytes for this version, feed entry and floor
//! The key pair is made once (the private half kept as the public repo's secret CARDWAVE_MLDSA87_KEY, the public
//! half in desktop/src/update_key.txt); a build without the secret signs with a throwaway pair made by `generate`.
//! Trap: no key text is ever printed.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;

use anyhow::{Context, bail};

/// Writes `text` to a new file at `path`; one there already is refused, so no key is overwritten.
fn write_new(path: &Path, text: &str) -> anyhow::Result<()> {
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .with_context(|| format!("{} could not be made (is one there?)", path.display()))?;
    file.write_all(text.as_bytes())
        .with_context(|| format!("{} could not be written", path.display()))
}

/// Whether `field` (a version, a platform entry or a floor) is one the app can match: not empty, and without a
/// space or control character, such as the `\r` Windows' Python ends a line with, which the feed's JSON has not.
fn whole(field: &str) -> bool {
    !field.is_empty() && !field.chars().any(|c| c.is_whitespace() || c.is_control())
}

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.split_first() {
        Some((command, rest)) if command == "generate" && rest.len() == 2 => {
            if let Some(there) = rest.iter().find(|path| Path::new(path).exists()) {
                bail!("{there} is there already; no key written");
            }
            let (private, public) = cw_key::sign::generate()?;
            write_new(Path::new(&rest[0]), &private)?;
            write_new(Path::new(&rest[1]), &public)?;
            println!("an ML-DSA-87 key pair written");
        }
        Some((command, rest)) if command == "sign" && rest.len() == 4 => {
            let [version, platform, floor, installer] = rest else {
                unreachable!("four arguments")
            };
            if ![version, platform, floor].iter().all(|field| whole(field)) {
                bail!(
                    "a version, a platform and a floor are needed, each without spaces or line ends"
                );
            }
            let key = std::env::var("CARDWAVE_MLDSA87_KEY").unwrap_or_default();
            if key.trim().is_empty() {
                bail!("CARDWAVE_MLDSA87_KEY holds no key");
            }
            let bytes = std::fs::read(installer)
                .with_context(|| format!("{installer} could not be read"))?;
            let message = cw_key::sign::message(version, platform, floor, &bytes);
            let signature = cw_key::sign::sign(&key, &message)?;
            std::fs::write(format!("{installer}.mldsa87"), signature)
                .with_context(|| format!("{installer}.mldsa87 could not be written"))?;
        }
        _ => bail!(
            "usage: mldsa87 generate <private key file> <public key file> | mldsa87 sign <version> <platform> <floor> <installer>"
        ),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::whole;

    #[test]
    fn a_field_with_a_line_end_or_space_is_refused() {
        assert!(whole("0.4.2") && whole("windows-x86_64"));
        assert!(!whole("0.4.2\r"), "Windows' line end");
        assert!(!whole("windows-x86_64 "), "a space");
        assert!(!whole(""), "empty");
    }
}
