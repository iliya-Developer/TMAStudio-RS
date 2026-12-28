use crate::assets::DeviceFrameImages;
use crate::state::AppStore;
use crate::ui::colors::{
    accent_blue, app_border, app_card_bg, app_muted_text, app_text, hex_to_hsla,
};
use crate::ui::popups::{render_qr_popup, render_regular_popup, render_story_popup};
use crate::ui::viewport::ViewportController;
use crate::ui::{MoreMenuClose, MoreMenuReload, MoreMenuSettings};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::native_menu::NativeMenu;
use gpui_kit::component::{Icon, Sizable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, Entity, ImageSource, InteractiveElement as _, IntoElement, ObjectFit,
    ParentElement as _, Pixels, Rgba, StatefulInteractiveElement as _, Styled as _,
    StyledImage as _, Window, canvas, div, img, linear_color_stop, linear_gradient, px, relative,
};
use tma_core::general::{get_name_initials, string_to_color_dark};
use tma_core::models::{Project, TelegramButtonState, TelegramPlatform, ThemeMode};
use tma_core::themes::theme_params;

pub fn render_header_widget(
    controller: Entity<ViewportController>,
    is_floating: bool,
    cx: &App,
) -> impl IntoElement {
    let ctrl = controller.read(cx);
    let frame = &ctrl.frame;
    let mode = cx.global::<AppStore>().preferences.theme_mode;
    let platform = frame.platform;
    let title = platform.display_name();

    let ctrl_inspect = controller.clone();
    let ctrl_expand = controller.clone();
    let ctrl_mode = controller.clone();
    let ctrl_float = controller.clone();

    let inspect_open = frame.inspect_element_open;
    let expanded = frame.expanded;
    let is_open = frame.open;
    let is_dark_vp = frame.mode == ThemeMode::Dark;
    let floating = frame.floating;

    div()
        .flex()
        .items_center()
        .justify_between()
        .w_full()
        .px_2()
        .py_1()
        .child(
            div()
                .text_sm()
                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                .text_color(app_text(mode))
                .child(title),
        )
        .when(!is_floating && floating, |this| this)
        .when(is_floating || !floating, |this| {
            this.child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .when(is_open, |row| {
                        row.child(
                            Button::new(("vp-inspect", platform as usize))
                                .ghost()
                                .xsmall()
                                .icon(
                                    Icon::new(IconName::Code)
                                        .size(px(15.))
                                        .text_color(if inspect_open {
                                            accent_blue()
                                        } else {
                                            app_text(mode)
                                        }),
                                )
                                .tooltip("Inspect Element")
                                .on_click(move |_, _, cx| {
                                    ctrl_inspect.update(cx, |c, cx| {
                                        c.toggle_inspect_element(cx);
                                    });
                                }),
                        )
                        .when(platform.is_mobile(), |row| {
                            row.child(
                                Button::new(("vp-expand", platform as usize))
                                    .ghost()
                                    .xsmall()
                                    .icon(
                                        Icon::new(if expanded {
                                            IconName::Minimize2
                                        } else {
                                            IconName::Maximize2
                                        })
                                        .size(px(15.))
                                        .text_color(app_text(mode)),
                                    )
                                    .tooltip("Expand / Collapse")
                                    .on_click(move |_, _, cx| {
                                        ctrl_expand.update(cx, |c, cx| {
                                            let next = !c.frame.expanded;
                                            c.set_expanded(next, cx);
                                        });
                                    }),
                            )
                        })
                    })
                    .child(
                        Button::new(("vp-theme", platform as usize))
                            .ghost()
                            .xsmall()
                            .icon(
                                Icon::new(if is_dark_vp {
                                    IconName::Moon
                                } else {
                                    IconName::Sun
                                })
                                .size(px(15.))
                                .text_color(app_text(mode)),
                            )
                            .tooltip("Dark / Light")
                            .on_click(move |_, _, cx| {
                                ctrl_mode.update(cx, |c, cx| {
                                    c.toggle_mode(cx);
                                });
                            }),
                    )
                    .child(
                        Button::new(("vp-float", platform as usize))
                            .ghost()
                            .xsmall()
                            .icon(
                                Icon::new(if floating {
                                    IconName::AppWindow
                                } else {
                                    IconName::PictureInPicture2
                                })
                                .size(px(15.))
                                .text_color(if floating {
                                    accent_blue()
                                } else {
                                    app_text(mode)
                                }),
                            )
                            .tooltip(if floating {
                                "Restore to Main Window"
                            } else {
                                "Open Floating Window"
                            })
                            .on_click(move |_, window, cx| {
                                ctrl_float.update(cx, |c, cx| {
                                    c.toggle_floating(window, cx);
                                });
                            }),
                    ),
            )
        })
}

