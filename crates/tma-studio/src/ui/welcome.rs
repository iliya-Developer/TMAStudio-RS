use crate::state::AppStore;
use crate::ui::colors::{accent_blue, app_bg, app_text};
use crate::ui::main_window::open_main_window_replacing;
use crate::ui::titlebar::render_titlebar;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{Sizable as _, TitleBar};
use gpui_kit::{
    App, AppContext as _, Context, IntoElement, ParentElement as _, Render, Styled as _,
    TitlebarOptions, Window, WindowBounds, WindowDecorations, WindowKind, WindowOptions, div, px,
    size,
};
use std::time::Duration;

pub struct WelcomeWindow {
    revealed_chars: usize,
    total_chars: usize,
    starting: bool,
}

const WELCOME_TEXT: &str = "Welcome to TMA Studio";

impl WelcomeWindow {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let total_chars = WELCOME_TEXT.chars().count();
        cx.spawn(async move |this, cx| {
            for step in 1..=total_chars {
                cx.background_executor()
                    .timer(Duration::from_millis(35))
                    .await;
                let ok = this.update(cx, |view, cx| {
                    view.revealed_chars = step;
                    cx.notify();
                });
                if ok.is_err() {
                    break;
                }
            }
        })
        .detach();

        Self {
            revealed_chars: 0,
            total_chars,
            starting: false,
        }
    }
}

impl Render for WelcomeWindow {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mode = cx.global::<AppStore>().preferences.theme_mode;
        let visible_text: String = WELCOME_TEXT.chars().take(self.revealed_chars).collect();
        let done = self.revealed_chars >= self.total_chars;

        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(app_bg(mode))
            .text_color(app_text(mode))
            .child(render_titlebar("TMA Studio", true, None, cx))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap_6()
                    .p_8()
                    .child(
                        div()
                            .text_3xl()
                            .font_weight(gpui_kit::FontWeight::BOLD)
                            .text_color(app_text(mode))
                            .min_h(px(44.))
                            .child(visible_text),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(app_text(mode).opacity(0.65))
                            .child("Local development and testing environment for Telegram Mini Apps"),
                    )
                    .child(
                        Button::new("welcome-start-btn")
                            .primary()
                            .large()
                            .label("Let's Start")
                            .bg(accent_blue())
                            .opacity(if done { 1.0 } else { 0.85 })
                            .on_click(cx.listener(|this, _, window, cx| {
                                if this.starting {
                                    return;
                                }
                                this.starting = true;
                                {
                                    let store = cx.global_mut::<AppStore>();
                                    store.preferences.intro.skip = true;
                                    store.save();
                                }
                                open_main_window_replacing(Some(window.window_handle()), cx);
                            })),
                    ),
            )
    }
}

pub fn open_welcome_window(cx: &mut App) {
    let bounds = WindowBounds::centered(None, size(px(720.), px(512.)), cx);
    let mut options = WindowOptions {
        window_bounds: Some(bounds),
        is_resizable: false,
        is_minimizable: true,
        kind: WindowKind::Normal,
        window_decorations: Some(WindowDecorations::Client),
        app_id: Some("studio.tma".to_string()),
        icon: crate::assets::window_icon_rgba(),
        ..TitleBar::window_options()
    };
    options.titlebar = Some(TitlebarOptions {
        title: Some("TMA Studio".into()),
        ..options.titlebar.unwrap_or_default()
    });

    let task = gpui_kit::open_window(options, cx, |_, cx| cx.new(WelcomeWindow::new));
    cx.spawn(async move |cx| {
        if let Ok((handle, _)) = task.await {
            let _ = cx.update(|cx| {
                if cx.has_global::<AppStore>() {
                    cx.global_mut::<AppStore>().welcome_window = Some(handle);
                }
            });
        }
    })
    .detach();
}
