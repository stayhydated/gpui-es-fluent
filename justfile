set windows-shell := ["pwsh.exe", "-NoLogo", "-Command"]

default:
    @just --list

fmt:
    cargo sort-derives
    cargo fmt
    taplo fmt
    rumdl fmt .

# Run with the versioned CI quality tools installed and Docker available.
quality:
    taplo fmt --check
    rumdl check .
    typos
    cargo sort-derives --check
    # The image's guest user cannot read private Linux checkouts.
    docker run --rm {{ if os() == "linux" { '--user "$(id -u):$(id -g)"' } else { '' } }} \
        -v "{{justfile_directory()}}:/repo:ro" -w /repo rhysd/actionlint:1.7.12
    git ls-files -z '*.sh' '*.bash' | xargs -0 --no-run-if-empty shellcheck

clippy:
    cargo clippy --workspace --all-targets --all-features --locked -- -D warnings

check:
    cargo check --workspace --all-targets --all-features --locked

test:
    cargo test --workspace --all-features --locked

# Check isolated GPUI and manager consumers.
features:
    bash scripts/check-features.sh default
    bash scripts/check-features.sh no-default
    bash scripts/check-features.sh component
    bash scripts/check-features.sh manager

cov:
    cargo llvm-cov --workspace --all-features --all-targets --locked \
        --exclude gpui-es-fluent-demo \
        --exclude xtask \
        --exclude web

test-publish:
    cargo publish --workspace --dry-run --locked --allow-dirty

book:
    mdbook serve book

gpui-demo-build:
    cargo xtask build gpui-demo

web-build: gpui-demo-build
    cargo xtask build book
    cargo xtask build llms-txt
    cargo xtask build web

web: web-build
    dx serve --package web

web-preview: web-build
    cargo xtask preview web
