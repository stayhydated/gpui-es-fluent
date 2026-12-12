use stayhydated_xtask::preview::StaticSitePreviewConfig;

pub fn run() -> anyhow::Result<()> {
    let workspace_root = super::workspace_root()?;
    stayhydated_xtask::preview::serve(
        &StaticSitePreviewConfig::builder()
            .workspace_root(&workspace_root)
            .dist_dir("web/dist")
            .base_path("gpui-es-fluent")
            .build_hint("Run `just web-build` first.")
            .build(),
    )
}
