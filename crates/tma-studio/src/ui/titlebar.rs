use crate::state::{AppStore, sync_component_theme};
use crate::ui::colors::{app_border, app_card_bg, app_text};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{Icon, Sizable as _, TitleBar};
use gpui_kit::{
    App, IntoElement, ParentElement as _, Styled as _, Window, div, px,
};
use tma_core::models::ThemeMode;

pub fn render_titlebar(
    title: &str,
    show_controls: bool,
    on_close: Option<Box<dyn Fn(&mut Window, &mut App) + 'static>>,
    cx: &App,
) -> impl IntoElement {
    let mode = cx.global::<AppStore>().preferences.theme_mode;
    let theme_icon = match mode {
        ThemeMode::Light => IconName::Sun,
        ThemeMode::Dark => IconName::Moon,
    };

    let mut bar = TitleBar::new()
        .window_controls(show_controls)
        .bg(app_card_bg(mode))
        .border_b_1()
        .border_color(app_border(mode))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .w_full()
                .pr_2()
                .child(
                    div()
                        .text_xs()
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .text_color(app_text(mode))
                        .child(title.to_string()),
                )
                .child(
                    Button::new("titlebar-theme-toggle")
                        .ghost()
                        .xsmall()
                        .icon(Icon::new(theme_icon).size(px(14.)))
                        .tooltip("Toggle Light / Dark Theme")
                        .on_click(|_, _, cx| {
                            let store = cx.global_mut::<AppStore>();
                            store.preferences.theme_mode = store.preferences.theme_mode.toggled();
                            store.save();
                            sync_component_theme(cx);
                        }),
                ),
        );

    if let Some(cb) = on_close {
        let cb = std::rc::Rc::new(cb);
        bar = bar.on_close_window(move |_, window, cx| {
            cb(window, cx);
        });
    }

    bar
}
