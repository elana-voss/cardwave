//! Cardwave's in place of Kyutai's `download.rs`, which fetches `hf://` and `https://` paths: here every
//! path is a local file that cw-modelfiles downloaded and checked, so anything else is an error and the
//! app holds no second downloader.

use anyhow::{Result, bail};
use std::path::PathBuf;

pub fn download_if_necessary(file_path: &str) -> Result<PathBuf> {
    if file_path.contains("://") {
        bail!("{file_path} is not a local file")
    }
    Ok(PathBuf::from(file_path))
}
