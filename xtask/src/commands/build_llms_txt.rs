const BASE_URL: &str = "https://stayhydated.github.io/gpui-es-fluent";

pub fn run() -> anyhow::Result<()> {
    let workspace_root = super::workspace_root()?;
    stayhydated_xtask::llms::build_workspace_llms(&workspace_root, BASE_URL, None)
}
