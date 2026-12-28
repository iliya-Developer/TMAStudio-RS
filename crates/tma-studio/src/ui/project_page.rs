use crate::state::AppStore;
use crate::ui::colors::{app_border, app_card_bg, app_text};
use crate::ui::device_frames::{render_header_widget, render_viewport_frame};
use crate::ui::viewport::ViewportController;
use gpui_kit::component::scroll::ScrollableElement as _;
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
}

impl ProjectPage {
    pub fn new(project_id: String, cx: &mut Context<Self>) -> Self {
        let _ = cx;
        Self {
            project_id,
            viewports: HashMap::new(),
            is_tab_active: true,
        }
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
        let active_platforms = self.ensure_viewports(window, cx);
        let (mode, project_opt) = {
            let store = cx.global::<AppStore>();
            (
                store.preferences.theme_mode,
                store.find_project(&self.project_id).cloned(),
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

        div()
            .size_full()
            .overflow_scrollbar()
            .p_6()
            .flex()
            .items_center()
            .justify_center()
            .gap_8()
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
                        .child(render_viewport_frame(ctrl, &project, false, cx)),
                )
            }))
            .into_any_element()
    }
}
