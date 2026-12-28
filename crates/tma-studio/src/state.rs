use crate::store::{fetch_github_stars_blocking, load_preferences, save_preferences};
use gpui_kit::component::Theme as ComponentTheme;
use gpui_kit::component::ThemeMode as ComponentThemeMode;
use gpui_kit::{AnyWindowHandle, App, Entity, Global, Pixels, Window, px};
use std::collections::HashMap;
use tma_core::models::{
    ActiveUser, Preferences, Project, TabbarTabMeta, TelegramPlatform, ThemeMode, User,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TabItem {
    pub id: String,
    pub title: String,
    pub closable: bool,
}

impl TabItem {
    pub fn projects() -> Self {
        Self {
            id: "projects".to_string(),
            title: "Projects".to_string(),
            closable: false,
        }
    }

    pub fn project(project: &Project) -> Self {
        Self {
            id: format!("project-{}", project.id),
            title: project.name.clone(),
            closable: true,
        }
    }

    pub fn preferences() -> Self {
        Self {
            id: "preferences".to_string(),
            title: "Preferences".to_string(),
            closable: true,
        }
    }
}

pub struct AppStore {
    pub preferences: Preferences,
    pub tabs: Vec<TabItem>,
    pub active_tab: String,
    pub github_stars: Option<u64>,
    pub main_window: Option<AnyWindowHandle>,
    pub welcome_window: Option<AnyWindowHandle>,
    pub floating_windows: HashMap<(String, TelegramPlatform), AnyWindowHandle>,
    pub tray_icon: Option<tray_icon::TrayIcon>,
    pub modal_open_count: usize,
    pub project_views: HashMap<String, Entity<crate::ui::project_page::ProjectPage>>,
    pub floating_views:
        HashMap<(String, TelegramPlatform), Entity<crate::ui::floating_window::FloatingWindowView>>,
    pub more_menu_target: Option<Entity<crate::ui::viewport::ViewportController>>,
}

impl Global for AppStore {}

impl AppStore {
    pub fn init(cx: &mut App) {
        let preferences = load_preferences();
        let mut tabs = vec![TabItem::projects()];
        for meta in &preferences.tabbar.tabs {
            if meta.id == "preferences" {
                if !tabs.iter().any(|t| t.id == "preferences") {
                    tabs.push(TabItem::preferences());
                }
            } else if let Some(pid) = meta.id.strip_prefix("project-") {
                if let Some(proj) = preferences.projects.iter().find(|p| p.id == pid) {
                    if !tabs.iter().any(|t| t.id == meta.id) {
                        tabs.push(TabItem::project(proj));
                    }
                }
            }
        }
        let active_tab = if tabs.iter().any(|t| t.id == preferences.tabbar.active) {
            preferences.tabbar.active.clone()
        } else {
            "projects".to_string()
        };

        let store = Self {
            preferences,
            tabs,
            active_tab,
            github_stars: None,
            main_window: None,
            welcome_window: None,
            floating_windows: HashMap::new(),
            tray_icon: None,
            modal_open_count: 0,
            project_views: HashMap::new(),
            floating_views: HashMap::new(),
            more_menu_target: None,
        };
        cx.set_global(store);
        sync_component_theme(cx);

        let bg = cx.background_executor().clone();
        cx.spawn(async move |cx| {
            if let Some(stars) = bg.spawn(async move { fetch_github_stars_blocking() }).await {
                let _ = cx.update(|cx| {
                    if cx.has_global::<AppStore>() {
                        cx.global_mut::<AppStore>().github_stars = Some(stars);
                        cx.refresh_windows();
                    }
                });
            }
        })
        .detach();
    }

    pub fn save(&mut self) {
        self.preferences.tabbar.tabs = self
            .tabs
            .iter()
            .filter(|t| t.id != "projects")
            .map(|t| TabbarTabMeta {
                id: t.id.clone(),
                title: t.title.clone(),
                dynamic: true,
                closable: t.closable,
            })
            .collect();
        self.preferences.tabbar.active = self.active_tab.clone();
        save_preferences(&self.preferences);
    }

    pub fn active_user(&self) -> Option<&User> {
        match &self.preferences.users.active {
            ActiveUser::Id(id) => self.preferences.users.users.iter().find(|u| u.id == *id),
            ActiveUser::None(_) => None,
        }
    }

    pub fn active_project_id(&self) -> Option<&str> {
        self.active_tab.strip_prefix("project-")
    }

    pub fn find_project(&self, id: &str) -> Option<&Project> {
        self.preferences.projects.iter().find(|p| p.id == id)
    }

    pub fn find_project_mut(&mut self, id: &str) -> Option<&mut Project> {
        self.preferences.projects.iter_mut().find(|p| p.id == id)
    }

    pub fn open_project_tab(&mut self, project_id: &str) {
        let Some(project) = self.find_project(project_id).cloned() else {
            return;
        };
        let tab_id = format!("project-{}", project.id);
        if !self.tabs.iter().any(|t| t.id == tab_id) {
            self.tabs.push(TabItem::project(&project));
        }
        self.active_tab = tab_id;
    }

    pub fn open_preferences_tab(&mut self) {
        if !self.tabs.iter().any(|t| t.id == "preferences") {
            self.tabs.push(TabItem::preferences());
        }
        self.active_tab = "preferences".to_string();
    }

    pub fn close_tab(&mut self, tab_id: &str) -> Option<Entity<crate::ui::project_page::ProjectPage>> {
        let idx = self.tabs.iter().position(|t| t.id == tab_id)?;
        if !self.tabs[idx].closable {
            return None;
        }
        if self.active_tab == tab_id {
            if idx > 0 {
                self.active_tab = self.tabs[idx - 1].id.clone();
            } else {
                self.active_tab = "projects".to_string();
            }
        }
        self.tabs.remove(idx);
        if let Some(project_id) = tab_id.strip_prefix("project-") {
            return self.project_views.remove(project_id);
        }
        None
    }

    pub fn switch_tab_relative(&mut self, delta: isize) {
        if self.tabs.is_empty() {
            return;
        }
        let current = self
            .tabs
            .iter()
            .position(|t| t.id == self.active_tab)
            .unwrap_or(0);
        let len = self.tabs.len() as isize;
        let next = ((current as isize + delta).rem_euclid(len)) as usize;
        self.active_tab = self.tabs[next].id.clone();
    }
}

pub fn sync_component_theme(cx: &mut App) {
    let mode = cx.global::<AppStore>().preferences.theme_mode;
    let target = match mode {
        ThemeMode::Dark => ComponentThemeMode::Dark,
        ThemeMode::Light => ComponentThemeMode::Light,
    };
    ComponentTheme::change(target, None, cx);
    cx.refresh_windows();
}

pub fn scaled_rem_size(scale: f64) -> Pixels {
    px((16.0 * scale.clamp(0.75, 1.5)) as f32)
}

pub fn apply_ui_scale_to_window(window: &mut Window, cx: &App) {
    let scale = cx.global::<AppStore>().preferences.ui.scale;
    window.set_rem_size(scaled_rem_size(scale));
}

pub fn sync_all_webview_visibility(cx: &mut App) {
    let (active_project_id, modal_open, views) = {
        let store = cx.global::<AppStore>();
        (
            store.active_project_id().map(str::to_string),
            store.modal_open_count > 0,
            store
                .project_views
                .iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect::<Vec<_>>(),
        )
    };

    for (project_id, view) in views {
        let is_active = !modal_open && active_project_id.as_deref() == Some(project_id.as_str());
        view.update(cx, |page, cx| {
            page.set_tab_active(is_active, cx);
        });
    }
}
