use crate::state::AppStore;
use crate::store::probe_media_type_blocking;
use crate::webview_bridge::{SCROLLBAR_HIDE_JS, build_target_url, build_tma_webview, wry_theme};
use gpui_kit::component::input::InputState;
use gpui_kit::component::notification::Notification;
use gpui_kit::component::WindowExt as _;
use gpui_kit::{App, AppContext as _, Context, Entity, Window};
use gpui_webview::WebView;
use serde_json::json;
use std::collections::HashMap;
use std::time::Duration;
use tma_core::color::is_color_dark;
use tma_core::models::{
    TelegramButtonState, TelegramMethodEvent, TelegramPlatform, TelegramPopup,
    TelegramPopupButton, TelegramScanQRPopup, TelegramStory, ThemeMode, TmaProjectFrame,
    TmaProjectInner,
};
use tma_core::telegram::{build_receive_event_js, haptic_shake_timeout_ms};
use tma_core::themes::theme_params;
use wry::WebContext;

pub struct ViewportController {
    pub project_id: String,
    pub platform: TelegramPlatform,
    pub is_floating: bool,
    pub is_tab_active: bool,
    pub frame: TmaProjectFrame,
    pub inner: TmaProjectInner,
    pub webview: Option<Entity<WebView>>,
    pub web_context: Option<WebContext>,
    pub qr_input: Entity<InputState>,
    pub story_media_kind: Option<String>,
    pub shake_active: bool,
    pub slot_width: f32,
    pub slot_height: f32,
    pub last_zoom: f64,
    pub last_url: String,
    pub last_user_id: Option<i64>,
    pub device_storage: HashMap<String, String>,
    pub secure_storage: HashMap<String, String>,
}

impl ViewportController {
    pub fn new(
        project_id: String,
        platform: TelegramPlatform,
        is_floating: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let (frame, last_url, last_user_id) = {
            let store = cx.global::<AppStore>();
            let project = store.find_project(&project_id);
            let mut frame = project
                .map(|p| TmaProjectFrame::from_project(platform, p))
                .unwrap_or(TmaProjectFrame {
                    platform,
                    inspect_element_open: false,
                    open: true,
                    expanded: false,
                    mode: ThemeMode::Light,
                    floating: false,
                });
            if !platform.is_mobile() {
                frame.expanded = true;
            }
            let url = project.map(|p| p.url.clone()).unwrap_or_default();
            let uid = store.active_user().map(|u| u.id);
            (frame, url, uid)
        };

        let inner = TmaProjectInner::from_frame(&frame);
        let qr_input = cx.new(|cx| InputState::new(window, cx).placeholder("Enter QR String Data"));

        Self {
            project_id,
            platform,
            is_floating,
            is_tab_active: true,
            frame,
            inner,
            webview: None,
            web_context: None,
            qr_input,
            story_media_kind: None,
            shake_active: false,
            slot_width: 360.0,
            slot_height: 640.0,
            last_zoom: 1.0,
            last_url,
            last_user_id,
            device_storage: HashMap::new(),
            secure_storage: HashMap::new(),
        }
    }

    pub fn has_popup_overlay(&self) -> bool {
        self.inner.regular_popup.is_some()
            || self.inner.qr_popup.is_some()
            || self.inner.story_popup.is_some()
    }

    pub fn should_show_webview(&self, cx: &App) -> bool {
        let modal_open = cx.global::<AppStore>().modal_open_count > 0;
        let host_matches = if self.is_floating {
            self.frame.floating
        } else {
            !self.frame.floating && self.is_tab_active
        };
        host_matches && self.frame.open && !modal_open && !self.has_popup_overlay()
    }

