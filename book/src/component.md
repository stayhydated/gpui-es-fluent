# GPUI Kit component integration

To keep the GPUI Kit component locale and the embedded `I18n` global aligned,
start with the dependencies in [Getting started](getting_started.md).
From the application directory, enable `component` on the existing
`gpui-es-fluent` dependency.

```sh
cargo add gpui-es-fluent --features component
```

Use the published `gpui-kit` facade so the application and `gpui-es-fluent`
share one component locale and one GPUI crate identity.
The 0.4 release line requires GPUI Kit 0.9. The 0.3 line requires GPUI Kit 0.8.

Initialize GPUI Kit first during application setup, set its startup
locale, and install `I18n` before opening windows:

```rust,ignore
gpui_kit::init(cx);
gpui_kit::component::set_locale("en");
gpui_es_fluent::init_from_component_locale(cx)?;
```

Use a startup locale supported by the application's embedded resources, such as
`en` from [Getting started](getting_started.md).

`init_from_component_locale` validates the component locale and preserves an
existing `I18n` global without resynchronizing it. When a global may already
exist, use `sync_component_locale` to apply the component locale.

To change both systems at runtime, use `set_component_locale` and notify the
owning entity:

```rust,ignore
let language = gpui_es_fluent::set_component_locale(cx, "fr-FR")?;
cx.notify();
```

The returned `LanguageIdentifier` is the canonical parsed locale. A successful
call replaces `I18n`, updates the component locale, and makes subsequent
lookups use the selected language. Views that
[observe `I18n`](locales.md#change-the-runtime-locale) receive this update
without a separate `cx.notify()` in the handler.

These helpers use the best-effort module
selection described in [Selecting locales](locales.md#require-every-application-module).

## Synchronize an external change

When another part of the application changes the component locale, apply it to
an installed embedded manager:

```rust,ignore
gpui_kit::component::set_locale("fr-FR");
let language = gpui_es_fluent::sync_component_locale(cx)?;
cx.notify();
```

`sync_component_locale` updates the manager through a shared context, so it
does not notify `I18n` observers. Refresh the affected views after it succeeds.
When `I18n` is absent, it validates and returns the component language without
installing a global. Use `init_from_component_locale` to install one.

Use `component_language()` when code only needs to read and validate the
component locale.

## Handle synchronization failures

The helpers return `ComponentLocaleError` with distinct cases:

- `InvalidLocale` for a string that is not a Unicode language identifier,
- `Initialization` when a manager cannot initialize the selected language, and
- `Selection` when an installed manager rejects a locale during synchronization.

`set_component_locale` validates the string and initializes the replacement
manager before changing either system. If either step fails, the component
locale and any existing `I18n` global remain unchanged.
