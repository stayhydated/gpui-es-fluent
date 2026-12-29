#[cfg(target_family = "wasm")]
use std::{borrow::Cow, cell::RefCell};

use gpui_es_fluent::I18n;
use gpui_es_fluent_demo::DemoMessages;
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::component::{ActiveTheme as _, Root, button::Button};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Window, WindowOptions, div};
#[cfg(not(target_family = "wasm"))]
use gpui_kit::{Bounds, WindowBounds, px, size};
#[cfg(target_family = "wasm")]
use wasm_bindgen::prelude::*;

const DEMO_MARKER: &str = "gpui-es-fluent-demo";
#[cfg(not(target_family = "wasm"))]
fn main() {
    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets::new(""))
        .run(|cx| launch(cx).detach_and_log_err(cx));
}

#[cfg(target_family = "wasm")]
thread_local! {
    static APPLICATION: RefCell<Option<gpui_kit::ApplicationHandle>> = const { RefCell::new(None) };
}

#[cfg(target_family = "wasm")]
#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    console_error_panic_hook::set_once();
    gpui_kit::platform::web_init();
    let app =
        gpui_kit::platform::single_threaded_web().with_assets(gpui_kit::assets::Assets::new(""));
    APPLICATION.with(|application| {
        *application.borrow_mut() = Some(app.run_embedded(|cx| launch(cx).detach_and_log_err(cx)));
    });
    Ok(())
}

#[cfg(target_family = "wasm")]
fn main() {}

fn launch(cx: &mut App) -> gpui_kit::Task<gpui_kit::Result<gpui_kit::WindowHandle<Root>>> {
    gpui_kit::init(cx);

    #[cfg(target_family = "wasm")]
    cx.text_system()
        .add_fonts(vec![Cow::Borrowed(ttf_inter::REGULAR)])
        .expect("the GPUI demo font should load");

    apply_oled_theme(cx);
    gpui_es_fluent_demo::i18n::link();
    gpui_es_fluent::set_component_locale(cx, "en")
        .expect("the English demo locale should initialize");

    #[cfg(not(target_family = "wasm"))]
    let options = {
        let bounds = Bounds::centered(None, size(px(720.), px(500.)), cx);
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default()
        }
    };
    #[cfg(target_family = "wasm")]
    let options = WindowOptions::default();

    let window = cx.open_window(options, |window, cx| {
        let view = cx.new(|cx| LocaleDemo {
            _locale_subscription: cx.observe_global::<I18n>(|_, cx| cx.notify()),
        });
        cx.new(|cx| Root::new(view, window, cx).bg(cx.theme().background))
    });
    cx.spawn(async move |cx| {
        let result = window.await;
        if result.is_ok() {
            cx.update(|cx| cx.activate(true));
        }
        result
    })
}

fn apply_oled_theme(cx: &mut App) {
    let black = gpui_kit::rgb(0x000000).into();
    let white = gpui_kit::rgb(0xffffff).into();
    let button_hover = gpui_kit::rgb(0xe5e5e5).into();
    let button_active = gpui_kit::rgb(0xcccccc).into();
    {
        let theme = Theme::global_mut(cx);

        theme.mode = ThemeMode::Dark;
        theme.background = black;
        theme.foreground = white;
        theme.muted = black;
        theme.muted_foreground = white;
        theme.border = white;
        theme.input = black;
        theme.button = white;
        theme.button_foreground = black;
        theme.button_hover = button_hover;
        theme.button_active = button_active;
        theme.tokens.button = white.into();
        theme.tokens.button_foreground = black.into();
        theme.tokens.button_hover = button_hover.into();
        theme.tokens.button_active = button_active.into();

        #[cfg(target_family = "wasm")]
        {
            theme.font_family = "Inter".into();
        }
    }
    Theme::sync_base(cx);
}

struct LocaleDemo {
    _locale_subscription: gpui_kit::Subscription,
}

impl Render for LocaleDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let heading = gpui_es_fluent::localize_message(cx, &DemoMessages::Heading);
        let body = gpui_es_fluent::localize_message(cx, &DemoMessages::Body);
        // The embedded locale can change independently of GPUI Kit. Read the
        // button's label and destination from the same catalog.
        let button = gpui_es_fluent::localize_message(cx, &DemoMessages::ChangeLocale);
        let target = gpui_es_fluent::localize_message(cx, &DemoMessages::ChangeLocaleTarget);

        div()
            .id("gpui-es-fluent-demo")
            .flex()
            .flex_col()
            .size_full()
            .items_center()
            .justify_center()
            .gap_5()
            .p_6()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .child(div().text_xs().child(DEMO_MARKER))
            .child(
                div()
                    .text_3xl()
                    .font_weight(gpui_kit::FontWeight::BOLD)
                    .child(heading),
            )
            .child(div().max_w(gpui_kit::rems(35.)).text_center().child(body))
            .child(
                Button::new("change-locale")
                    .label(button)
                    .on_click(move |_, _, cx| {
                        gpui_es_fluent::set_component_locale(cx, &target)
                            .expect("the selected demo locale should initialize");
                    }),
            )
    }
}

#[cfg(all(test, feature = "ui-tests", not(target_family = "wasm")))]
#[gpui_kit::test]
async fn locale_button_switches_the_demo_and_component_locale(cx: &mut gpui_kit::TestAppContext) {
    use es_fluent::unic_langid::LanguageIdentifier;
    use gpui_kit::test::TestWindowExt as _;

    let window = cx
        .update(launch)
        .await
        .expect("the demo window should open");
    cx.update_window(window.into(), |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(
            window.find("change-locale").label(),
            Some("Lire en français")
        );

        for (locale, heading, button) in [
            ("fr-FR", "Une vue GPUI, deux langues", "Read in English"),
            ("en", "One GPUI view, two locales", "Lire en français"),
        ] {
            window.click("change-locale", cx);
            assert_eq!(&*gpui_kit::component::locale(), locale);
            assert_eq!(
                gpui_es_fluent::localize_message(&*cx, &DemoMessages::Heading),
                heading
            );
            assert_eq!(window.find("change-locale").label(), Some(button));
        }
    })
    .unwrap();

    // Each path starts in English. Only set_component_locale also switches GPUI Kit.
    let mut check_external_switch = |switch: fn(&mut App)| {
        cx.update(|cx| gpui_es_fluent::set_component_locale(cx, "en").unwrap());
        cx.update(switch);
        cx.update_window(window.into(), |_, window, cx| {
            // Observe the refreshed label without forcing a frame.
            assert_eq!(
                window.find("change-locale").label(),
                Some("Read in English")
            );

            window.click("change-locale", cx);
            assert_eq!(&*gpui_kit::component::locale(), "en");
            assert_eq!(
                gpui_es_fluent::localize_message(cx, &DemoMessages::Heading),
                "One GPUI view, two locales"
            );
            assert_eq!(
                window.find("change-locale").label(),
                Some("Lire en français")
            );
        })
        .unwrap();
    };
    check_external_switch(|cx| {
        gpui_es_fluent::set_component_locale(cx, "fr-FR").unwrap();
    });
    check_external_switch(|cx| {
        let french = "fr-FR".parse::<LanguageIdentifier>().unwrap();
        gpui_es_fluent::change_locale(cx, french).unwrap();
    });
    check_external_switch(|cx| {
        let french = "fr-FR".parse::<LanguageIdentifier>().unwrap();
        gpui_es_fluent::replace_with_language(cx, french).unwrap();
    });
}
