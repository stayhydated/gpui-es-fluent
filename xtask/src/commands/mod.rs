use std::path::{Path, PathBuf};

pub mod build_book;
pub mod build_gpui_demo;
pub mod build_llms_txt;
pub mod build_web;
pub mod preview_web;

fn workspace_root() -> anyhow::Result<PathBuf> {
    // With --manifest-path the caller may be elsewhere, and a shared target directory
    // can reuse another checkout's binary. Prefer the manifest Cargo selected for this run.
    let manifest_dir =
        std::env::var_os("CARGO_MANIFEST_DIR").unwrap_or_else(|| env!("CARGO_MANIFEST_DIR").into());
    stayhydated_xtask::workspace_root_from_xtask_manifest_dir(Path::new(&manifest_dir))
}