fn render_bottom_bar(
    controller: Entity<ViewportController>,
    platform: TelegramPlatform,
    mode: ThemeMode,
    screen_radius: Pixels,
    cx: &App,
) -> Option<AnyElement> {
    let ctrl = controller.read(cx);
    let main_btn = &ctrl.inner.button_main;
    let sec_btn = &ctrl.inner.button_secondary;
    if !main_btn.is_visible && !sec_btn.is_visible {
        return None;
    }

    let defaults = theme_params(platform, mode);
    let bar_bg = ctrl
        .inner
        .theme_colors
        .bottom_bar
        .as_deref()
        .map(hex_to_hsla)
        .unwrap_or_else(|| hex_to_hsla(&defaults.bottom_bar_bg_color));

    let is_column = matches!(main_btn.position.as_deref(), Some("top" | "bottom"))
        || matches!(sec_btn.position.as_deref(), Some("top" | "bottom"));

    let render_btn = |id: &'static str,
                      btn: &TelegramButtonState,
                      is_main: bool,
                      ctrl_ref: Entity<ViewportController>| {
        let bg = hex_to_hsla(&btn.color);
        let fg = hex_to_hsla(&btn.text_color);
        let active = btn.is_active;
        let progress = btn.is_progress_visible;
        let text = btn.text.clone();

        div()
            .id((id, platform as usize))
            .flex_1()
            .min_w(px(0.))
            .py(px(10.))
            .px_3()
            .rounded(px(8.))
            .bg(bg)
            .text_color(fg)
            .opacity(if active { 1.0 } else { 0.45 })
            .flex()
            .items_center()
            .justify_center()
            .text_sm()
            .font_weight(gpui_kit::FontWeight::MEDIUM)
            .when(active, |this| {
                this.cursor_pointer()
                    .hover(|s| s.opacity(0.88))
                    .on_click(move |_, _, cx| {
                        let ev = if is_main {
                            "main_button_pressed"
                        } else {
                            "secondary_button_pressed"
                        };
                        ctrl_ref.read(cx).emit_event(ev, serde_json::json!({}), cx);
                    })
            })
            .child(if progress {
                Icon::new(IconName::LoaderCircle)
                    .size(px(16.))
                    .text_color(fg)
                    .into_any_element()
            } else {
                div().truncate().child(text).into_any_element()
            })
    };

    let mut items: Vec<(i32, AnyElement)> = Vec::new();
    if sec_btn.is_visible {
        let order = match sec_btn.position.as_deref() {
            Some("top" | "left") => -1,
            Some("bottom" | "right") => 1,
            _ => 0,
        };
        items.push((
            order,
            render_btn("tma-sec-btn", sec_btn, false, controller.clone()).into_any_element(),
        ));
    }
    if main_btn.is_visible {
        let order = match main_btn.position.as_deref() {
            Some("top" | "left") => -1,
            Some("bottom" | "right") => 1,
            _ => 0,
        };
        items.push((
            order,
            render_btn("tma-main-btn", main_btn, true, controller.clone()).into_any_element(),
        ));
    }
    items.sort_by_key(|(order, _)| *order);

    Some(
        div()
            .w_full()
            .bg(bar_bg)
            .rounded_b(screen_radius)
            .px_4()
            .pt_2()
            .pb(if platform == TelegramPlatform::Ios {
                px(22.)
            } else {
                px(12.)
            })
            .child(
                div()
                    .w_full()
                    .flex()
                    .gap_2()
                    .when(is_column, |d| d.flex_col())
                    .children(items.into_iter().map(|(_, el)| el)),
            )
            .into_any_element(),
    )
}

