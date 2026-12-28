# gpui-es-fluent

[![CI][ci-badge]][ci]
[![Codecov][codecov-badge]][codecov]
[![Book][book-badge]][book]
[![crates.io: gpui-es-fluent][crate-badge]][crate]

`gpui-es-fluent` gives Rust developers adding localization to GPUI applications
an embedded `es-fluent` manager in GPUI global state, so every view can localize
typed messages and labels through its app context.

The current source tree requires Rust 1.101.0 or newer, GPUI Kit 1.0.0, and
es-fluent 0.24.0. When upgrading, update message libraries, embedded
managers, build scripts, and the `es-fluent-cli` checker together. The 0.22
checker can miss translations for messages derived with 0.23.
Use an `App` from the same GPUI release family as this library.
The 0.4 release line uses GPUI Kit 0.9; the 0.3 line uses GPUI Kit 0.8.
Message-owning packages provide their locale configuration, fallback assets,
build-script tracking, and embedded module registration.

## Overview

- `I18n` wraps `es-fluent-manager-embedded` and implements `gpui_kit::Global`.
- Typed message and label helpers work with any context borrowing `gpui_kit::App`.
  Their `try_*` counterparts return `None` when the global or translation is absent.
- `init_with_language` preserves an installed global. Use `change_locale` to
  update it or `replace_with_language` to install a new one. Both notify
  `I18n` observers on success, even when reselecting the active locale.
  Refresh the view with `cx.notify()` in its observer. Unconditionally
  selecting a locale there can trigger a notification loop.

## Features

No optional features are enabled by default. Both the default and
`default-features = false` builds include GPUI globals and app helpers.

| Feature | Default | Purpose |
| --- | --- | --- |
| `component` | No | Enables GPUI Kit component support and helpers that synchronize component and localization locales; activates the optional `thiserror` dependency. |

`set_component_locale` validates and initializes the replacement manager before
changing either locale state. See the [public API][api] for the component and
embedded-manager helpers.

## Use a manager without GPUI

For a message library or command-line tool, depend directly on `es-fluent` and
`es-fluent-manager-embedded` (both `=0.24.0`). Keep the catalog registration
with the messages. The [demo library][demo] follows this pattern, with the UI
dependencies confined to examples and tests.

Only the GPUI host needs `gpui-es-fluent`. It can install a manager prepared
by the library and keep its selected language:

```rust
use es_fluent_manager_embedded::EmbeddedI18n;
use gpui_es_fluent::I18n;
use gpui_kit::App;

fn install(cx: &mut App, manager: EmbeddedI18n) {
    cx.set_global(I18n::from(manager));
}
```

This replaces any existing global. Clones of the same manager share locale
changes. Installing it does not update the GPUI Kit component locale.

## Example

The host supplies a GPUI `App`, a supported `LanguageIdentifier`, and an
`es-fluent` message whose owning library registered its embedded assets. Call
this during startup before a global has been installed:

```rust,no_run
use es_fluent::FluentMessage;
use gpui_es_fluent::{EmbeddedInitError, init_with_language, localize_message};
use gpui_kit::App;
use unic_langid::LanguageIdentifier;

fn translated_text(
    cx: &mut App,
    language: LanguageIdentifier,
    message: &impl FluentMessage,
) -> Result<String, EmbeddedInitError> {
    init_with_language(cx, language)?;
    Ok(localize_message(&*cx, message))
}
```

The result is the message rendered in the selected locale. The [maintained
GPUI demo][demo] provides complete registration, typed messages, and a view
that observes `I18n`. With `component` enabled, it uses `set_component_locale`
to keep GPUI Kit's locale aligned.
Its English heading is “One GPUI view, two locales”.

[ci-badge]: https://github.com/stayhydated/gpui-es-fluent/actions/workflows/ci.yml/badge.svg?branch=master
[ci]: https://github.com/stayhydated/gpui-es-fluent/actions/workflows/ci.yml
[codecov-badge]: https://codecov.io/gh/stayhydated/gpui-es-fluent/branch/master/graph/badge.svg
[codecov]: https://codecov.io/gh/stayhydated/gpui-es-fluent
[book-badge]: https://img.shields.io/badge/Book-mdBook-blue
[book]: https://stayhydated.github.io/gpui-es-fluent/book/
[crate-badge]: https://img.shields.io/crates/v/gpui-es-fluent.svg?label=gpui-es-fluent
[crate]: https://crates.io/crates/gpui-es-fluent
[api]: https://docs.rs/gpui-es-fluent/latest/gpui_es_fluent/
[demo]: https://github.com/stayhydated/gpui-es-fluent/tree/master/examples/gpui-demo