    pub fn needs_sync(&self, cx: &App) -> bool {
        let store = cx.global::<AppStore>();
        let Some(project) = store.find_project(&self.project_id) else {
            return false;
        };
        let active_uid = store.active_user().map(|u| u.id);
        let s = project.settings.get(self.platform);
        let expected_expanded = if self.platform.is_mobile() {
            s.expanded
        } else {
            true
        };
        let should_exist = s.open
            && ((self.is_floating && s.floating) || (!self.is_floating && !s.floating));
        let needs_rebuild = self.last_url != project.url || self.last_user_id != active_uid;
        let visible = {
            let modal_open = store.modal_open_count > 0;
            let host_matches = if self.is_floating {
                s.floating
            } else {
                !s.floating && self.is_tab_active
            };
            host_matches && s.open && !modal_open && !self.has_popup_overlay()
        };
        let vis_mismatch = self
            .webview
            .as_ref()
            .is_some_and(|wv| wv.read(cx).visible() != visible);

        needs_rebuild
            || self.frame.open != s.open
            || self.frame.expanded != expected_expanded
            || self.frame.mode != s.mode
            || self.frame.floating != s.floating
            || (should_exist && self.webview.is_none())
            || (!should_exist && self.webview.is_some())
            || vis_mismatch
    }

    pub fn sync_from_store(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (project_opt, active_uid, target_vp_width) = {
            let store = cx.global::<AppStore>();
            (
                store.find_project(&self.project_id).cloned(),
                store.active_user().map(|u| u.id),
                store.preferences.viewport.get(self.platform) as f32,
            )
        };

        let Some(project) = project_opt else {
            return;
        };

        let s = project.settings.get(self.platform);
        self.frame.open = s.open;
        self.frame.expanded = if self.platform.is_mobile() {
            s.expanded
        } else {
            true
        };
        self.frame.mode = s.mode;
        self.frame.floating = s.floating;

        let needs_rebuild = self.last_url != project.url || self.last_user_id != active_uid;
        if needs_rebuild {
            self.last_url = project.url.clone();
            self.last_user_id = active_uid;
            self.destroy_webview(cx);
        }

        let should_exist = self.frame.open
            && ((self.is_floating && self.frame.floating)
                || (!self.is_floating && !self.frame.floating));

        if should_exist && self.webview.is_none() {
            self.ensure_webview(window, cx);
        } else if !should_exist && self.webview.is_some() {
            self.destroy_webview(cx);
        }

        let visible = self.should_show_webview(cx);
        let zoom = (self.slot_width / target_vp_width.max(1.0)).clamp(0.25, 3.0) as f64;
        let zoom_changed = (self.last_zoom - zoom).abs() > 0.001;
        if let Some(wv) = &self.webview {
            let currently_visible = wv.read(cx).visible();
            if currently_visible != visible || zoom_changed {
                wv.update(cx, |view, _| {
                    if currently_visible != visible {
                        if visible {
                            view.show();
                        } else {
                            view.hide();
                        }
                    }
                    if zoom_changed {
                        let _ = view.set_zoom(zoom);
                    }
                });
                self.last_zoom = zoom;
            }
        }
    }

    pub fn update_slot_size(&mut self, width: f32, height: f32, cx: &mut Context<Self>) {
        if width <= 1.0 || height <= 1.0 {
            return;
        }
        let changed = (self.slot_width - width).abs() > 1.0 || (self.slot_height - height).abs() > 1.0;
        self.slot_width = width;
        self.slot_height = height;
        if changed {
            let target_vp_width = cx
                .global::<AppStore>()
                .preferences
                .viewport
                .get(self.platform) as f32;
            if let Some(wv) = &self.webview {
                let zoom = (width / target_vp_width.max(1.0)).clamp(0.25, 3.0) as f64;
                wv.update(cx, |view, _| {
                    let _ = view.set_zoom(zoom);
                });
            }
            self.emit_viewport_changed(cx);
        }
    }