fn render_chat_wallpaper(
    platform: TelegramPlatform,
    mode: ThemeMode,
    screen_radius: Pixels,
    cx: &App,
) -> AnyElement {
    let images = cx.global::<DeviceFrameImages>();
    let pattern = match platform {
        TelegramPlatform::Ios | TelegramPlatform::Web => images.pattern_3.clone(),
        TelegramPlatform::Macos => images.pattern_2.clone(),
        _ => images.pattern_1.clone(),
    };

    let bg = match (platform, mode) {
        (TelegramPlatform::Android, ThemeMode::Dark) => {
            gpui_kit::Background::from(hex_to_hsla("#11212e"))
        }
        (_, ThemeMode::Dark) => linear_gradient(
            135.,
            linear_color_stop(hex_to_hsla("#202e20"), 0.),
            linear_color_stop(hex_to_hsla("#402e40"), 0.5),
        ),
        _ => linear_gradient(
            135.,
            linear_color_stop(hex_to_hsla("#d0d68c"), 0.),
            linear_color_stop(hex_to_hsla("#89b689"), 0.5),
        ),
    };

    div()
        .relative()
        .flex_1()
        .min_h_0()
        .w_full()
        .rounded_b(screen_radius)
        .overflow_hidden()
        .bg(bg)
        .when_some(pattern, |this, pat| {
            this.child(
                img(ImageSource::Render(pat))
                    .size_full()
                    .object_fit(ObjectFit::Cover)
                    .opacity(0.14),
            )
        })
        .into_any_element()
}

fn render_launch_footer(
    controller: Entity<ViewportController>,
    project: &Project,
    platform: TelegramPlatform,
    mode: ThemeMode,
    screen_radius: Pixels,
) -> AnyElement {
    let defaults = theme_params(platform, mode);
    let footer_bg = hex_to_hsla(&defaults.secondary_bg_color);
    let input_bg = hex_to_hsla(&defaults.section_bg_color);
    let hint_col = hex_to_hsla(&defaults.subtitle_text_color);
    let btn_bg = hex_to_hsla(&defaults.button_color);
    let btn_fg = hex_to_hsla(&defaults.button_text_color);
    let ctrl_open = controller.clone();

    div()
        .w_full()
        .bg(footer_bg)
        .rounded_b(screen_radius)
        .px_3()
        .pt_2()
        .pb(if platform == TelegramPlatform::Ios {
            px(22.)
        } else {
            px(10.)
        })
        .flex()
        .items_center()
        .gap_2()
        .child(
            div()
                .id(("tma-launch-btn", platform as usize))
                .px_3()
                .py(px(6.))
                .rounded_full()
                .bg(btn_bg)
                .text_color(btn_fg)
                .text_xs()
                .font_weight(gpui_kit::FontWeight::MEDIUM)
                .cursor_pointer()
                .hover(|s| s.opacity(0.88))
                .flex()
                .items_center()
                .gap_1()
                .on_click(move |_, window, cx| {
                    ctrl_open.update(cx, |c, cx| {
                        c.set_open(true, window, cx);
                    });
                })
                .child(Icon::new(IconName::AppWindow).size(px(13.)).text_color(btn_fg))
                .child(project.name.clone()),
        )
        .child(
            Icon::new(IconName::Paperclip)
                .size(px(16.))
                .text_color(hint_col),
        )
        .child(
            div()
                .flex_1()
                .px_3()
                .py(px(6.))
                .rounded_full()
                .bg(input_bg)
                .flex()
                .items_center()
                .justify_between()
                .child(div().text_xs().text_color(hint_col).child("Message"))
                .child(Icon::new(IconName::Sticker).size(px(15.)).text_color(hint_col)),
        )
        .child(Icon::new(IconName::Mic).size(px(16.)).text_color(hint_col))
        .into_any_element()
}

