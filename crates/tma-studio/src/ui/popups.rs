use crate::ui::colors::{accent_blue, hex_to_hsla};
use crate::ui::viewport::ViewportController;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::{Disableable as _, Icon, Sizable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    App, Entity, InteractiveElement as _, IntoElement, ParentElement as _, Rgba,
    StatefulInteractiveElement as _, Styled as _, div, px,
};
use tma_core::models::{TelegramPlatform, ThemeMode};

pub fn render_regular_popup(
    controller: Entity<ViewportController>,
    platform: TelegramPlatform,
    mode: ThemeMode,
    cx: &App,
) -> Option<impl IntoElement> {
    let ctrl = controller.read(cx);
    let popup = ctrl.inner.regular_popup.clone()?;

    let is_dark = mode == ThemeMode::Dark;
    let card_bg = if is_dark {
        hex_to_hsla("#2b2b2e")
    } else {
        hex_to_hsla("#ffffff")
    };
    let text_col = if is_dark {
        hex_to_hsla("#ffffff")
    } else {
        hex_to_hsla("#111111")
    };
    let sub_col = if is_dark {
        hex_to_hsla("#b0b0b5")
    } else {
        hex_to_hsla("#555555")
    };
    let sep_col = if is_dark {
        Rgba {
            r: 1.0,
            g: 1.0,
            b: 1.0,
            a: 0.12,
        }
    } else {
        Rgba {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 0.1,
        }
    };
    let destructive_col = hex_to_hsla("#ff3b30");
    let btn_col = accent_blue();

    let ctrl_backdrop = controller.clone();
    let buttons = popup.buttons.unwrap_or_default();
    let is_ios = platform == TelegramPlatform::Ios;

    Some(
        div()
            .id("tma-popup-overlay")
            .absolute()
            .inset_0()
            .bg(Rgba {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 0.45,
            })
            .flex()
            .items_center()
            .justify_center()
            .p_4()
            .on_click(move |_, window, cx| {
                ctrl_backdrop.update(cx, |c, cx| {
                    c.handle_regular_popup_press("", window, cx);
                });
            })
            .child(
                div()
                    .id("tma-popup-card")
                    .w_full()
                    .max_w(px(280.))
                    .rounded(px(if is_ios { 14. } else { 10. }))
                    .bg(card_bg)
                    .border_1()
                    .border_color(sep_col)
                    .shadow_lg()
                    .overflow_hidden()
                    .on_click(|_, _, cx| {
                        cx.stop_propagation();
                    })
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .p_4()
                            .when_some(popup.title.clone(), |this, title| {
                                this.child(
                                    div()
                                        .text_sm()
                                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                        .text_color(text_col)
                                        .child(title),
                                )
                            })
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(sub_col)
                                    .child(popup.message),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .border_t_1()
                            .border_color(sep_col)
                            .children(buttons.into_iter().enumerate().map(|(idx, btn)| {
                                let ctrl_btn = controller.clone();
                                let btn_id = btn.id.clone().unwrap_or_default();
                                let label = match btn.button_type.as_deref() {
                                    Some("cancel") => "Cancel".to_string(),
                                    Some("close") => "Close".to_string(),
                                    Some("ok") => "Ok".to_string(),
                                    _ => btn.text.clone().unwrap_or_else(|| "OK".to_string()),
                                };
                                let color = if btn.button_type.as_deref() == Some("destructive") {
                                    destructive_col
                                } else {
                                    btn_col
                                };
                                div()
                                    .id(("tma-popup-btn", idx))
                                    .flex_1()
                                    .min_w(px(80.))
                                    .py_2()
                                    .px_3()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .border_r_1()
                                    .border_color(sep_col)
                                    .hover(|s| s.bg(Rgba { r: 0.5, g: 0.5, b: 0.5, a: 0.12 }))
                                    .text_xs()
                                    .font_weight(gpui_kit::FontWeight::MEDIUM)
                                    .text_color(color)
                                    .on_click(move |_, window, cx| {
                                        ctrl_btn.update(cx, |c, cx| {
                                            c.handle_regular_popup_press(&btn_id, window, cx);
                                        });
                                    })
                                    .child(label)
                            })),
                    ),
            ),
    )
}

