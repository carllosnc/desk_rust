#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod actions;
mod assets;
mod keybindings;
mod theme;

use desk_core::AppState;
use desk_shared::{AppSettings, SettingsStore, Strings};
use gpui::{
    App, AppContext, Application, Bounds, Context, FocusHandle, Focusable, InteractiveElement,
    IntoElement, ParentElement, Render, StatefulInteractiveElement, Styled, TitlebarOptions,
    Window, WindowBounds, WindowOptions, div, img, px, size,
};
use tracing::{error, warn};
use tracing_subscriber::EnvFilter;

use crate::actions::{Decrement, Increment, QuitApp, ResetCounter, ToggleLanguage};
use crate::assets::{
    DeskAssets, ICON_GLOBE, ICON_MINUS, ICON_PLUS, ICON_ROTATE_CCW, ICON_SPARKLES, IMG_ICON,
    MONO_FONT_FAMILY, UI_FONT_FAMILY, icon,
};

struct DeskApp {
    state: AppState,
    settings_store: SettingsStore,
    settings: AppSettings,
    focus_handle: FocusHandle,
}

impl DeskApp {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let settings_store = SettingsStore::default_location();
        let settings = settings_store.load();
        let state = AppState {
            language: settings.language,
            ..Default::default()
        };

        let focus_handle = cx.focus_handle();
        focus_handle.focus(window);

        Self {
            state,
            settings_store,
            settings,
            focus_handle,
        }
    }

    fn on_increment(&mut self, _: &Increment, _: &mut Window, cx: &mut Context<Self>) {
        self.state.increment();
        cx.notify();
    }

    fn on_decrement(&mut self, _: &Decrement, _: &mut Window, cx: &mut Context<Self>) {
        self.state.decrement();
        cx.notify();
    }

    fn on_reset(&mut self, _: &ResetCounter, _: &mut Window, cx: &mut Context<Self>) {
        self.state.reset_counter();
        cx.notify();
    }

    fn on_toggle_language(&mut self, _: &ToggleLanguage, _: &mut Window, cx: &mut Context<Self>) {
        self.state.language = self.state.language.toggle();
        self.settings.language = self.state.language;
        if let Err(err) = self.settings_store.save(&self.settings) {
            warn!("Failed to persist settings: {err}");
        }
        cx.notify();
    }

    fn on_quit(&mut self, _: &QuitApp, _: &mut Window, cx: &mut Context<Self>) {
        cx.quit();
    }
}

impl Focusable for DeskApp {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for DeskApp {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let strings = Strings::for_language(self.state.language);