fn show_more_menu(
    controller: Entity<ViewportController>,
    position: gpui_kit::Point<gpui_kit::Pixels>,
    window: &mut Window,
    cx: &mut App,
) {
    let settings_enabled = controller.read(cx).inner.settings_button_enabled;
    cx.global_mut::<AppStore>().more_menu_target = Some(controller);

    let mut menu = NativeMenu::new();
    if settings_enabled {
        menu = menu.menu("Settings", Box::new(MoreMenuSettings));
    }
    menu = menu
        .menu("Reload Page", Box::new(MoreMenuReload))
        .separator()
        .menu("Close", Box::new(MoreMenuClose));
    menu.show(position, window, cx);
}

fn render_mini_app_sheet(
    controller: Entity<ViewportController>,
    project: &Project,
    platform: TelegramPlatform,
    mode: ThemeMode,
    screen_radius: Pixels,
    scale: f32,
    cx: &App,
) -> AnyElement {
    let ctrl = controller.read(cx);
    let defaults = theme_params(platform, mode);
    let header_bg = ctrl
        .inner
        .theme_colors
        .header
        .as_deref()
        .map(hex_to_hsla)
        .unwrap_or_else(|| {
            if platform != TelegramPlatform::Ios {
                hex_to_hsla(&defaults.bg_color)
            } else {
                hex_to_hsla(&defaults.header_bg_color)
            }
        });
    let header_fg = ctrl
        .inner
        .theme_colors
        .header_text
        .as_deref()
        .map(hex_to_hsla)
        .unwrap_or_else(|| hex_to_hsla(&defaults.text_color));
    let header_btn_fg = ctrl
        .inner
        .theme_colors
        .header_text
        .as_deref()
        .map(hex_to_hsla)
        .unwrap_or_else(|| hex_to_hsla(&defaults.button_color));
    let sub_fg = hex_to_hsla(&defaults.subtitle_text_color);
    let body_bg = ctrl
        .inner
        .theme_colors
        .background
        .as_deref()
        .map(hex_to_hsla)
        .unwrap_or_else(|| hex_to_hsla(&defaults.bg_color));

    let back_enabled = ctrl.inner.back_button_enabled;
    let expanded = ctrl.frame.expanded;
    let webview_entity = ctrl.webview.clone();
    let show_webview = ctrl.should_show_webview(cx);

    let ctrl_back = controller.clone();
    let ctrl_close = controller.clone();
    let ctrl_more = controller.clone();
    let ctrl_measure = controller.clone();

    let header = if platform == TelegramPlatform::Ios {
        div()
            .w_full()
            .bg(header_bg)
            .when(expanded, |d| d.rounded_t(screen_radius))
            .when(!expanded, |d| d.rounded_t(px(14.)))
            .px_3()
            .pt(if expanded { px(40. * scale) } else { px(10.) })
            .pb_2()
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .id(("tma-ios-back-close", platform as usize))
                    .w(px(64.))
                    .text_xs()
                    .font_weight(gpui_kit::FontWeight::MEDIUM)
                    .text_color(header_btn_fg)
                    .cursor_pointer()
                    .on_click(move |_, window, cx| {
                        ctrl_back.update(cx, |c, cx| {
                            if c.inner.back_button_enabled {
                                c.emit_event("back_button_pressed", serde_json::json!({}), cx);
                            } else {
                                c.request_close(window, cx);
                            }
                        });
                    })
                    .child(if back_enabled { "Back" } else { "Close" }),
            )
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .items_center()
                    .overflow_hidden()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                            .text_color(header_fg)
                            .truncate()
                            .child(project.name.clone()),
                    )
                    .child(div().text_xs().text_color(sub_fg).child("mini app")),
            )
            .child(
                div()
                    .w(px(64.))
                    .flex()
                    .justify_end()
                    .child(
                        div()
                            .id(("tma-more-btn", platform as usize))
                            .p_1()
                            .rounded_md()
                            .cursor_pointer()
                            .hover(|s| s.bg(Rgba { r: 0.5, g: 0.5, b: 0.5, a: 0.15 }))
                            .on_mouse_down(gpui_kit::MouseButton::Left, move |ev, window, cx| {
                                show_more_menu(ctrl_more.clone(), ev.position, window, cx);
                            })
                            .child(
                                Icon::new(IconName::EllipsisVertical)
                                    .size(px(16.))
                                    .text_color(header_btn_fg),
                            ),
                    ),
            )
            .into_any_element()
    } else {
        div()
            .w_full()
            .bg(header_bg)
            .when(platform.is_mobile() && expanded, |d| d.rounded_t(screen_radius))
            .when(platform.is_mobile() && !expanded, |d| d.rounded_t(px(14.)))
            .when(!platform.is_mobile(), |d| d.rounded_t(screen_radius))
            .px_3()
            .pt(if platform == TelegramPlatform::Android && expanded {
                px(36. * scale)
            } else {
                px(10.)
            })
            .pb_2()
            .flex()
            .items_center()
            .gap_2()
            .child(
                div()
                    .id(("tma-left-btn", platform as usize))
                    .p_1()
                    .rounded_md()
                    .cursor_pointer()
                    .hover(|s| s.bg(Rgba { r: 0.5, g: 0.5, b: 0.5, a: 0.15 }))
                    .on_click(move |_, window, cx| {
                        ctrl_back.update(cx, |c, cx| {
                            if c.inner.back_button_enabled {
                                c.emit_event("back_button_pressed", serde_json::json!({}), cx);
                            } else {
                                c.request_close(window, cx);
                            }
                        });
                    })
                    .child(
                        Icon::new(if back_enabled {
                            IconName::ArrowLeft
                        } else {
                            IconName::X
                        })
                        .size(px(16.))
                        .text_color(header_btn_fg),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .overflow_hidden()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                            .text_color(header_fg)
                            .truncate()
                            .child(project.name.clone()),
                    )
                    .when(platform == TelegramPlatform::Android, |d| {
                        d.child(div().text_xs().text_color(sub_fg).child("mini app"))
                    }),
            )
            .child(
                div()
                    .id(("tma-more-btn", platform as usize))
                    .p_1()
                    .rounded_md()
                    .cursor_pointer()
                    .hover(|s| s.bg(Rgba { r: 0.5, g: 0.5, b: 0.5, a: 0.15 }))
                    .on_mouse_down(gpui_kit::MouseButton::Left, move |ev, window, cx| {
                        show_more_menu(ctrl_more.clone(), ev.position, window, cx);
                    })
                    .child(
                        Icon::new(IconName::EllipsisVertical)
                            .size(px(16.))
                            .text_color(header_btn_fg),
                    ),
            )
            .when(!platform.is_mobile(), |d| {
                d.child(
                    div()
                        .id(("tma-desktop-close", platform as usize))
                        .p_1()
                        .rounded_md()
                        .cursor_pointer()
                        .hover(|s| s.bg(Rgba { r: 0.5, g: 0.5, b: 0.5, a: 0.15 }))
                        .on_click(move |_, window, cx| {
                            ctrl_close.update(cx, |c, cx| {
                                c.request_close(window, cx);
                            });
                        })
                        .child(Icon::new(IconName::X).size(px(16.)).text_color(header_btn_fg)),
                )
            })
            .into_any_element()
    };

    let bottom_bar = render_bottom_bar(controller.clone(), platform, mode, screen_radius, cx);
    let has_bottom_bar = bottom_bar.is_some();

    let webview_slot = div()
        .relative()
        .flex_1()
        .min_h_0()
        .w_full()
        .bg(body_bg)
        .when(!has_bottom_bar, |d| d.rounded_b(screen_radius))
        .overflow_hidden()
        .child(
            canvas(
                move |bounds, window, cx| {
                    let w = f32::from(bounds.size.width);
                    let h = f32::from(bounds.size.height);
                    let ctrl_ref = ctrl_measure.clone();
                    let prev = ctrl_ref.read(cx);
                    if (prev.slot_width - w).abs() > 1.0 || (prev.slot_height - h).abs() > 1.0 {
                        window.defer(cx, move |_, cx| {
                            ctrl_ref.update(cx, |c, cx| {
                                c.update_slot_size(w, h, cx);
                            });
                        });
                    }
                },
                |_, _, _, _| {},
            )
            .absolute()
            .inset_0(),
        )
        .when(show_webview, |slot| {
            slot.when_some(webview_entity, |slot, wv| slot.child(wv))
        });

    let sheet = div()
        .w_full()
        .min_h_0()
        .flex()
        .flex_col()
        .bg(body_bg)
        .overflow_hidden()
        .when(platform.is_mobile() && !expanded, |s| {
            s.h(relative(0.88))
                .rounded_t(px(14.))
                .rounded_b(screen_radius)
                .shadow_lg()
        })
        .when(!platform.is_mobile() || expanded, |s| {
            s.h_full().rounded(screen_radius)
        })
        .child(header)
        .child(webview_slot)
        .when_some(bottom_bar, |s, bar| s.child(bar));

    if platform.is_mobile() && !expanded {
        div()
            .absolute()
            .inset_0()
            .rounded(screen_radius)
            .bg(Rgba {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 0.35,
            })
            .flex()
            .flex_col()
            .justify_end()
            .child(sheet)
            .into_any_element()
    } else {
        div()
            .absolute()
            .inset_0()
            .rounded(screen_radius)
            .flex()
            .flex_col()
            .child(sheet)
            .into_any_element()
    }
}

