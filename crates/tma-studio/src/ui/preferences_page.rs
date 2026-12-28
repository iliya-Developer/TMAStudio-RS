use crate::state::{AppStore, apply_ui_scale_to_window, sync_component_theme};
use crate::ui::colors::{accent_blue, app_border, app_card_bg, app_muted_text, app_text};
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::select::{SearchableVec, Select, SelectEvent, SelectItem, SelectState};
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{IndexPath, Sizable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, SharedString,
    Styled as _, Subscription, Window, div, px,
};
use tma_core::models::{TelegramPlatform, ThemeMode};
use tma_core::viewport::viewport_presets;

#[derive(Clone, Debug, PartialEq, Eq)]
struct ViewportOption {
    label: SharedString,
    width: u32,
}

impl SelectItem for ViewportOption {
    type Value = u32;

    fn title(&self) -> SharedString {
        self.label.clone()
    }

    fn value(&self) -> &Self::Value {
        &self.width
    }
}

pub struct PreferencesPage {
    viewport_selects: Vec<(TelegramPlatform, Entity<SelectState<SearchableVec<ViewportOption>>>)>,
    _subscriptions: Vec<Subscription>,
}

impl PreferencesPage {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut viewport_selects = Vec::new();
        let mut subscriptions = Vec::new();

        for &platform in &TelegramPlatform::ALL_PREFERENCES_ORDER {
            let current_width = cx.global::<AppStore>().preferences.viewport.get(platform);
            let presets = viewport_presets(platform);
            let items: Vec<ViewportOption> = presets
                .iter()
                .map(|p| ViewportOption {
                    label: SharedString::from(format!("{} ({}×{})", p.name, p.width, p.height)),
                    width: p.width,
                })
                .collect();
            let selected_ix = presets
                .iter()
                .position(|p| p.width == current_width)
                .or(Some(0))
                .map(|row| IndexPath::default().row(row));

            let select_state =
                cx.new(|cx| SelectState::new(SearchableVec::new(items), selected_ix, window, cx));

            let sub = cx.subscribe_in(
                &select_state,
                window,
                move |_, _, ev: &SelectEvent<SearchableVec<ViewportOption>>, window, cx| {
                    if let SelectEvent::Confirm(Some(width)) = ev {
                        let store = cx.global_mut::<AppStore>();
                        store.preferences.viewport.set(platform, *width);
                        store.save();
                        let views: Vec<_> = store.project_views.values().cloned().collect();
                        for view in views {
                            view.update(cx, |p, cx| p.sync_all(window, cx));
                        }
                        cx.refresh_windows();
                    }
                },
            );
            subscriptions.push(sub);
            viewport_selects.push((platform, select_state));
        }

        Self {
            viewport_selects,
            _subscriptions: subscriptions,
        }
    }
}