        div()
            .id("desk-root")
            .track_focus(&self.focus_handle)
            .on_action(cx.listener(Self::on_increment))
            .on_action(cx.listener(Self::on_decrement))
            .on_action(cx.listener(Self::on_reset))
            .on_action(cx.listener(Self::on_toggle_language))
            .on_action(cx.listener(Self::on_quit))
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_6()
            .p_8()
            .bg(theme::bg_base())
            .text_color(theme::text_primary())
            .font_family(UI_FONT_FAMILY)
            .child(
                div()
                    .w(px(520.0))
                    .flex()
                    .flex_col()
                    .gap_6()
                    .p_6()
                    .rounded(theme::radius_lg())
                    .bg(theme::surface_low())
                    .border_1()
                    .border_color(theme::border_subtle())
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_3()
                                    .child(img(IMG_ICON).size(px(40.0)).rounded(theme::radius_md()))
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .child(
                                                div()
                                                    .flex()
                                                    .items_center()
                                                    .gap_2()
                                                    .text_xl()
                                                    .font_weight(gpui::FontWeight::BOLD)
                                                    .child(strings.app_title)
                                                    .child(
                                                        div()
                                                            .px_2()
                                                            .py_0p5()
                                                            .rounded(px(6.0))
                                                            .bg(theme::surface_med())
                                                            .text_xs()
                                                            .font_family(MONO_FONT_FAMILY)
                                                            .text_color(theme::accent())
                                                            .child(format!(
                                                                "v{}",
                                                                self.state.info.version
                                                            )),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .text_color(theme::text_secondary())
                                                    .child(strings.subtitle),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .id("btn-language")
                                    .cursor_pointer()
                                    .flex()
                                    .items_center()
                                    .gap_1p5()
                                    .px_3()
                                    .py_1p5()
                                    .rounded(theme::radius_md())
                                    .bg(theme::surface_med())
                                    .hover(|s| s.bg(theme::surface_high()))
                                    .text_xs()
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.on_toggle_language(&ToggleLanguage, window, cx);
                                    }))
                                    .child(icon(ICON_GLOBE, 14.0, theme::text_secondary()))
                                    .child(format!(
                                        "{}: {}",
                                        strings.language_label,
                                        self.state.language.code()
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap_4()
                            .p_6()
                            .rounded(theme::radius_md())
                            .bg(theme::bg_base())
                            .border_1()
                            .border_color(theme::border_subtle())
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .text_xs()
                                    .text_color(theme::text_secondary())
                                    .child(icon(ICON_SPARKLES, 14.0, theme::accent()))
                                    .child(strings.counter_label),
                            )
                            .child(
                                div()
                                    .text_3xl()
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .font_family(MONO_FONT_FAMILY)
                                    .text_color(theme::accent())
                                    .child(self.state.counter.to_string()),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        div()
                                            .id("btn-dec")
                                            .cursor_pointer()
                                            .flex()
                                            .items_center()
                                            .gap_1p5()
                                            .px_3()
                                            .py_2()
                                            .rounded(theme::radius_md())
                                            .bg(theme::surface_med())
                                            .hover(|s| s.bg(theme::surface_high()))
                                            .text_sm()
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.on_decrement(&Decrement, window, cx);
                                            }))
                                            .child(icon(ICON_MINUS, 14.0, theme::text_primary()))
                                            .child(strings.decrement),
                                    )
                                    .child(
                                        div()
                                            .id("btn-inc")
                                            .cursor_pointer()
                                            .flex()
                                            .items_center()
                                            .gap_1p5()
                                            .px_3()
                                            .py_2()
                                            .rounded(theme::radius_md())
                                            .bg(theme::accent())
                                            .text_color(theme::text_on_accent())
                                            .font_weight(gpui::FontWeight::SEMIBOLD)
                                            .text_sm()
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.on_increment(&Increment, window, cx);
                                            }))
                                            .child(icon(ICON_PLUS, 14.0, theme::text_on_accent()))
                                            .child(strings.increment),
                                    )
                                    .child(
                                        div()
                                            .id("btn-reset")
                                            .cursor_pointer()
                                            .flex()
                                            .items_center()
                                            .gap_1p5()
                                            .px_3()
                                            .py_2()
                                            .rounded(theme::radius_md())
                                            .bg(theme::surface_med())
                                            .hover(|s| s.bg(theme::surface_high()))
                                            .text_sm()
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.on_reset(&ResetCounter, window, cx);
                                            }))
                                            .child(icon(
                                                ICON_ROTATE_CCW,
                                                14.0,
                                                theme::text_secondary(),
                                            ))
                                            .child(strings.reset),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme::text_muted())
                            .text_center()
                            .child(strings.shortcuts_hint),
                    ),
            )
    }
}

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let settings = SettingsStore::default_location().load();
    let width = settings.window_width.max(480) as f32;
    let height = settings.window_height.max(360) as f32;

    Application::new()
        .with_assets(DeskAssets)
        .run(move |cx: &mut App| {
            assets::register_fonts(cx);
            keybindings::register_keybindings(cx);

            let bounds = Bounds::centered(None, size(px(width), px(height)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("Desk Rust".into()),
                    appears_transparent: false,
                    ..Default::default()
                }),
                ..Default::default()
            };

            let open_result =
                cx.open_window(options, |window, cx| cx.new(|cx| DeskApp::new(window, cx)));

            if let Err(err) = open_result {
                error!("Failed to open GPUI window: {err}");
                cx.quit();
            }
        });
}