fn render_chat_header(
    project: &Project,
    platform: TelegramPlatform,
    mode: ThemeMode,
    screen_radius: Pixels,
    scale: f32,
) -> AnyElement {
    let defaults = theme_params(platform, mode);
    let bg = hex_to_hsla(&defaults.header_bg_color);
    let fg = if platform == TelegramPlatform::Android && mode == ThemeMode::Light {
        hex_to_hsla(&defaults.button_text_color)
    } else {
        hex_to_hsla(&defaults.text_color)
    };
    let sub = if platform == TelegramPlatform::Android && mode == ThemeMode::Light {
        hex_to_hsla(&defaults.button_text_color).opacity(0.8)
    } else {
        hex_to_hsla(&defaults.subtitle_text_color)
    };
    let btn_fg = hex_to_hsla(&defaults.button_color);
    let avatar_bg = hex_to_hsla(&string_to_color_dark(&project.id));
    let initials = get_name_initials(&project.name);

    if platform == TelegramPlatform::Ios {
        div()
            .w_full()
            .bg(bg)
            .rounded_t(screen_radius)
            .px_3()
            .pt(px(40. * scale))
            .pb_2()
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .w(px(48.))
                    .flex()
                    .items_center()
                    .child(Icon::new(IconName::ChevronLeft).size(px(18.)).text_color(btn_fg)),
            )
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .items_center()
                    .overflow_hidden()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                            .text_color(fg)
                            .truncate()
                            .child(project.name.clone()),
                    )
                    .child(div().text_xs().text_color(sub).child("bot")),
            )
            .child(
                div().w(px(48.)).flex().justify_end().child(
                    div()
                        .size(px(30.))
                        .rounded_full()
                        .bg(avatar_bg)
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_xs()
                        .font_weight(gpui_kit::FontWeight::MEDIUM)
                        .text_color(hex_to_hsla("#ffffff"))
                        .child(initials),
                ),
            )
            .into_any_element()
    } else {
        div()
            .w_full()
            .bg(bg)
            .rounded_t(screen_radius)
            .px_3()
            .pt(if platform == TelegramPlatform::Android {
                px(36. * scale)
            } else {
                px(12.)
            })
            .pb_2()
            .flex()
            .items_center()
            .gap_3()
            .when(platform == TelegramPlatform::Android, |d| {
                d.child(Icon::new(IconName::ArrowLeft).size(px(18.)).text_color(fg))
            })
            .child(
                div()
                    .size(px(34.))
                    .rounded_full()
                    .bg(avatar_bg)
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_xs()
                    .font_weight(gpui_kit::FontWeight::MEDIUM)
                    .text_color(hex_to_hsla("#ffffff"))
                    .child(initials),
            )
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .overflow_hidden()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                            .text_color(fg)
                            .truncate()
                            .child(project.name.clone()),
                    )
                    .child(div().text_xs().text_color(sub).child("bot")),
            )
            .child(Icon::new(IconName::EllipsisVertical).size(px(16.)).text_color(fg))
            .into_any_element()
    }
}