    pub fn ensure_webview(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.webview.is_some() {
            return;
        }
        let (project_opt, user_opt, target_vp_width) = {
            let store = cx.global::<AppStore>();
            (
                store.find_project(&self.project_id).cloned(),
                store.active_user().cloned(),
                store.preferences.viewport.get(self.platform) as f32,
            )
        };
        let Some(project) = project_opt else {
            return;
        };

        let (ipc_tx, ipc_rx) = async_channel::unbounded::<TelegramMethodEvent>();
        let (load_tx, load_rx) = async_channel::unbounded::<bool>();

        match build_tma_webview(
            &project,
            self.platform,
            self.frame.mode,
            user_opt.as_ref(),
            ipc_tx,
            load_tx,
            window,
            cx,
        ) {
            Ok((wv, web_ctx)) => {
                let zoom = (self.slot_width / target_vp_width.max(1.0)).clamp(0.25, 3.0) as f64;
                let visible = self.should_show_webview(cx);
                wv.update(cx, |view, _| {
                    let _ = view.set_zoom(zoom);
                    if visible {
                        view.show();
                    } else {
                        view.hide();
                    }
                });
                self.webview = Some(wv);
                self.web_context = Some(web_ctx);

                let win_handle = window.window_handle();
                cx.spawn(async move |this, cx| {
                    while let Ok(ev) = ipc_rx.recv().await {
                        let res = cx.update_window(win_handle, |_, window, cx| {
                            let _ = this.update(cx, |ctrl, cx| {
                                ctrl.handle_tg_event(ev, window, cx);
                            });
                        });
                        if res.is_err() {
                            break;
                        }
                    }
                })
                .detach();

                cx.spawn(async move |this, cx| {
                    while let Ok(_) = load_rx.recv().await {
                        let res = cx.update_window(win_handle, |_, window, cx| {
                            let _ = this.update(cx, |ctrl, cx| {
                                ctrl.on_page_loaded(window, cx);
                            });
                        });
                        if res.is_err() {
                            break;
                        }
                    }
                })
                .detach();
            }
            Err(err) => {
                window.push_notification(
                    Notification::error(format!("Failed to create WebView: {err}")),
                    cx,
                );
            }
        }
    }

    pub fn destroy_webview(&mut self, cx: &mut Context<Self>) {
        if let Some(wv) = self.webview.take() {
            wv.update(cx, |view, _| {
                if view.raw().is_devtools_open() {
                    view.raw().close_devtools();
                }
                view.hide();
            });
        }
        self.web_context = None;
        self.frame.inspect_element_open = false;
        self.inner = TmaProjectInner::from_frame(&self.frame);
    }

    fn on_page_loaded(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        self.inner.ready = true;
        if let Some(wv) = &self.webview {
            wv.update(cx, |view, _| {
                let _ = view.raw().evaluate_script(SCROLLBAR_HIDE_JS);
            });
        }
        self.emit_theme_changed(cx);
        self.emit_viewport_changed(cx);
        cx.notify();
    }

    pub fn reload(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (project_opt, user_opt) = {
            let store = cx.global::<AppStore>();
            (
                store.find_project(&self.project_id).cloned(),
                store.active_user().cloned(),
            )
        };
        let Some(project) = project_opt else {
            return;
        };
        self.inner = TmaProjectInner::from_frame(&self.frame);
        if let Some(wv) = &self.webview {
            let url = build_target_url(&project, self.platform, self.frame.mode, user_opt.as_ref());
            wv.update(cx, |view, _| {
                view.load_url(&url);
            });
        } else {
            self.ensure_webview(window, cx);
        }
        cx.notify();
    }

    pub fn emit_event(&self, event_type: &str, event_data: serde_json::Value, cx: &App) {
        let Some(wv) = &self.webview else {
            return;
        };
        let js = build_receive_event_js(self.platform, event_type, &event_data);
        let view = wv.read(cx);
        let _ = view.raw().evaluate_script(&js);
    }

    pub fn emit_theme_changed(&self, cx: &App) {
        let params = theme_params(self.platform, self.frame.mode);
        self.emit_event("theme_changed", json!({ "theme_params": params }), cx);
    }

    pub fn emit_viewport_changed(&self, cx: &App) {
        let target_vp_width = cx
            .global::<AppStore>()
            .preferences
            .viewport
            .get(self.platform) as f32;
        let scale = (self.slot_width / target_vp_width.max(1.0)).max(0.1);
        let width = (self.slot_width / scale).round() as i32;
        let height = (self.slot_height / scale).round() as i32;
        self.emit_event(
            "viewport_changed",
            json!({
                "height": height,
                "width": width,
                "is_expanded": self.frame.expanded,
                "is_state_stable": true,
            }),
            cx,
        );
    }