impl Render for PreferencesPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let prefs = cx.global::<AppStore>().preferences.clone();
        let mode = prefs.theme_mode;

        let ui_scales: &[(&str, f64)] = &[
            ("75%", 0.75),
            ("90%", 0.9),
            ("100%", 1.0),
            ("125%", 1.25),
            ("150%", 1.5),
        ];
        let fw_sizes: &[(&str, u32)] = &[
            ("Very Small", 320),
            ("Small", 360),
            ("Normal", 420),
            ("Large", 480),
        ];

        let row_card = |label: &'static str, control: gpui_kit::AnyElement| {
            div()
                .w_full()
                .flex()
                .items_center()
                .justify_between()
                .py_3()
                .px_4()
                .border_b_1()
                .border_color(app_border(mode))
                .child(
                    div()
                        .text_sm()
                        .font_weight(gpui_kit::FontWeight::MEDIUM)
                        .text_color(app_text(mode))
                        .child(label),
                )
                .child(control)
        };

        div()
            .size_full()
            .overflow_y_scrollbar()
            .p_8()
            .flex()
            .flex_col()
            .items_center()
            .child(
                div()
                    .w_full()
                    .max_w(px(760.))
                    .flex()
                    .flex_col()
                    .gap_6()
                    .child(
                        div()
                            .text_2xl()
                            .font_weight(gpui_kit::FontWeight::BOLD)
                            .text_color(app_text(mode))
                            .child("Preferences"),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                    .text_color(app_muted_text(mode))
                                    .child("UI Settings"),
                            )
                            .child(
                                div()
                                    .rounded_xl()
                                    .bg(app_card_bg(mode))
                                    .border_1()
                                    .border_color(app_border(mode))
                                    .overflow_hidden()
                                    .child(row_card(
                                        "Theme Mode",
                                        Switch::new("pref-theme-mode")
                                            .checked(mode == ThemeMode::Dark)
                                            .label("Dark mode")
                                            .on_click(|checked, _, cx| {
                                                let store = cx.global_mut::<AppStore>();
                                                store.preferences.theme_mode = if *checked {
                                                    ThemeMode::Dark
                                                } else {
                                                    ThemeMode::Light
                                                };
                                                store.save();
                                                sync_component_theme(cx);
                                            })
                                            .into_any_element(),
                                    ))
                                    .child(row_card(
                                        "UI Scaling",
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_1()
                                            .children(ui_scales.iter().enumerate().map(
                                                |(idx, &(title, val))| {
                                                    let active =
                                                        (prefs.ui.scale - val).abs() < 0.01;
                                                    let mut btn = Button::new(("pref-scale", idx))
                                                        .small()
                                                        .label(title)
                                                        .on_click(move |_, window, cx| {
                                                            {
                                                                let store =
                                                                    cx.global_mut::<AppStore>();
                                                                store.preferences.ui.scale = val;
                                                                store.save();
                                                            }
                                                            apply_ui_scale_to_window(window, cx);
                                                            cx.refresh_windows();
                                                        });
                                                    if active {
                                                        btn = btn.primary().bg(accent_blue());
                                                    } else {
                                                        btn = btn.outline();
                                                    }
                                                    btn
                                                },
                                            ))
                                            .into_any_element(),
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                    .text_color(app_muted_text(mode))
                                    .child("Project Settings"),
                            )
                            .child(
                                div()
                                    .rounded_xl()
                                    .bg(app_card_bg(mode))
                                    .border_1()
                                    .border_color(app_border(mode))
                                    .overflow_hidden()
                                    .child(row_card(
                                        "Haptic Feedback",
                                        Switch::new("pref-shake-haptic")
                                            .checked(prefs.project.shake_on_haptic)
                                            .label("Shake On Haptic")
                                            .on_click(|checked, _, cx| {
                                                let store = cx.global_mut::<AppStore>();
                                                store.preferences.project.shake_on_haptic =
                                                    *checked;
                                                store.save();
                                                cx.refresh_windows();
                                            })
                                            .into_any_element(),
                                    ))
                                    .when(cfg!(target_os = "macos"), |card| {
                                        card.child(row_card(
                                            "macOS Haptic",
                                            Switch::new("pref-macos-vibrate")
                                                .checked(prefs.project.macos_vibrate_on_haptic)
                                                .label("Vibrate On Haptic")
                                                .on_click(|checked, _, cx| {
                                                    let store = cx.global_mut::<AppStore>();
                                                    store
                                                        .preferences
                                                        .project
                                                        .macos_vibrate_on_haptic = *checked;
                                                    store.save();
                                                    cx.refresh_windows();
                                                })
                                                .into_any_element(),
                                        ))
                                    })
                                    .child(row_card(
                                        "Floating Window Mode",
                                        Switch::new("pref-fw-ontop")
                                            .checked(prefs.project.floating_window_on_top)
                                            .label("Always On Top")
                                            .on_click(|checked, _, cx| {
                                                let store = cx.global_mut::<AppStore>();
                                                store.preferences.project.floating_window_on_top =
                                                    *checked;
                                                store.save();
                                                cx.refresh_windows();
                                            })
                                            .into_any_element(),
                                    ))
                                    .child(row_card(
                                        "Floating Window Size",
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_1()
                                            .children(fw_sizes.iter().enumerate().map(
                                                |(idx, &(title, val))| {
                                                    let active =
                                                        prefs.project.floating_window_size == val;
                                                    let mut btn = Button::new(("pref-fw-size", idx))
                                                        .small()
                                                        .label(title)
                                                        .on_click(move |_, _, cx| {
                                                            let store = cx.global_mut::<AppStore>();
                                                            store
                                                                .preferences
                                                                .project
                                                                .floating_window_size = val;
                                                            store.save();
                                                            cx.refresh_windows();
                                                        });
                                                    if active {
                                                        btn = btn.primary().bg(accent_blue());
                                                    } else {
                                                        btn = btn.outline();
                                                    }
                                                    btn
                                                },
                                            ))
                                            .into_any_element(),
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                    .text_color(app_muted_text(mode))
                                    .child("Viewport Settings"),
                            )
                            .child(
                                div()
                                    .rounded_xl()
                                    .bg(app_card_bg(mode))
                                    .border_1()
                                    .border_color(app_border(mode))
                                    .overflow_hidden()
                                    .children(self.viewport_selects.iter().map(
                                        |(platform, select_state)| {
                                            let label =
                                                format!("{} Viewport", platform.display_name());
                                            div()
                                                .w_full()
                                                .flex()
                                                .items_center()
                                                .justify_between()
                                                .py_3()
                                                .px_4()
                                                .border_b_1()
                                                .border_color(app_border(mode))
                                                .child(
                                                    div()
                                                        .text_sm()
                                                        .font_weight(gpui_kit::FontWeight::MEDIUM)
                                                        .text_color(app_text(mode))
                                                        .child(label),
                                                )
                                                .child(
                                                    div()
                                                        .w(px(260.))
                                                        .child(Select::new(select_state)),
                                                )
                                        },
                                    )),
                            ),
                    ),
            )
            .into_any_element()
    }
}