fn render_status_bar(platform: TelegramPlatform, mode: ThemeMode, scale: f32) -> AnyElement {
    let fg = if mode == ThemeMode::Dark {
        hex_to_hsla("#ffffff")
    } else if platform == TelegramPlatform::Android {
        hex_to_hsla("#ffffff")
    } else {
        hex_to_hsla("#111111")
    };
    div()
        .absolute()
        .top(px(8. * scale))
        .left_0()
        .right_0()
        .px(px(20. * scale))
        .flex()
        .items_center()
        .justify_between()
        .text_xs()
        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
        .text_color(fg)
        .child(if platform == TelegramPlatform::Ios {
            "9:41"
        } else {
            "12:30"
        })
        .child(
            div()
                .flex()
                .items_center()
                .gap_1()
                .child(Icon::new(IconName::Signal).size(px(12.)).text_color(fg))
                .child(Icon::new(IconName::Wifi).size(px(12.)).text_color(fg))
                .child(Icon::new(IconName::Battery).size(px(14.)).text_color(fg)),
        )
        .into_any_element()
}

pub fn base_frame_size(platform: TelegramPlatform) -> (f32, f32) {
    match platform {
        TelegramPlatform::Ios | TelegramPlatform::Android => (356.0, 734.0),
        TelegramPlatform::Tdesktop => (380.0, 670.0),
        TelegramPlatform::Macos => (390.0, 628.0),
        TelegramPlatform::Web => (430.0, 618.0),
        TelegramPlatform::Weba => (380.0, 660.0),
    }
}

