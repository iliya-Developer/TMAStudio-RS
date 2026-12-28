use crate::assets::tray_icon_rgba;
use crate::state::{
    AppStore, apply_ui_scale_to_window, sync_all_webview_visibility,
};
use crate::ui::colors::{
    accent_blue, app_bg, app_border, app_card_bg, app_muted_text, app_text, hex_to_hsla,
    platform_icon,
};
use crate::ui::dialogs::{
    end_modal, open_create_project_dialog, open_create_user_dialog, open_remove_user_dialog,
    user_display_name,
};
use crate::ui::preferences_page::PreferencesPage;
use crate::ui::project_page::ProjectPage;
use crate::ui::projects_page::render_projects_page;
use crate::ui::titlebar::render_titlebar;
use crate::ui::{
    CloseActiveTab, CloseModal, MoreMenuClose, MoreMenuReload, MoreMenuSettings, NewProject,
    NewUser, NextTab, OpenPreferences, PrevTab, ToggleSidebar,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::select::{
    SearchableVec, Select, SelectEvent, SelectItem, SelectState,
};
use gpui_kit::component::{Disableable as _, Icon, IndexPath, Sizable as _, TitleBar, WindowExt as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, AnyWindowHandle, App, AppContext as _, Context, Entity, FocusHandle, Focusable,
    InteractiveElement as _, IntoElement, MouseButton, ParentElement as _, Render, Rgba,
    SharedString, StatefulInteractiveElement as _, Styled as _, Subscription, TitlebarOptions,
    Window, WindowBounds, WindowDecorations, WindowKind, WindowOptions, div, px, size,
};
use tma_core::models::{ActiveUser, TelegramPlatform};
use tray_icon::menu::{Menu as TrayMenu, MenuEvent as TrayMenuEvent, MenuItem as TrayMenuItem};
use tray_icon::{Icon as TrayIconImage, TrayIconBuilder, TrayIconEvent};

const GH_REPO_URL: &str = "https://github.com/iliya-Developer/TMAStudio-RS";

#[derive(Clone, Debug, PartialEq, Eq)]
struct UserOption {
    label: SharedString,
    user_id: Option<i64>,
}

impl SelectItem for UserOption {
    type Value = Option<i64>;

    fn title(&self) -> SharedString {
        self.label.clone()
    }

    fn value(&self) -> &Self::Value {
        &self.user_id
    }
}

pub struct MainWindow {
    focus_handle: FocusHandle,
    user_select: Entity<SelectState<SearchableVec<UserOption>>>,
    preferences_page: Option<Entity<PreferencesPage>>,
    last_user_signature: (usize, Option<i64>),
    _subscriptions: Vec<Subscription>,
}

impl Focusable for MainWindow {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl MainWindow {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        apply_ui_scale_to_window(window, cx);
        let focus_handle = cx.focus_handle();
        focus_handle.focus(window, cx);

        let (items, selected_ix, sig) = build_user_options(cx);
        let user_select =
            cx.new(|cx| SelectState::new(SearchableVec::new(items), selected_ix, window, cx));

        let sub = cx.subscribe_in(
            &user_select,
            window,
            |_, _, ev: &SelectEvent<SearchableVec<UserOption>>, window, cx| {
                if let SelectEvent::Confirm(Some(selected_uid)) = ev {
                    let views: Vec<_> = {
                        let store = cx.global_mut::<AppStore>();
                        store.preferences.users.active = match selected_uid {
                            Some(id) => ActiveUser::Id(*id),
                            None => ActiveUser::None("none".to_string()),
                        };
                        store.save();
                        store.project_views.values().cloned().collect()
                    };
                    for view in views {
                        view.update(cx, |p, cx| p.sync_all(window, cx));
                    }
                    cx.refresh_windows();
                }
            },
        );

        window.on_window_should_close(cx, |window, cx| {
            let has_floating = !cx.global::<AppStore>().floating_windows.is_empty();
            if has_floating {
                ensure_tray_icon(cx);
                window.minimize_window();
                false
            } else {
                cx.quit();
                true
            }
        });

        Self {
            focus_handle,
            user_select,
            preferences_page: None,
            last_user_signature: sig,
            _subscriptions: vec![sub],
        }
    }

    fn sync_user_select(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (items, selected_ix, sig) = build_user_options(cx);
        if sig != self.last_user_signature {
            self.last_user_signature = sig;
            self.user_select.update(cx, |sel, cx| {
                sel.set_items(SearchableVec::new(items), window, cx);
                sel.set_selected_index(selected_ix, window, cx);
            });
        }
    }

    fn ensure_active_page(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let active_tab = cx.global::<AppStore>().active_tab.clone();
        if active_tab == "projects" {
            return render_projects_page(cx).into_any_element();
        }
        if active_tab == "preferences" {
            let page = self
                .preferences_page
                .get_or_insert_with(|| cx.new(|cx| PreferencesPage::new(window, cx)))
                .clone();
            return page.into_any_element();
        }
        if let Some(project_id) = active_tab.strip_prefix("project-") {
            let pid = project_id.to_string();
            let existing = cx.global::<AppStore>().project_views.get(&pid).cloned();
            let page = match existing {
                Some(p) => p,
                None => {
                    let created = cx.new(|cx| ProjectPage::new(pid.clone(), window, cx));
                    cx.global_mut::<AppStore>()
                        .project_views
                        .insert(pid, created.clone());
                    created
                }
            };
            return page.into_any_element();
        }
        render_projects_page(cx).into_any_element()
    }
}

fn build_user_options(cx: &App) -> (Vec<UserOption>, Option<IndexPath>, (usize, Option<i64>)) {
    let store = cx.global::<AppStore>();
    let users = &store.preferences.users.users;
    let active_id = store.preferences.users.active.as_id();

    let mut items = vec![UserOption {
        label: SharedString::from("Guest (Default)"),
        user_id: None,
    }];
    let mut selected_row = 0usize;
    for (idx, user) in users.iter().enumerate() {
        if active_id == Some(user.id) {
            selected_row = idx + 1;
        }
        let label = match &user.username {
            Some(un) if !un.is_empty() => format!("{} (@{un})", user_display_name(user)),
            _ => user_display_name(user),
        };
        items.push(UserOption {
            label: SharedString::from(label),
            user_id: Some(user.id),
        });
    }
    (
        items,
        Some(IndexPath::default().row(selected_row)),
        (users.len(), active_id),
    )
}

fn ensure_tray_icon(cx: &mut App) {
    if cx.global::<AppStore>().tray_icon.is_some() {
        return;
    }
    let Some((rgba, w, h)) = tray_icon_rgba() else {
        return;
    };
    let Ok(icon) = TrayIconImage::from_rgba(rgba, w, h) else {
        return;
    };

    let menu = TrayMenu::new();
    let show_item = TrayMenuItem::with_id("show", "Show TMA Studio", true, None);
    let quit_item = TrayMenuItem::with_id("quit", "Quit", true, None);
    let _ = menu.append(&show_item);
    let _ = menu.append(&quit_item);

    if let Ok(tray) = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip("TMA Studio")
        .with_icon(icon)
        .build()
    {
        cx.global_mut::<AppStore>().tray_icon = Some(tray);
        cx.spawn(async move |cx| {
            loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(120))
                    .await;
                let mut should_show = false;
                let mut should_quit = false;
                while let Ok(ev) = TrayMenuEvent::receiver().try_recv() {
                    if ev.id.0 == "show" {
                        should_show = true;
                    } else if ev.id.0 == "quit" {
                        should_quit = true;
                    }
                }
                while let Ok(ev) = TrayIconEvent::receiver().try_recv() {
                    if matches!(ev, TrayIconEvent::Click { .. } | TrayIconEvent::DoubleClick { .. }) {
                        should_show = true;
                    }
                }
                if should_quit {
                    let _ = cx.update(|cx| cx.quit());
                    break;
                }
                if should_show {
                    let _ = cx.update(|cx| {
                        if let Some(main_win) = cx.global::<AppStore>().main_window {
                            let _ = main_win.update(cx, |_, win, _| win.activate_window());
                        }
                    });
                }
            }
        })
        .detach();
    }
}

