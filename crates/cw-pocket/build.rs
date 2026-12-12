//! Cardwave's in place of Kyutai's `rust/build.rs`: embeds the configs of `kyutai/pocket_tts/config` as
//! `CONFIGS` in `embedded.rs`, which Kyutai's `config.rs` includes (all of them: Kyutai's own tests read
//! several); not the web page, which only Kyutai's server shows.

use std::path::PathBuf;

fn main() {
    let dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap())
        .join("kyutai/pocket_tts/config");
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut configs: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| {
            panic!(
                "cannot list {} (git submodule update --init): {e}",
                dir.display()
            )
        })
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "yaml"))
        .collect();
    configs.sort();
    let mut out = String::from("pub const CONFIGS: &[(&str, &str)] = &[\n");
    for path in configs {
        let name = path.file_stem().unwrap().to_string_lossy().into_owned();
        out.push_str(&format!(
            "    ({name:?}, include_str!({:?})),\n",
            path.display().to_string()
        ));
    }
    out.push_str("];\n");
    let target = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("embedded.rs");
    std::fs::write(target, out).unwrap();
}