pub fn render_viewport_frame(
    controller: Entity<ViewportController>,
    project: &Project,
    is_floating: bool,
    scale: f32,
    cx: &App,
) -> AnyElement {
    let ctrl = controller.read(cx);
    let platform = ctrl.frame.platform;
    let mode = ctrl.frame.mode;
    let is_open = ctrl.frame.open;
    let floating = ctrl.frame.floating;
    let shake = ctrl.shake_active && cx.global::<AppStore>().preferences.project.shake_on_haptic;
    let ui_mode = cx.global::<AppStore>().preferences.theme_mode;

    if !is_floating && floating {
        let ctrl_restore = controller.clone();
        return div()
            .w(px(340.))
            .h(px(680.))
            .rounded(px(24.))
            .border_2()
            .border_color(app_border(ui_mode))
            .bg(app_card_bg(ui_mode).opacity(0.5))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_3()
            .p_6()
            .child(
                Icon::new(IconName::PictureInPicture2)
                    .size(px(36.))
                    .text_color(app_muted_text(ui_mode)),
            )
            .child(
                div()
                    .text_sm()
                    .font_weight(gpui_kit::FontWeight::MEDIUM)
                    .text_color(app_muted_text(ui_mode))
                    .child("Opened in Floating Window"),
            )
            .child(
                Button::new(("restore-floating", platform as usize))
                    .outline()
                    .small()
                    .label("Restore Here")
                    .on_click(move |_, window, cx| {
                        ctrl_restore.update(cx, |c, cx| {
                            c.toggle_floating(window, cx);
                        });
                    }),
            )
            .into_any_element();
    }

    let (base_w, base_h) = base_frame_size(platform);
    let fw = base_w * scale;
    let fh = base_h * scale;
    let frame_w = px(fw);
    let frame_h = px(fh);

    let screen_radius = match platform {
        TelegramPlatform::Ios => px(fw * 0.125),
        TelegramPlatform::Android => px(fw * 0.092),
        _ => px(10.0),
    };

    let screen_content = div()
        .relative()
        .size_full()
        .min_h_0()
        .rounded(screen_radius)
        .flex()
        .flex_col()
        .overflow_hidden()
        .child(render_chat_header(project, platform, mode, screen_radius, scale))
        .child(render_chat_wallpaper(platform, mode, screen_radius, cx))
        .when(!is_open, |d| {
            d.child(render_launch_footer(
                controller.clone(),
                project,
                platform,
                mode,
                screen_radius,
            ))
        })
        .when(is_open, |d| {
            d.child(render_mini_app_sheet(
                controller.clone(),
                project,
                platform,
                mode,
                screen_radius,
                scale,
                cx,
            ))
        })
        .when(platform.is_mobile(), |d| {
            d.child(render_status_bar(platform, mode, scale))
        })
        .when_some(
            render_regular_popup(controller.clone(), platform, mode, cx),
            |d, popup| d.child(popup),
        )
        .when_some(
            render_qr_popup(controller.clone(), &ctrl.qr_input, cx),
            |d, qr| d.child(qr),
        )
        .when_some(render_story_popup(controller.clone(), cx), |d, story| {
            d.child(story)
        });

    let images = cx.global::<DeviceFrameImages>();
    let shake_offset = if shake { px(4.) } else { px(0.) };

    match platform {
        TelegramPlatform::Ios => {
            let frame_img = images.iphone.clone();
            div()
                .relative()
                .w(frame_w)
                .h(frame_h)
                .ml(shake_offset)
                .when_some(frame_img, |d, img_data| {
                    d.child(
                        img(ImageSource::Render(img_data))
                            .absolute()
                            .inset_0()
                            .size_full()
                            .object_fit(ObjectFit::Contain),
                    )
                })
                .child(
                    div()
                        .absolute()
                        .top(px(fh * 0.020))
                        .bottom(px(fh * 0.020))
                        .left(px(fw * 0.044))
                        .right(px(fw * 0.044))
                        .rounded(screen_radius)
                        .overflow_hidden()
                        .child(screen_content),
                )
                .child(
                    div()
                        .absolute()
                        .top(px(fh * 0.031))
                        .left(px(fw * 0.356))
                        .w(px(fw * 0.288))
                        .h(px(fh * 0.041))
                        .rounded_full()
                        .bg(hex_to_hsla("#000000"))
                        .border_1()
                        .border_color(Rgba {
                            r: 1.0,
                            g: 1.0,
                            b: 1.0,
                            a: 0.12,
                        }),
                )
                .into_any_element()
        }
        TelegramPlatform::Android => {
            let frame_img = images.android.clone();
            div()
                .relative()
                .w(frame_w)
                .h(frame_h)
                .ml(shake_offset)
                .when_some(frame_img, |d, img_data| {
                    d.child(
                        img(ImageSource::Render(img_data))
                            .absolute()
                            .inset_0()
                            .size_full()
                            .object_fit(ObjectFit::Contain),
                    )
                })
                .child(
                    div()
                        .absolute()
                        .top(px(fh * 0.015))
                        .bottom(px(fh * 0.013))
                        .left(px(fw * 0.029))
                        .right(px(fw * 0.038))
                        .rounded(screen_radius)
                        .overflow_hidden()
                        .child(screen_content),
                )
                .child(
                    div()
                        .absolute()
                        .top(px(fh * 0.031))
                        .left(px(fw * 0.473))
                        .size(px(fw * 0.045))
                        .rounded_full()
                        .bg(hex_to_hsla("#000000"))
                        .border_1()
                        .border_color(Rgba {
                            r: 1.0,
                            g: 1.0,
                            b: 1.0,
                            a: 0.12,
                        }),
                )
                .into_any_element()
        }
        _ => div()
            .relative()
            .w(frame_w)
            .h(frame_h)
            .ml(shake_offset)
            .rounded(screen_radius)
            .border_1()
            .border_color(app_border(ui_mode))
            .shadow_lg()
            .overflow_hidden()
            .child(screen_content)
            .into_any_element(),
    }
}
