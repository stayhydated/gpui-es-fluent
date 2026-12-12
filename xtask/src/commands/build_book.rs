pub fn run() -> anyhow::Result<()> {
    let workspace_root = super::workspace_root()?;
    stayhydated_xtask::book::build_workspace_book(&workspace_root)
}