impl Render for MainWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !window.has_active_dialog(cx) && cx.global::<AppStore>().modal_open_count > 0 {
            cx.spawn(async move |_, cx| {
                let _ = cx.update(|cx| {
                    if cx.has_global::<AppStore>() {
                        let store = cx.global_mut::<AppStore>();
                        if store.modal_open_count > 0 {
                            store.modal_open_count = 0;
                            sync_all_webview_visibility(cx);
                            cx.refresh_windows();
                        }
                    }
                });
            })
            .detach();
        }
        self.sync_user_select(window, cx);
        let active_page = self.ensure_active_page(window, cx);

        let (mode, stars, tabs, active_tab, sidebar_visible, active_project, active_uid) = {
            let store = cx.global::<AppStore>();
            (
                store.preferences.theme_mode,
                store.github_stars,
                store.tabs.clone(),
                store.active_tab.clone(),
                store.preferences.ui.sidebar.visible,
                store
                    .active_project_id()
                    .and_then(|id| store.find_project(id).cloned()),
                store.preferences.users.active.as_id(),
            )
        };

        let star_text = stars.map(|n| n.to_string());

        div()
            .track_focus(&self.focus_handle)
            .flex()
            .flex_col()
            .size_full()
            .bg(app_bg(mode))
            .text_color(app_text(mode))
            .on_action(|_: &NewProject, window, cx| {
                open_create_project_dialog(window, cx);
            })
            .on_action(|_: &NewUser, window, cx| {
                open_create_user_dialog(window, cx);
            })
            .on_action(|_: &CloseActiveTab, _, cx| {
                let active = cx.global::<AppStore>().active_tab.clone();
                if let Some(removed) = cx.global_mut::<AppStore>().close_tab(&active) {
                    removed.update(cx, |p, cx| p.destroy_all_webviews(cx));
                }
                sync_all_webview_visibility(cx);
                cx.refresh_windows();
            })
            .on_action(|_: &ToggleSidebar, _, cx| {
                let store = cx.global_mut::<AppStore>();
                store.preferences.ui.sidebar.visible = !store.preferences.ui.sidebar.visible;
                store.save();
                cx.refresh_windows();
            })
            .on_action(|_: &OpenPreferences, _, cx| {
                cx.global_mut::<AppStore>().open_preferences_tab();
                sync_all_webview_visibility(cx);
                cx.refresh_windows();
            })
            .on_action(|_: &NextTab, _, cx| {
                cx.global_mut::<AppStore>().switch_tab_relative(1);
                sync_all_webview_visibility(cx);
                cx.refresh_windows();
            })
            .on_action(|_: &PrevTab, _, cx| {
                cx.global_mut::<AppStore>().switch_tab_relative(-1);
                sync_all_webview_visibility(cx);
                cx.refresh_windows();
            })
            .on_action(|_: &CloseModal, window, cx| {
                if window.has_active_dialog(cx) {
                    window.close_dialog(cx);
                    end_modal(cx);
                }
            })
            .on_action(|_: &MoreMenuSettings, _, cx| {
                if let Some(target) = cx.global::<AppStore>().more_menu_target.clone() {
                    target
                        .read(cx)
                        .emit_event("settings_button_pressed", serde_json::json!({}), cx);
                }
            })
            .on_action(|_: &MoreMenuReload, window, cx| {
                if let Some(target) = cx.global::<AppStore>().more_menu_target.clone() {
                    target.update(cx, |c, cx| c.reload(window, cx));
                }
            })
            .on_action(|_: &MoreMenuClose, window, cx| {
                if let Some(target) = cx.global::<AppStore>().more_menu_target.clone() {
                    target.update(cx, |c, cx| c.request_close(window, cx));
                }
            })
            .child(render_titlebar(
                "TMA Studio",
                true,
                Some(Box::new(|window, cx| {
                    let has_floating = !cx.global::<AppStore>().floating_windows.is_empty();
                    if has_floating {
                        ensure_tray_icon(cx);
                        window.minimize_window();
                    } else {
                        cx.quit();
                    }
                })),
                cx,
            ))
            .child(
                // Header (#header-main)
                div()
                    .w_full()
                    .h(px(52.))
                    .px_4()
                    .bg(app_card_bg(mode))
                    .border_b_1()
                    .border_color(app_border(mode))
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(
                                Icon::new(IconName::TabletSmartphone)
                                    .size(px(24.))
                                    .text_color(accent_blue()),
                            )
                            .child(
                                div()
                                    .id("gh-star-btn")
                                    .flex()
                                    .items_center()
                                    .rounded_md()
                                    .border_1()
                                    .border_color(app_border(mode))
                                    .overflow_hidden()
                                    .cursor_pointer()
                                    .hover(|s| s.border_color(accent_blue()))
                                    .on_click(|_, _, cx| {
                                        cx.open_url(GH_REPO_URL);
                                    })
                                    .child(
                                        div()
                                            .px_2p5()
                                            .py_1()
                                            .flex()
                                            .items_center()
                                            .gap_1p5()
                                            .text_xs()
                                            .font_weight(gpui_kit::FontWeight::MEDIUM)
                                            .child(Icon::new(IconName::Github).size(px(14.)))
                                            .child("Star"),
                                    )
                                    .when_some(star_text, |btn, count| {
                                        btn.child(
                                            div()
                                                .px_2()
                                                .py_1()
                                                .border_l_1()
                                                .border_color(app_border(mode))
                                                .text_xs()
                                                .text_color(app_muted_text(mode))
                                                .child(count),
                                        )
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .when_some(active_project, |row, project| {
                                let active_plats = project.active_platforms();
                                let pid = project.id.clone();
                                row.children(
                                    TelegramPlatform::ALL_PROJECT_ORDER
                                        .iter()
                                        .enumerate()
                                        .map(|(idx, &plat)| {
                                            let is_active = active_plats.contains(&plat);
                                            let is_disabled = (is_active && active_plats.len() < 2)
                                                || (!is_active && active_plats.len() > 2);
                                            let pid_click = pid.clone();
                                            Button::new(("plat-toggle", idx))
                                                .small()
                                                .when(is_active, |b| b.primary())
                                                .when(!is_active, |b| b.outline())
                                                .disabled(is_disabled)
                                                .icon(Icon::new(platform_icon(plat)).size(px(15.)))
                                                .tooltip(plat.display_name())
                                                .on_click(move |_, window, cx| {
                                                    let page_opt = {
                                                        let store = cx.global_mut::<AppStore>();
                                                        if let Some(proj) =
                                                            store.find_project_mut(&pid_click)
                                                        {
                                                            let mut list = proj.active_platforms();
                                                            if list.contains(&plat) {
                                                                if list.len() > 1 {
                                                                    list.retain(|&p| p != plat);
                                                                }
                                                            } else if list.len() < 3 {
                                                                list.push(plat);
                                                            }
                                                            proj.platforms = Some(list);
                                                            store.save();
                                                        }
                                                        store.project_views.get(&pid_click).cloned()
                                                    };
                                                    if let Some(page) = page_opt {
                                                        page.update(cx, |p, cx| {
                                                            p.sync_all(window, cx);
                                                        });
                                                    }
                                                    cx.refresh_windows();
                                                })
                                        }),
                                )
                            }),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(div().w(px(210.)).child(Select::new(&self.user_select)))
                            .when_some(active_uid, |row, uid| {
                                row.child(
                                    Button::new("delete-active-user")
                                        .ghost()
                                        .small()
                                        .icon(
                                            Icon::new(IconName::Trash)
                                                .size(px(14.))
                                                .text_color(hex_to_hsla("#ff3b30")),
                                        )
                                        .tooltip("Delete Selected User")
                                        .on_click(move |_, window, cx| {
                                            open_remove_user_dialog(uid, window, cx);
                                        }),
                                )
                            }),
                    ),
            )
            .child(
                // Main body: Sidebar + Tabbar/Content
                div()
                    .flex_1()
                    .min_h(px(0.))
                    .flex()
                    .when(sidebar_visible, |body| {
                        body.child(
                            div()
                                .w(px(176.))
                                .h_full()
                                .bg(app_card_bg(mode))
                                .border_r_1()
                                .border_color(app_border(mode))
                                .p_3()
                                .flex()
                                .flex_col()
                                .justify_between()
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap_2()
                                        .child(
                                            Button::new("sidebar-new-project")
                                                .outline()
                                                .w_full()
                                                .icon(Icon::new(IconName::Plus).size(px(15.)))
                                                .label("New Project")
                                                .on_click(|_, window, cx| {
                                                    open_create_project_dialog(window, cx);
                                                }),
                                        )
                                        .child(
                                            Button::new("sidebar-new-user")
                                                .outline()
                                                .w_full()
                                                .icon(Icon::new(IconName::UserPlus).size(px(15.)))
                                                .label("New User")
                                                .on_click(|_, window, cx| {
                                                    open_create_user_dialog(window, cx);
                                                }),
                                        ),
                                )
                                .child(
                                    Button::new("sidebar-collapse")
                                        .ghost()
                                        .small()
                                        .icon(Icon::new(IconName::PanelLeftClose).size(px(16.)))
                                        .label("Hide Sidebar")
                                        .on_click(|_, _, cx| {
                                            let store = cx.global_mut::<AppStore>();
                                            store.preferences.ui.sidebar.visible = false;
                                            store.save();
                                            cx.refresh_windows();
                                        }),
                                ),
                        )
                    })
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .h_full()
                            .flex()
                            .flex_col()
                            .child(
                                // Tabbar (#tabbar-main)
                                div()
                                    .w_full()
                                    .h(px(38.))
                                    .px_2()
                                    .bg(app_card_bg(mode))
                                    .border_b_1()
                                    .border_color(app_border(mode))
                                    .flex()
                                    .items_center()
                                    .gap_1()
                                    .overflow_hidden()
                                    .children(tabs.into_iter().enumerate().map(|(idx, tab)| {
                                        let is_active = tab.id == active_tab;
                                        let tid_select = tab.id.clone();
                                        let tid_mid = tab.id.clone();
                                        let tid_close = tab.id.clone();
                                        let closable = tab.closable;

                                        div()
                                            .id(("tab-item", idx))
                                            .h(px(30.))
                                            .px_3()
                                            .rounded_md()
                                            .flex()
                                            .items_center()
                                            .gap_2()
                                            .cursor_pointer()
                                            .bg(if is_active {
                                                accent_blue().opacity(0.14)
                                            } else {
                                                Rgba {
                                                    r: 0.0,
                                                    g: 0.0,
                                                    b: 0.0,
                                                    a: 0.0,
                                                }
                                                .into()
                                            })
                                            .border_1()
                                            .border_color(if is_active {
                                                accent_blue().opacity(0.45)
                                            } else {
                                                Rgba {
                                                    r: 0.0,
                                                    g: 0.0,
                                                    b: 0.0,
                                                    a: 0.0,
                                                }
                                                .into()
                                            })
                                            .hover(|s| {
                                                s.bg(Rgba {
                                                    r: 0.5,
                                                    g: 0.5,
                                                    b: 0.5,
                                                    a: 0.1,
                                                })
                                            })
                                            .on_click(move |_, _, cx| {
                                                cx.global_mut::<AppStore>().active_tab =
                                                    tid_select.clone();
                                                sync_all_webview_visibility(cx);
                                                cx.refresh_windows();
                                            })
                                            .on_mouse_up(MouseButton::Middle, move |_, _, cx| {
                                                if closable {
                                                    if let Some(removed) = cx
                                                        .global_mut::<AppStore>()
                                                        .close_tab(&tid_mid)
                                                    {
                                                        removed.update(cx, |p, cx| {
                                                            p.destroy_all_webviews(cx)
                                                        });
                                                    }
                                                    sync_all_webview_visibility(cx);
                                                    cx.refresh_windows();
                                                }
                                            })
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_weight(if is_active {
                                                        gpui_kit::FontWeight::SEMIBOLD
                                                    } else {
                                                        gpui_kit::FontWeight::NORMAL
                                                    })
                                                    .text_color(if is_active {
                                                        accent_blue()
                                                    } else {
                                                        app_text(mode)
                                                    })
                                                    .max_w(px(160.))
                                                    .truncate()
                                                    .child(tab.title),
                                            )
                                            .when(closable, |t| {
                                                t.child(
                                                    div()
                                                        .id(("tab-close", idx))
                                                        .p_0p5()
                                                        .rounded_sm()
                                                        .hover(|s| {
                                                            s.bg(Rgba {
                                                                r: 0.5,
                                                                g: 0.5,
                                                                b: 0.5,
                                                                a: 0.2,
                                                            })
                                                        })
                                                        .on_click(move |_, _, cx| {
                                                            cx.stop_propagation();
                                                            if let Some(removed) = cx
                                                                .global_mut::<AppStore>()
                                                                .close_tab(&tid_close)
                                                            {
                                                                removed.update(cx, |p, cx| {
                                                                    p.destroy_all_webviews(cx)
                                                                });
                                                            }
                                                            sync_all_webview_visibility(cx);
                                                            cx.refresh_windows();
                                                        })
                                                        .child(
                                                            Icon::new(IconName::X)
                                                                .size(px(12.))
                                                                .text_color(app_muted_text(mode)),
                                                        ),
                                                )
                                            })
                                    })),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_h(px(0.))
                                    .w_full()
                                    .overflow_hidden()
                                    .child(active_page),
                            ),
                    ),
            )
            .child(
                // Footer (#footer-main)
                div()
                    .w_full()
                    .h(px(36.))
                    .px_4()
                    .bg(app_card_bg(mode))
                    .border_t_1()
                    .border_color(app_border(mode))
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .when(!sidebar_visible, |row| {
                                row.child(
                                    Button::new("footer-expand-sidebar")
                                        .ghost()
                                        .xsmall()
                                        .icon(Icon::new(IconName::PanelLeftOpen).size(px(15.)))
                                        .tooltip("Show Sidebar")
                                        .on_click(|_, _, cx| {
                                            let store = cx.global_mut::<AppStore>();
                                            store.preferences.ui.sidebar.visible = true;
                                            store.save();
                                            cx.refresh_windows();
                                        }),
                                )
                            })
                            .child(
                                Button::new("footer-preferences")
                                    .ghost()
                                    .xsmall()
                                    .icon(Icon::new(IconName::Settings).size(px(14.)))
                                    .label("Preferences")
                                    .on_click(|_, _, cx| {
                                        cx.global_mut::<AppStore>().open_preferences_tab();
                                        sync_all_webview_visibility(cx);
                                        cx.refresh_windows();
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .text_xs()
                            .text_color(app_muted_text(mode))
                            .child("Made with")
                            .child(
                                Icon::new(IconName::Heart)
                                    .size(px(12.))
                                    .text_color(hex_to_hsla("#e53935")),
                            )
                            .child(format!(
                                "by iliya-Developer | Version: {}",
                                env!("CARGO_PKG_VERSION")
                            )),
                    ),
            )
    }
}

pub fn open_main_window(cx: &mut App) {
    open_main_window_replacing(None, cx);
}

pub fn open_main_window_replacing(replace_window: Option<AnyWindowHandle>, cx: &mut App) {
    let bounds = WindowBounds::centered(None, size(px(1440.), px(900.)), cx);
    let mut options = WindowOptions {
        window_bounds: Some(bounds),
        window_min_size: Some(size(px(1024.), px(720.))),
        is_resizable: true,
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

    let task = gpui_kit::open_window(options, cx, |window, cx| {
        cx.new(|cx| MainWindow::new(window, cx))
    });

    cx.spawn(async move |cx| {
        if let Ok((handle, _)) = task.await {
            let _ = cx.update(|cx| {
                if cx.has_global::<AppStore>() {
                    let store = cx.global_mut::<AppStore>();
                    store.main_window = Some(handle);
                    store.welcome_window = None;
                }
                if let Some(old) = replace_window {
                    let _ = old.update(cx, |_, win, _| win.remove_window());
                }
            });
        }
    })
    .detach();
}