    fn persist_frame_settings(&self, cx: &mut App) {
        let store = cx.global_mut::<AppStore>();
        if let Some(proj) = store.find_project_mut(&self.project_id) {
            let s = proj.settings.get_mut(self.platform);
            s.open = self.frame.open;
            s.expanded = self.frame.expanded;
            s.mode = self.frame.mode;
            s.floating = self.frame.floating;
        }
        store.save();
    }

    pub fn set_open(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.frame.open = open;
        self.persist_frame_settings(cx);
        if open {
            self.ensure_webview(window, cx);
        } else {
            self.destroy_webview(cx);
        }
        cx.notify();
    }

    pub fn request_close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.inner.close_confirmation_enabled {
            self.inner.regular_popup = Some(TelegramPopup {
                title: Some("Close Mini App?".to_string()),
                message: "Changes that you made may not be saved.".to_string(),
                buttons: Some(vec![
                    TelegramPopupButton {
                        id: Some("tg_webapp_close_confirm".to_string()),
                        button_type: Some("destructive".to_string()),
                        text: Some("Close anyway".to_string()),
                    },
                    TelegramPopupButton {
                        id: Some("tg_webapp_close_cancel".to_string()),
                        button_type: Some("cancel".to_string()),
                        text: None,
                    },
                ]),
            });
            self.sync_webview_visibility(cx);
            cx.notify();
        } else {
            self.set_open(false, window, cx);
        }
    }

    pub fn set_expanded(&mut self, expanded: bool, cx: &mut Context<Self>) {
        self.frame.expanded = if self.platform.is_mobile() {
            expanded
        } else {
            true
        };
        self.persist_frame_settings(cx);
        self.emit_viewport_changed(cx);
        cx.notify();
    }

    pub fn toggle_mode(&mut self, cx: &mut Context<Self>) {
        self.frame.mode = self.frame.mode.toggled();
        self.persist_frame_settings(cx);
        if let Some(wv) = &self.webview {
            let mode = self.frame.mode;
            wv.update(cx, |view, _| {
                let _ = view.set_theme(wry_theme(mode));
            });
        }
        self.emit_theme_changed(cx);
        cx.notify();
    }

    pub fn toggle_inspect_element(&mut self, cx: &mut Context<Self>) {
        if !self.frame.open {
            return;
        }
        self.frame.inspect_element_open = !self.frame.inspect_element_open;
        if let Some(wv) = &self.webview {
            let open = self.frame.inspect_element_open;
            wv.update(cx, |view, _| {
                if open {
                    view.raw().open_devtools();
                } else if view.raw().is_devtools_open() {
                    view.raw().close_devtools();
                }
            });
        }
        cx.notify();
    }

    pub fn toggle_floating(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let next = !self.frame.floating;
        self.frame.floating = next;
        self.frame.inspect_element_open = false;
        self.persist_frame_settings(cx);

        if next {
            self.destroy_webview(cx);
            crate::ui::floating_window::open_floating_window(
                self.project_id.clone(),
                self.platform,
                cx,
            );
        } else {
            crate::ui::floating_window::close_floating_window(
                &self.project_id,
                self.platform,
                cx,
            );
            if !self.is_floating && self.frame.open {
                self.ensure_webview(window, cx);
            }
        }
        cx.notify();
    }

    pub fn sync_webview_visibility(&self, cx: &mut App) {
        let visible = self.should_show_webview(cx);
        if let Some(wv) = &self.webview {
            wv.update(cx, |view, _| {
                if visible {
                    view.show();
                } else {
                    view.hide();
                }
            });
        }
    }

    pub fn handle_regular_popup_press(
        &mut self,
        button_id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.inner.regular_popup = None;
        self.inner.regular_press_id = Some(button_id.to_string());

        if button_id == "tg_webapp_close_confirm" {
            self.set_open(false, window, cx);
            return;
        } else if let Some(req_id) = button_id.strip_prefix("tg_webapp_clipboard_confirm_") {
            let text = cx
                .read_from_clipboard()
                .and_then(|item| item.text())
                .unwrap_or_default();
            self.emit_event(
                "clipboard_text_received",
                json!({ "req_id": req_id, "data": text }),
                cx,
            );
        } else if let Some(req_id) = button_id.strip_prefix("tg_webapp_clipboard_cancel_") {
            self.emit_event(
                "clipboard_text_received",
                json!({ "req_id": req_id }),
                cx,
            );
        } else if button_id == "tg_webapp_write_access_confirm" {
            self.emit_event("write_access_requested", json!({ "status": "allowed" }), cx);
        } else if button_id == "tg_webapp_write_access_cancel" {
            self.emit_event("write_access_requested", json!({ "status": "cancelled" }), cx);
        } else if button_id == "tg_webapp_contact_confirm" {
            self.emit_event("phone_requested", json!({ "status": "sent" }), cx);
        } else if button_id == "tg_webapp_contact_cancel" {
            self.emit_event("phone_requested", json!({ "status": "cancelled" }), cx);
        } else if button_id != "tg_webapp_close_cancel" {
            self.emit_event("popup_closed", json!({ "button_id": button_id }), cx);
        }

        self.sync_webview_visibility(cx);
        cx.notify();
    }

    pub fn submit_qr_data(&mut self, data: String, window: &mut Window, cx: &mut Context<Self>) {
        self.inner.qr_popup = None;
        self.inner.qr_data = Some(data.clone());
        self.qr_input.update(cx, |input, cx| {
            input.set_value("", window, cx);
        });
        self.emit_event("qr_text_received", json!({ "data": data }), cx);
        self.sync_webview_visibility(cx);
        cx.notify();
    }

    pub fn close_qr_popup(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.inner.qr_popup = None;
        self.qr_input.update(cx, |input, cx| {
            input.set_value("", window, cx);
        });
        self.emit_event("scan_qr_popup_closed", json!({}), cx);
        self.sync_webview_visibility(cx);
        cx.notify();
    }

    pub fn close_story_popup(&mut self, cx: &mut Context<Self>) {
        self.inner.story_popup = None;
        self.story_media_kind = None;
        self.sync_webview_visibility(cx);
        cx.notify();
    }

    fn resolve_theme_color(&self, raw: &str) -> Option<String> {
        let defaults = theme_params(self.platform, self.frame.mode);
        match raw {
            "bg_color" => Some(defaults.bg_color),
            "secondary_bg_color" => Some(defaults.secondary_bg_color),
            "header_bg_color" => Some(defaults.header_bg_color),
            "bottom_bar_bg_color" => Some(defaults.bottom_bar_bg_color),
            other if other.starts_with('#') => Some(other.to_string()),
            _ => None,
        }
    }

    fn merge_button_state(target: &mut TelegramButtonState, data: &serde_json::Value) {
        if let Some(v) = data.get("text").and_then(|v| v.as_str()) {
            target.text = v.to_string();
        }
        if let Some(v) = data.get("color").and_then(|v| v.as_str()) {
            target.color = v.to_string();
        }
        if let Some(v) = data.get("text_color").and_then(|v| v.as_str()) {
            target.text_color = v.to_string();
        }
        if let Some(v) = data.get("is_active").and_then(|v| v.as_bool()) {
            target.is_active = v;
        }
        if let Some(v) = data.get("has_shine_effect").and_then(|v| v.as_bool()) {
            target.has_shine_effect = v;
        }
        if let Some(v) = data.get("is_progress_visible").and_then(|v| v.as_bool()) {
            target.is_progress_visible = v;
        }
        if let Some(v) = data.get("is_visible").and_then(|v| v.as_bool()) {
            target.is_visible = v;
        }
        if let Some(v) = data.get("position").and_then(|v| v.as_str()) {
            target.position = Some(v.to_string());
        }
    }

    pub fn handle_tg_event(
        &mut self,
        ev: TelegramMethodEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let data = &ev.event_data;
        match ev.event_type.as_str() {
            "iframe_ready" | "web_app_ready" => {
                self.inner.ready = true;
                self.emit_theme_changed(cx);
                self.emit_viewport_changed(cx);
            }
            "web_app_expand" => {
                self.set_expanded(true, cx);
            }
            "web_app_close" => {
                self.set_open(false, window, cx);
            }
            "web_app_setup_back_button" => {
                if let Some(vis) = data.get("is_visible").and_then(|v| v.as_bool()) {
                    self.inner.back_button_enabled = vis;
                }
            }
            "web_app_setup_settings_button" => {
                if let Some(vis) = data.get("is_visible").and_then(|v| v.as_bool()) {
                    self.inner.settings_button_enabled = vis;
                }
            }
            "web_app_setup_main_button" => {
                Self::merge_button_state(&mut self.inner.button_main, data);
            }
            "web_app_setup_secondary_button" => {
                Self::merge_button_state(&mut self.inner.button_secondary, data);
            }
            "web_app_set_header_color" => {
                if let Some(color_key) = data
                    .get("color_key")
                    .or_else(|| data.get("color"))
                    .and_then(|v| v.as_str())
                {
                    if let Some(resolved) = self.resolve_theme_color(color_key) {
                        let text_col = if is_color_dark(&resolved) {
                            "#ffffff"
                        } else {
                            "#000000"
                        };
                        self.inner.theme_colors.header = Some(resolved);
                        self.inner.theme_colors.header_text = Some(text_col.to_string());
                    }
                }
            }
            "web_app_set_background_color" => {
                if let Some(color) = data.get("color").and_then(|v| v.as_str()) {
                    if let Some(resolved) = self.resolve_theme_color(color) {
                        self.inner.theme_colors.background = Some(resolved);
                    }
                }
            }
            "web_app_set_bottom_bar_color" => {
                if let Some(color) = data.get("color").and_then(|v| v.as_str()) {
                    if let Some(resolved) = self.resolve_theme_color(color) {
                        self.inner.theme_colors.bottom_bar = Some(resolved);
                    }
                }
            }
            "web_app_setup_closing_behavior" => {
                if let Some(need) = data.get("need_confirmation").and_then(|v| v.as_bool()) {
                    self.inner.close_confirmation_enabled = need;
                }
            }
            "web_app_setup_swipe_behavior" => {
                if let Some(allow) = data.get("allow_vertical_swipe").and_then(|v| v.as_bool()) {
                    self.inner.vertical_swipe_enabled = allow;
                }
            }
            "web_app_trigger_haptic_feedback" => {
                let shake_enabled = cx.global::<AppStore>().preferences.project.shake_on_haptic;
                if shake_enabled {
                    let ms = haptic_shake_timeout_ms(data);
                    self.shake_active = true;
                    cx.spawn(async move |this, cx| {
                        cx.background_executor()
                            .timer(Duration::from_millis(ms))
                            .await;
                        let _ = this.update(cx, |ctrl, cx| {
                            ctrl.shake_active = false;
                            cx.notify();
                        });
                    })
                    .detach();
                }
            }
            "web_app_open_popup" => {
                if let Ok(popup) = serde_json::from_value::<TelegramPopup>(data.clone()) {
                    self.inner.regular_popup = Some(popup);
                    self.sync_webview_visibility(cx);
                }
            }
            "web_app_open_scan_qr_popup" => {
                let qr = serde_json::from_value::<TelegramScanQRPopup>(data.clone())
                    .unwrap_or(TelegramScanQRPopup { text: None });
                self.inner.qr_popup = Some(qr);
                self.sync_webview_visibility(cx);
            }
            "web_app_close_scan_qr_popup" => {
                self.close_qr_popup(window, cx);
                return;
            }
            "web_app_share_to_story" => {
                if let Ok(story) = serde_json::from_value::<TelegramStory>(data.clone()) {
                    let media_url = story.media_url.clone();
                    self.inner.story_popup = Some(story);
                    self.story_media_kind = None;
                    self.sync_webview_visibility(cx);
                    let bg = cx.background_executor().clone();
                    cx.spawn(async move |this, cx| {
                        let kind = bg
                            .spawn(async move { probe_media_type_blocking(&media_url) })
                            .await;
                        let _ = this.update(cx, |ctrl, cx| {
                            ctrl.story_media_kind = Some(kind.to_string());
                            cx.notify();
                        });
                    })
                    .detach();
                }
            }
            "web_app_open_link" => {
                if let Some(url) = data.get("url").and_then(|v| v.as_str()) {
                    let url = url.to_string();
                    cx.background_executor()
                        .spawn(async move {
                            let _ = open::that_detached(&url);
                        })
                        .detach();
                }
            }
            "web_app_open_tg_link" => {
                if let Some(path_full) = data.get("path_full").and_then(|v| v.as_str()) {
                    let url = format!("https://t.me{path_full}");
                    cx.background_executor()
                        .spawn(async move {
                            let _ = open::that_detached(&url);
                        })
                        .detach();
                }
            }
            "web_app_open_invoice" => {
                if let Some(slug) = data.get("slug").and_then(|v| v.as_str()) {
                    window.push_notification(
                        Notification::info(format!("Invoice requested: {slug}")),
                        cx,
                    );
                    self.emit_event(
                        "invoice_closed",
                        json!({ "slug": slug, "status": "cancelled" }),
                        cx,
                    );
                }
            }
            "web_app_read_text_from_clipboard" => {
                let req_id = data
                    .get("req_id")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                self.inner.regular_popup = Some(TelegramPopup {
                    title: Some("Clipboard Access".to_string()),
                    message: "This Mini App wants to read text from your clipboard.".to_string(),
                    buttons: Some(vec![
                        TelegramPopupButton {
                            id: Some(format!("tg_webapp_clipboard_confirm_{req_id}")),
                            button_type: Some("ok".to_string()),
                            text: None,
                        },
                        TelegramPopupButton {
                            id: Some(format!("tg_webapp_clipboard_cancel_{req_id}")),
                            button_type: Some("cancel".to_string()),
                            text: None,
                        },
                    ]),
                });
                self.sync_webview_visibility(cx);
            }
            "web_app_request_theme" => {
                self.emit_theme_changed(cx);
            }
            "web_app_request_viewport" => {
                self.emit_viewport_changed(cx);
            }
            "web_app_request_safe_area" => {
                let top = if self.platform == TelegramPlatform::Ios {
                    47
                } else if self.platform == TelegramPlatform::Android {
                    24
                } else {
                    0
                };
                let bottom = if self.platform == TelegramPlatform::Ios {
                    34
                } else {
                    0
                };
                self.emit_event(
                    "safe_area_changed",
                    json!({ "top": top, "bottom": bottom, "left": 0, "right": 0 }),
                    cx,
                );
            }
            "web_app_request_content_safe_area" => {
                self.emit_event(
                    "content_safe_area_changed",
                    json!({ "top": 0, "bottom": 0, "left": 0, "right": 0 }),
                    cx,
                );
            }
            "web_app_request_fullscreen" => {
                self.set_expanded(true, cx);
                self.emit_event("fullscreen_changed", json!({ "is_fullscreen": true }), cx);
            }
            "web_app_exit_fullscreen" => {
                self.emit_event("fullscreen_changed", json!({ "is_fullscreen": false }), cx);
            }
            "web_app_request_write_access" => {
                self.inner.regular_popup = Some(TelegramPopup {
                    title: Some("Allow Messages?".to_string()),
                    message: "This bot wants permission to send you messages.".to_string(),
                    buttons: Some(vec![
                        TelegramPopupButton {
                            id: Some("tg_webapp_write_access_confirm".to_string()),
                            button_type: Some("ok".to_string()),
                            text: None,
                        },
                        TelegramPopupButton {
                            id: Some("tg_webapp_write_access_cancel".to_string()),
                            button_type: Some("cancel".to_string()),
                            text: None,
                        },
                    ]),
                });
                self.sync_webview_visibility(cx);
            }
            "web_app_request_phone" => {
                self.inner.regular_popup = Some(TelegramPopup {
                    title: Some("Share Phone Number?".to_string()),
                    message: "This bot wants to access your phone number.".to_string(),
                    buttons: Some(vec![
                        TelegramPopupButton {
                            id: Some("tg_webapp_contact_confirm".to_string()),
                            button_type: Some("ok".to_string()),
                            text: None,
                        },
                        TelegramPopupButton {
                            id: Some("tg_webapp_contact_cancel".to_string()),
                            button_type: Some("cancel".to_string()),
                            text: None,
                        },
                    ]),
                });
                self.sync_webview_visibility(cx);
            }
            "web_app_data_send" => {
                let payload = data.get("data").and_then(|v| v.as_str()).unwrap_or("");
                window.push_notification(
                    Notification::info(format!("sendData: {payload}")),
                    cx,
                );
            }
            "web_app_switch_inline_query" => {
                let query = data.get("query").and_then(|v| v.as_str()).unwrap_or("");
                window.push_notification(
                    Notification::info(format!("switchInlineQuery: {query}")),
                    cx,
                );
            }
            "web_app_biometry_get_info" => {
                self.emit_event(
                    "biometry_info_received",
                    json!({
                        "available": false,
                        "type": "unknown",
                        "access_requested": false,
                        "access_granted": false,
                        "token_saved": false,
                        "device_id": "tma-studio-rs"
                    }),
                    cx,
                );
            }
            "web_app_set_emoji_status" => {
                self.emit_event("emoji_status_set", json!({}), cx);
            }
            "web_app_request_emoji_status_access" => {
                self.emit_event(
                    "emoji_status_access_requested",
                    json!({ "status": "allowed" }),
                    cx,
                );
            }
            "web_app_check_home_screen" => {
                self.emit_event("home_screen_checked", json!({ "status": "unsupported" }), cx);
            }
            "web_app_add_to_home_screen" => {
                self.emit_event("home_screen_added", json!({}), cx);
            }
            "web_app_device_storage_save_key" => {
                let req_id = data.get("req_id").and_then(|v| v.as_str()).unwrap_or("");
                let key = data.get("key").and_then(|v| v.as_str()).unwrap_or("");
                if let Some(val) = data.get("value").and_then(|v| v.as_str()) {
                    self.device_storage.insert(key.to_string(), val.to_string());
                } else {
                    self.device_storage.remove(key);
                }
                self.emit_event("device_storage_key_saved", json!({ "req_id": req_id }), cx);
            }
            "web_app_device_storage_get_key" => {
                let req_id = data.get("req_id").and_then(|v| v.as_str()).unwrap_or("");
                let key = data.get("key").and_then(|v| v.as_str()).unwrap_or("");
                let val = self.device_storage.get(key).cloned();
                self.emit_event(
                    "device_storage_key_received",
                    json!({ "req_id": req_id, "value": val }),
                    cx,
                );
            }
            "web_app_device_storage_clear" => {
                let req_id = data.get("req_id").and_then(|v| v.as_str()).unwrap_or("");
                self.device_storage.clear();
                self.emit_event("device_storage_cleared", json!({ "req_id": req_id }), cx);
            }
            "web_app_secure_storage_save_key" => {
                let req_id = data.get("req_id").and_then(|v| v.as_str()).unwrap_or("");
                let key = data.get("key").and_then(|v| v.as_str()).unwrap_or("");
                if let Some(val) = data.get("value").and_then(|v| v.as_str()) {
                    self.secure_storage.insert(key.to_string(), val.to_string());
                } else {
                    self.secure_storage.remove(key);
                }
                self.emit_event("secure_storage_key_saved", json!({ "req_id": req_id }), cx);
            }
            "web_app_secure_storage_get_key" => {
                let req_id = data.get("req_id").and_then(|v| v.as_str()).unwrap_or("");
                let key = data.get("key").and_then(|v| v.as_str()).unwrap_or("");
                let val = self.secure_storage.get(key).cloned();
                self.emit_event(
                    "secure_storage_key_received",
                    json!({ "req_id": req_id, "value": val, "can_restore": false }),
                    cx,
                );
            }
            "web_app_secure_storage_clear" => {
                let req_id = data.get("req_id").and_then(|v| v.as_str()).unwrap_or("");
                self.secure_storage.clear();
                self.emit_event("secure_storage_cleared", json!({ "req_id": req_id }), cx);
            }
            _ => {}
        }
        cx.notify();
    }
}
