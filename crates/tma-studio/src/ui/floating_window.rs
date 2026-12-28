use crate::state::{AppStore, apply_ui_scale_to_window};
use crate::ui::colors::{app_border, app_card_bg, app_text};
use crate::ui::device_frames::{base_frame_size, render_header_widget, render_viewport_frame};
use crate::ui::viewport::ViewportController;
use crate::ui::{MoreMenuClose, MoreMenuReload, MoreMenuSettings};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{Icon, Sizable as _};
use gpui_kit::{
    App, AppContext as _, Context, Entity, InteractiveElement as _, IntoElement,
    ParentElement as _, Styled as _, Window, WindowBackgroundAppearance, WindowBounds,
    WindowControlArea, WindowDecorations, WindowKind, WindowOptions, div, px, size,
};
use tma_core::models::TelegramPlatform;

pub struct FloatingWindowView {
    pub project_id: String,
    pub platform: TelegramPlatform,
    pub controller: Entity<ViewportController>,
    sync_scheduled: bool,
}

impl FloatingWindowView {
    pub fn new(
        project_id: String,
        platform: TelegramPlatform,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        apply_ui_scale_to_window(window, cx);
        let pid = project_id.clone();
        let controller = cx.new(|cx| ViewportController::new(pid, platform, true, window, cx));

        let pid_close = project_id.clone();
        window.on_window_should_close(cx, move |_, cx| {
            cleanup_floating_state(&pid_close, platform, cx);
            true
        });

        let mut view = Self {
            project_id,
            platform,
            controller,
            sync_scheduled: false,
        };
        view.schedule_sync(window, cx);
        view
    }

    fn schedule_sync(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.sync_scheduled {
            return;
        }
        self.sync_scheduled = true;
        let win_handle = window.window_handle();
        cx.spawn(async move |this, cx| {
            let _ = cx.update_window(win_handle, |_, window, cx| {
                let _ = this.update(cx, |view, cx| {
                    view.sync_scheduled = false;
                    view.controller.update(cx, |ctrl, cx| {
                        ctrl.sync_from_store(window, cx);
                    });
                    cx.notify();
                });
            });
        })
        .detach();
    }
}

fn cleanup_floating_state(project_id: &str, platform: TelegramPlatform, cx: &mut App) {
    let page_entity = {
        let store = cx.global_mut::<AppStore>();
        store.floating_windows.remove(&(project_id.to_string(), platform));
        store.floating_views.remove(&(project_id.to_string(), platform));
        if let Some(proj) = store.find_project_mut(project_id) {
            proj.settings.get_mut(platform).floating = false;
        }
        store.save();
        store.project_views.get(project_id).cloned()
    };
    if let Some(page) = page_entity {
        if let Some(main_win) = cx.global::<AppStore>().main_window {
            let _ = main_win.update(cx, |_, window, cx| {
                page.update(cx, |p, cx| p.sync_all(window, cx));
            });
        }
    }
    cx.refresh_windows();
}

impl gpui_kit::Render for FloatingWindowView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (mode, project_opt) = {
            let store = cx.global::<AppStore>();
            (
                store.preferences.theme_mode,
                store.find_project(&self.project_id).cloned(),
            )
        };
        let Some(project) = project_opt else {
            return div().into_any_element();
        };

        if self.controller.read(cx).needs_sync(cx) {
            self.schedule_sync(window, cx);
        }

        let pid_close = self.project_id.clone();
        let plat = self.platform;

        div()
            .flex()
            .flex_col()
            .size_full()
            .rounded(px(14.))
            .bg(app_card_bg(mode))
            .border_1()
            .border_color(app_border(mode))
            .overflow_hidden()
            .on_action(|_: &MoreMenuSettings, _, cx| {
                if let Some(target) = cx.global::<AppStore>().more_menu_target.clone() {
                    target.read(cx).emit_event("settings_button_pressed", serde_json::json!({}), cx);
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
            .child(
                div()
                    .h(px(30.))
                    .w_full()
                    .px_3()
                    .flex()
                    .items_center()
                    .justify_between()
                    .border_b_1()
                    .border_color(app_border(mode))
                    .window_control_area(WindowControlArea::Drag)
                    .child(
                        div()
                            .text_xs()
                            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                            .text_color(app_text(mode))
                            .child(format!("{} — {}", project.name, plat.display_name())),
                    )
                    .child(
                        Button::new("floating-close-btn")
                            .ghost()
                            .xsmall()
                            .icon(Icon::new(IconName::X).size(px(14.)))
                            .on_click(move |_, window, cx| {
                                cleanup_floating_state(&pid_close, plat, cx);
                                window.remove_window();
                            }),
                    ),
            )
            .child({
                let vp = window.viewport_size();
                let (bw, bh) = base_frame_size(plat);
                let scale = ((f32::from(vp.width) - 24.0) / bw)
                    .min((f32::from(vp.height) - 84.0) / bh)
                    .clamp(0.45, 1.0);
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .p_2()
                    .gap_1()
                    .child(render_header_widget(self.controller.clone(), true, cx))
                    .child(render_viewport_frame(
                        self.controller.clone(),
                        &project,
                        true,
                        scale,
                        cx,
                    ))
            })
            .into_any_element()
    }
}

pub fn open_floating_window(project_id: String, platform: TelegramPlatform, cx: &mut App) {
    let key = (project_id.clone(), platform);
    if let Some(existing) = cx.global::<AppStore>().floating_windows.get(&key).copied() {
        let _ = existing.update(cx, |_, win, _| win.activate_window());
        return;
    }

    let (fw_size, on_top) = {
        let p = &cx.global::<AppStore>().preferences.project;
        (p.floating_window_size as f32, p.floating_window_on_top)
    };
    let width = fw_size.max(320.0);
    let height = (width * 2.15).max(720.0);
    let bounds = WindowBounds::centered(None, size(px(width), px(height)), cx);

    let options = WindowOptions {
        window_bounds: Some(bounds),
        is_resizable: false,
        is_minimizable: true,
        kind: if on_top {
            WindowKind::Floating
        } else {
            WindowKind::Normal
        },
        window_background: WindowBackgroundAppearance::Transparent,
        window_decorations: Some(WindowDecorations::Client),
        titlebar: None,
        app_id: Some("studio.tma".to_string()),
        icon: crate::assets::window_icon_rgba(),
        ..Default::default()
    };

    let pid = project_id.clone();
    let task = gpui_kit::open_window(options, cx, move |window, cx| {
        cx.new(|cx| FloatingWindowView::new(pid, platform, window, cx))
    });

    cx.spawn(async move |cx| {
        if let Ok((handle, view)) = task.await {
            let _ = cx.update(|cx| {
                if cx.has_global::<AppStore>() {
                    let store = cx.global_mut::<AppStore>();
                    store.floating_windows.insert(key.clone(), handle);
                    store.floating_views.insert(key, view);
                }
            });
        }
    })
    .detach();
}

pub fn close_floating_window(project_id: &str, platform: TelegramPlatform, cx: &mut App) {
    let key = (project_id.to_string(), platform);
    let handle = {
        let store = cx.global_mut::<AppStore>();
        store.floating_views.remove(&key);
        store.floating_windows.remove(&key)
    };
    if let Some(h) = handle {
        let _ = h.update(cx, |_, win, _| win.remove_window());
    }
}
