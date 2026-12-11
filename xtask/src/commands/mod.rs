pub mod build_book;
pub mod build_gpui_demo;
pub mod build_llms_txt;
pub mod build_web;
pub mod preview_web;

// The caller may be in another workspace when using cargo run --manifest-path.
fn workspace_root() -> anyhow::Result<std::path::PathBuf> {
    let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    stayhydated_xtask::workspace_root_from_xtask_manifest_dir(manifest_dir)
}
