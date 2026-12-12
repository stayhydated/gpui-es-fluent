# Selecting locales

Select the initial language during startup, then change the installed manager
and notify the affected entity when the user chooses another locale.

## Select the startup locale

```rust,ignore
let initial = "en".parse::<unic_langid::LanguageIdentifier>()?;
gpui_es_fluent::init_with_language(cx, initial)?;
```

`init_with_language` preserves an existing global. Use
`replace_with_language` when the application must create a fresh manager even
if one has already been installed:

```rust,ignore
let restored = "fr-FR".parse::<unic_langid::LanguageIdentifier>()?;
gpui_es_fluent::replace_with_language(cx, restored)?;
```

To change the language on an existing manager without replacing the global,
use `change_locale` as described below.

Both helpers return an initialization error when module discovery fails, when
no discovered application module supports the requested language, or when its
resources cannot form a usable Fluent bundle.
If `replace_with_language` fails, an existing global and its translations remain
unchanged.

## Require every application module

The facade's language-selection helpers use `EmbeddedI18n`'s best-effort
policy: at least one discovered application module must accept the locale.
Modules that report `LanguageNotSupported` are skipped, so their resources are
unavailable after the switch. Other errors, such as an unusable Fluent bundle,
fail the switch and preserve the previous resources.

When every discovered module must support the locale, install the global
without a language and select through the underlying manager's strict API:

```rust,ignore
let initial = "en".parse::<unic_langid::LanguageIdentifier>()?;
gpui_es_fluent::init(cx)?;
cx.global::<gpui_es_fluent::I18n>()
    .manager()
    .select_language_strict(initial)?;
```

At runtime, call `select_language_strict` through the same manager before
notifying the entity. A failed strict switch leaves the previously active
manager resources unchanged.

## Change the runtime locale

`change_locale` selects a language on the installed manager. It panics when the
global is missing and returns a localization error when no application module
supports the language or a module reports another selection failure:

```rust,ignore
let french = "fr-FR".parse::<unic_langid::LanguageIdentifier>()?;
gpui_es_fluent::change_locale(cx, french)?;
cx.notify();
```

GPUI globals do not automatically rerender entities. Call `cx.notify()` on the
owning `gpui_kit::Context<T>` after a successful change, as shown above.

## Track a typed language choice

Use `es-fluent-lang` and `strum` to generate an enum from the application's
locale directories. The enum meets the `CurrentLanguage<L>` bounds.

```toml
[dependencies]
es-fluent-lang = "0.21"
strum = { version = "0.28.0", features = ["derive"] }
```

The built-in language names in `es-fluent-lang` 0.21 register with the 0.21
manager. The 0.22 embedded manager cannot find them, so
`try_localize_message` returns `None` for those names. Use `custom` to look up
language names in the application's own Fluent catalogs.

```rust,ignore
use es_fluent_lang::es_fluent_language;
use strum::EnumIter;

#[es_fluent_language(custom)]
#[derive(EnumIter)]
pub enum Languages {}
```

Use each language's exact locale tag as a message ID in every catalog.
For a package named `language-picker`, add these entries to
`assets/i18n/en/language-picker.ftl`.

```ftl
en = English
fr-FR = French (France)
```

In `assets/i18n/fr-FR/language-picker.ftl`, translate both names into French.

```ftl
en = anglais
fr-FR = français (France)
```

At startup, install both globals with the same initial language. `Languages`
implements `FluentMessage`, so render a choice with `localize_message`.

```rust,ignore
let initial = Languages::default();
gpui_es_fluent::init_with_language(cx, initial)?;
cx.set_global(gpui_es_fluent::CurrentLanguage(initial));

let label = gpui_es_fluent::localize_message(&*cx, &Languages::FrFr);
```

With `en` as the fallback language, this lookup returns “French (France)”.
After switching to `fr-FR`, the same lookup returns “français (France)”.

`CurrentLanguage` is application-managed state. Locale helpers do not update it,
so keep both globals synchronized in the locale-selection handler:

```rust,ignore
let selected = Languages::FrFr;
let language: unic_langid::LanguageIdentifier = selected.into();

gpui_es_fluent::change_locale(cx, language)?;
cx.set_global(gpui_es_fluent::CurrentLanguage(selected));
cx.notify();
```

The `Language` trait captures the bounds implemented by generated language
enums. The active embedded manager remains the source used by localization
lookups.