pub fn render_qr_popup(
    controller: Entity<ViewportController>,
    qr_input: &Entity<InputState>,
    cx: &App,
) -> Option<impl IntoElement> {
    let ctrl = controller.read(cx);
    let qr = ctrl.inner.qr_popup.clone()?;
    let prompt = qr.text.unwrap_or_else(|| "Scan QR Code".to_string());
    let has_text = !qr_input.read(cx).value().trim().is_empty();

    let ctrl_close = controller.clone();
    let ctrl_send = controller.clone();
    let input_ref = qr_input.clone();

    Some(
        div()
            .id("tma-qr-overlay")
            .absolute()
            .inset_0()
            .bg(Rgba {
                r: 0.05,
                g: 0.05,
                b: 0.08,
                a: 0.92,
            })
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .p_5()
            .gap_4()
            .child(
                div()
                    .absolute()
                    .top_3()
                    .right_3()
                    .child(
                        Button::new("tma-qr-close")
                            .ghost()
                            .small()
                            .icon(Icon::new(IconName::X).size(px(16.)).text_color(hex_to_hsla("#ffffff")))
                            .on_click(move |_, window, cx| {
                                ctrl_close.update(cx, |c, cx| {
                                    c.close_qr_popup(window, cx);
                                });
                            }),
                    ),
            )
            .child(
                Icon::new(IconName::QrCode)
                    .size(px(44.))
                    .text_color(hex_to_hsla("#ffffff")),
            )
            .child(
                div()
                    .text_sm()
                    .font_weight(gpui_kit::FontWeight::MEDIUM)
                    .text_color(hex_to_hsla("#ffffff"))
                    .child(prompt),
            )
            .child(
                div()
                    .w_full()
                    .max_w(px(260.))
                    .child(Input::new(qr_input)),
            )
            .child(
                Button::new("tma-qr-send")
                    .primary()
                    .bg(accent_blue())
                    .disabled(!has_text)
                    .label("Send Data")
                    .on_click(move |_, window, cx| {
                        let data = input_ref.read(cx).value().to_string();
                        if !data.is_empty() {
                            ctrl_send.update(cx, |c, cx| {
                                c.submit_qr_data(data, window, cx);
                            });
                        }
                    }),
            ),
    )
}

pub fn render_story_popup(
    controller: Entity<ViewportController>,
    cx: &App,
) -> Option<impl IntoElement> {
    let ctrl = controller.read(cx);
    let story = ctrl.inner.story_popup.clone()?;
    let media_kind = ctrl.story_media_kind.clone();
    let ctrl_close = controller.clone();

    Some(
        div()
            .id("tma-story-overlay")
            .absolute()
            .inset_0()
            .bg(Rgba {
                r: 0.05,
                g: 0.05,
                b: 0.08,
                a: 0.94,
            })
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .p_5()
            .gap_3()
            .child(
                div()
                    .absolute()
                    .top_3()
                    .right_3()
                    .child(
                        Button::new("tma-story-close")
                            .ghost()
                            .small()
                            .icon(Icon::new(IconName::X).size(px(16.)).text_color(hex_to_hsla("#ffffff")))
                            .on_click(move |_, _, cx| {
                                ctrl_close.update(cx, |c, cx| {
                                    c.close_story_popup(cx);
                                });
                            }),
                    ),
            )
            .child(
                div()
                    .w_full()
                    .max_w(px(260.))
                    .min_h(px(180.))
                    .rounded_lg()
                    .bg(Rgba {
                        r: 1.0,
                        g: 1.0,
                        b: 1.0,
                        a: 0.08,
                    })
                    .flex()
                    .items_center()
                    .justify_center()
                    .overflow_hidden()
                    .p_2()
                    .child(match media_kind.as_deref() {
                        Some("image") => gpui_kit::img(story.media_url.clone())
                            .max_w_full()
                            .max_h(px(220.))
                            .into_any_element(),
                        Some("video") => div()
                            .text_xs()
                            .text_color(hex_to_hsla("#ffffff"))
                            .child(format!("Video Story: {}", story.media_url))
                            .into_any_element(),
                        Some("unknown") => div()
                            .text_xs()
                            .text_color(hex_to_hsla("#cccccc"))
                            .child("Unknown File Type")
                            .into_any_element(),
                        Some("error") => div()
                            .text_xs()
                            .text_color(hex_to_hsla("#ff6b6b"))
                            .child("Error loading story media")
                            .into_any_element(),
                        _ => div()
                            .text_xs()
                            .text_color(hex_to_hsla("#cccccc"))
                            .child("Loading...")
                            .into_any_element(),
                    }),
            )
            .when_some(story.text.clone(), |this, text| {
                this.child(
                    div()
                        .text_xs()
                        .text_color(hex_to_hsla("#ffffff"))
                        .child(text),
                )
            })
            .when_some(story.widget_link.clone(), |this, link| {
                let url = link.url.clone();
                let label = link.name.unwrap_or_else(|| "LINK".to_string());
                this.child(
                    Button::new("tma-story-link")
                        .primary()
                        .small()
                        .bg(accent_blue())
                        .label(label)
                        .on_click(move |_, _, cx| {
                            let url = url.clone();
                            cx.background_executor()
                                .spawn(async move {
                                    let _ = open::that_detached(&url);
                                })
                                .detach();
                        }),
                )
            }),
    )
}
