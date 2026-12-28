use crate::state::AppStore;
use crate::ui::colors::{app_border, app_card_bg, app_text};
use crate::ui::device_frames::{base_frame_size, render_header_widget, render_viewport_frame};
use crate::ui::viewport::ViewportController;
use gpui_kit::{
    App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _,
    Window, div,
};
use std::collections::HashMap;
use tma_core::models::TelegramPlatform;

pub struct ProjectPage {
    pub project_id: String,
    pub viewports: HashMap<TelegramPlatform, Entity<ViewportController>>,
    pub is_tab_active: bool,
    sync_scheduled: bool,
}

impl ProjectPage {
    pub fn new(project_id: String, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let active_platforms = cx
            .global::<AppStore>()
            .find_project(&project_id)
            .map(|p| p.active_platforms())
            .unwrap_or_default();
        let mut viewports = HashMap::new();
        for &plat in &active_platforms {
            let pid = project_id.clone();
            let ctrl = cx.new(|cx| ViewportController::new(pid, plat, false, window, cx));
            viewports.insert(plat, ctrl);
        }

        let mut page = Self {
            project_id,
            viewports,
            is_tab_active: true,
            sync_scheduled: false,
        };
        page.schedule_sync(window, cx);
        page
    }

    fn schedule_sync(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.sync_scheduled {
            return;
        }
        self.sync_scheduled = true;
        let win_handle = window.window_handle();
        cx.spawn(async move |this, cx| {
            let _ = cx.update_window(win_handle, |_, window, cx| {
                let _ = this.update(cx, |page, cx| {
                    page.sync_scheduled = false;
                    page.ensure_viewports(window, cx);
                    cx.notify();
                });
            });
        })
        .detach();
    }

    fn needs_viewport_sync(&self, active_platforms: &[TelegramPlatform], cx: &App) -> bool {
        if self.viewports.len() != active_platforms.len() {
            return true;
        }
        for &plat in active_platforms {
            let Some(ctrl) = self.viewports.get(&plat) else {
                return true;
            };
            let c = ctrl.read(cx);
            if c.is_tab_active != self.is_tab_active || c.needs_sync(cx) {
                return true;
            }
        }
        false
    }

    pub fn set_tab_active(&mut self, active: bool, cx: &mut App) {
        self.is_tab_active = active;
        for ctrl in self.viewports.values() {
            ctrl.update(cx, |c, cx| {
                c.is_tab_active = active;
                c.sync_webview_visibility(cx);
            });
        }
    }

    pub fn sync_all(&mut self, window: &mut Window, cx: &mut App) {
        for ctrl in self.viewports.values() {
            ctrl.update(cx, |c, cx| {
                c.sync_from_store(window, cx);
            });
        }
    }

    pub fn reload_all_webviews(&mut self, window: &mut Window, cx: &mut App) {
        for ctrl in self.viewports.values() {
            ctrl.update(cx, |c, cx| {
                c.reload(window, cx);
            });
        }
    }

    pub fn destroy_all_webviews(&mut self, cx: &mut App) {
        for ctrl in self.viewports.values() {
            ctrl.update(cx, |c, cx| {
                c.destroy_webview(cx);
            });
        }
    }

    fn ensure_viewports(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Vec<TelegramPlatform> {
        let active_platforms = cx
            .global::<AppStore>()
            .find_project(&self.project_id)
            .map(|p| p.active_platforms())
            .unwrap_or_default();

        let stale: Vec<TelegramPlatform> = self
            .viewports
            .keys()
            .copied()
            .filter(|p| !active_platforms.contains(p))
            .collect();
        for plat in stale {
            if let Some(ctrl) = self.viewports.remove(&plat) {
                ctrl.update(cx, |c, cx| c.destroy_webview(cx));
            }
        }

        for &plat in &active_platforms {
            let ctrl = self.viewports.entry(plat).or_insert_with(|| {
                let pid = self.project_id.clone();
                cx.new(|cx| ViewportController::new(pid, plat, false, window, cx))
            });
            let tab_active = self.is_tab_active;
            ctrl.update(cx, |c, cx| {
                c.is_tab_active = tab_active;
                c.sync_from_store(window, cx);
            });
        }

        active_platforms
    }
}

impl Render for ProjectPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let active_platforms = cx
            .global::<AppStore>()
            .find_project(&self.project_id)
            .map(|p| p.active_platforms())
            .unwrap_or_default();
        if self.needs_viewport_sync(&active_platforms, cx) {
            self.schedule_sync(window, cx);
        }
        let (mode, project_opt, sidebar_visible) = {
            let store = cx.global::<AppStore>();
            (
                store.preferences.theme_mode,
                store.find_project(&self.project_id).cloned(),
                store.preferences.ui.sidebar.visible,
            )
        };

        let Some(project) = project_opt else {
            return div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .text_color(app_text(mode))
                .child("Project not found")
                .into_any_element();
        };

        let vp = window.viewport_size();
        let sidebar_w = if sidebar_visible { 220.0 } else { 0.0 };
        let avail_w = (f32::from(vp.width) - sidebar_w - 48.0).max(320.0);
        let avail_h = (f32::from(vp.height) - 236.0).max(320.0);

        let count = active_platforms.len().max(1) as f32;
        let mut max_base_h = 1.0_f32;
        let mut sum_base_w = 0.0_f32;
        for &plat in &active_platforms {
            let (bw, bh) = base_frame_size(plat);
            max_base_h = max_base_h.max(bh);
            sum_base_w += bw;
        }
        let card_chrome_w = count * 26.0 + (count - 1.0) * 20.0;
        let scale_h = avail_h / max_base_h;
        let scale_w = (avail_w - card_chrome_w).max(200.0) / sum_base_w.max(1.0);
        let scale = scale_h.min(scale_w).clamp(0.42, 1.0);

        div()
            .size_full()
            .overflow_hidden()
            .p_4()
            .flex()
            .items_center()
            .justify_center()
            .gap_5()
            .children(active_platforms.into_iter().filter_map(|plat| {
                let ctrl = self.viewports.get(&plat)?.clone();
                Some(
                    div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap_2()
                        .p_3()
                        .rounded_xl()
                        .bg(app_card_bg(mode).opacity(0.45))
                        .border_1()
                        .border_color(app_border(mode))
                        .child(render_header_widget(ctrl.clone(), false, cx))
                        .child(render_viewport_frame(ctrl, &project, false, scale, cx)),
                )
            }))
            .into_any_element()
    }
}
