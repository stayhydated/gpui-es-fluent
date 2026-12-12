#!/usr/bin/env bash
set -euo pipefail

selection=${1:?Pass default, no-default, component, or manager}
dependency='default-features = false'
api='pub use gpui_es_fluent::{CurrentLanguage, I18n};

pub fn install_manager(app: &mut gpui::App, manager: gpui_es_fluent::EmbeddedI18n) {
    app.set_global(I18n::from(manager));
}

pub fn check_app<M: es_fluent::FluentMessage, L: es_fluent::FluentLabel>(
    app: &mut gpui::App,
    message: &M,
) -> (Option<String>, Option<String>) {
    let _ = gpui_es_fluent::init(app);
    let _ = gpui_es_fluent::change_locale(app, "fr".parse::<unic_langid::LanguageIdentifier>().unwrap());
    (
        gpui_es_fluent::try_localize_message(&*app, message),
        gpui_es_fluent::try_localize_label::<L>(&*app),
    )
}'
case "$selection" in
  default) dependency='default-features = true' ;;
  no-default) ;;
  manager)
    api='#[test]
fn switch_catalogs_without_a_ui() {
    use es_fluent::unic_langid::LanguageIdentifier;
    use es_fluent_manager_embedded::EmbeddedI18n;
    use gpui_es_fluent_demo::{DemoMessages, i18n};

    i18n::link();
    let manager = EmbeddedI18n::try_new().unwrap();
    for (locale, heading) in [
        ("en", "One GPUI view, two locales"),
        ("fr-FR", "Une vue GPUI, deux langues"),
        ("en", "One GPUI view, two locales"),
    ] {
        manager.select_language(locale.parse::<LanguageIdentifier>().unwrap()).unwrap();
        assert_eq!(manager.localize_message(&DemoMessages::Heading), heading);
    }
}'
    ;;
  component)
    dependency+=', features = ["component"]'
    api+='
pub fn check_component_app(app: &mut gpui::App) {
    let _ = gpui_es_fluent::init_from_component_locale(app);
    let _ = gpui_es_fluent::set_component_locale(app, "fr");
    let _ = gpui_es_fluent::component_language();
    let _ = gpui_es_fluent::sync_component_locale(&*app);
}'
    ;;
  *) printf 'Unknown feature selection: %s\n' "$selection" >&2; exit 2 ;;
esac

cd "$(dirname "${BASH_SOURCE[0]}")/.."
repo_dir=$(pwd)
consumer=$(mktemp -d)
trap 'rm -rf "$consumer"' EXIT
mkdir "$consumer/src"
cat > "$consumer/Cargo.toml" <<EOF
[package]
name = "fluent-feature-consumer"
version = "0.0.0"
edition = "2024"
publish = false

[workspace]

[dependencies]
es-fluent = "=0.22.0"
EOF
if [[ $selection == manager ]]; then
  cat >> "$consumer/Cargo.toml" <<EOF
es-fluent-manager-embedded = "=0.22.0"
gpui-es-fluent-demo = { path = "$repo_dir/examples/gpui-demo" }
EOF
else
  cat >> "$consumer/Cargo.toml" <<EOF
gpui = { package = "gpui-pre", version = "=0.3.15", default-features = false }
gpui-es-fluent = { path = "$repo_dir", $dependency }
unic-langid = "0.9.6"
EOF
fi
printf '%s\n' "$api" > "$consumer/src/lib.rs"

# Seed resolution with the workspace lock, then admit the new consumer root.
# No workspace siblings or dev-dependencies can unify features here.
cp Cargo.lock "$consumer/Cargo.lock"
# Avoid fetching dependencies for unrelated platforms on a native check.
cargo metadata --manifest-path "$consumer/Cargo.toml" --format-version 1 \
  --filter-platform "$(rustc --print host-tuple)" > /dev/null

# A successful compile alone cannot detect an accidental UI dependency.
dependencies=$(cargo tree --manifest-path "$consumer/Cargo.toml" --locked \
  --edges normal,build --prefix none --format '{p}' | awk '{print $1}' | sort -u)
cargo_command='check'
if [[ $selection == manager ]]; then
  if grep -vx 'gpui-es-fluent-demo' <<< "$dependencies" | grep -E '^(gpui|dioxus)(-|$)'; then
    printf 'Unexpected UI dependency in the manager consumer\n' >&2
    exit 1
  fi
  cargo_command='test'
elif [[ $selection != component ]] && grep -qx 'gpui-component' <<< "$dependencies"; then
  printf 'Unexpected gpui-component dependency in the %s consumer\n' "$selection" >&2
  exit 1
fi

cargo "$cargo_command" --manifest-path "$consumer/Cargo.toml" --lib --locked \
  --target-dir "${CARGO_TARGET_DIR:-$repo_dir/target/feature-consumers}"
