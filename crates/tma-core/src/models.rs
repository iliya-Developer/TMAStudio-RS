use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TelegramPlatform {
    Android,
    Ios,
    Tdesktop,
    Web,
    Weba,
    Macos,
}

impl TelegramPlatform {
    pub const ALL_PROJECT_ORDER: [Self; 6] = [
        Self::Ios,
        Self::Android,
        Self::Tdesktop,
        Self::Macos,
        Self::Web,
        Self::Weba,
    ];

    pub const ALL_PREFERENCES_ORDER: [Self; 6] = [
        Self::Android,
        Self::Ios,
        Self::Tdesktop,
        Self::Macos,
        Self::Web,
        Self::Weba,
    ];

    pub const DEFAULT_PROJECT_PLATFORMS: [Self; 3] = [Self::Ios, Self::Android, Self::Tdesktop];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Android => "android",
            Self::Ios => "ios",
            Self::Tdesktop => "tdesktop",
            Self::Web => "web",
            Self::Weba => "weba",
            Self::Macos => "macos",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Android => "Android",
            Self::Ios => "iOS",
            Self::Tdesktop => "Desktop",
            Self::Web => "Web K",
            Self::Weba => "Web A",
            Self::Macos => "MacOS",
        }
    }

    pub fn from_str_id(s: &str) -> Option<Self> {
        match s {
            "android" => Some(Self::Android),
            "ios" => Some(Self::Ios),
            "tdesktop" => Some(Self::Tdesktop),
            "web" => Some(Self::Web),
            "weba" => Some(Self::Weba),
            "macos" => Some(Self::Macos),
            _ => None,
        }
    }

    pub fn is_mobile(self) -> bool {
        matches!(self, Self::Android | Self::Ios)
    }

    pub fn is_web_iframe(self) -> bool {
        matches!(self, Self::Web | Self::Weba)
    }
}

impl fmt::Display for TelegramPlatform {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    #[default]
    Light,
    Dark,
}

impl ThemeMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }

    pub fn toggled(self) -> Self {
        match self {
            Self::Light => Self::Dark,
            Self::Dark => Self::Light,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemeParams {
    pub accent_text_color: String,
    pub bg_color: String,
    pub bottom_bar_bg_color: String,
    pub button_color: String,
    pub button_text_color: String,
    pub destructive_text_color: String,
    pub header_bg_color: String,
    pub hint_color: String,
    pub link_color: String,
    pub secondary_bg_color: String,
    pub section_bg_color: String,
    pub section_header_text_color: String,
    pub section_separator_color: String,
    pub subtitle_text_color: String,
    pub text_color: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectPlatformSettings {
    pub open: bool,
    pub expanded: bool,
    pub mode: ThemeMode,
    pub floating: bool,
}

impl Default for ProjectPlatformSettings {
    fn default() -> Self {
        Self {
            open: true,
            expanded: false,
            mode: ThemeMode::Light,
            floating: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ProjectSettingsMap {
    pub android: ProjectPlatformSettings,
    pub ios: ProjectPlatformSettings,
    pub tdesktop: ProjectPlatformSettings,
    pub web: ProjectPlatformSettings,
    pub weba: ProjectPlatformSettings,
    pub macos: ProjectPlatformSettings,
}

impl ProjectSettingsMap {
    pub fn get(&self, platform: TelegramPlatform) -> &ProjectPlatformSettings {
        match platform {
            TelegramPlatform::Android => &self.android,
            TelegramPlatform::Ios => &self.ios,
            TelegramPlatform::Tdesktop => &self.tdesktop,
            TelegramPlatform::Web => &self.web,
            TelegramPlatform::Weba => &self.weba,
            TelegramPlatform::Macos => &self.macos,
        }
    }

    pub fn get_mut(&mut self, platform: TelegramPlatform) -> &mut ProjectPlatformSettings {
        match platform {
            TelegramPlatform::Android => &mut self.android,
            TelegramPlatform::Ios => &mut self.ios,
            TelegramPlatform::Tdesktop => &mut self.tdesktop,
            TelegramPlatform::Web => &mut self.web,
            TelegramPlatform::Weba => &mut self.weba,
            TelegramPlatform::Macos => &mut self.macos,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Project {
    pub id: String,
    pub name: String,
    pub url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
    #[serde(default)]
    pub settings: ProjectSettingsMap,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub platforms: Option<Vec<TelegramPlatform>>,
}

impl Project {
    pub fn active_platforms(&self) -> Vec<TelegramPlatform> {
        self.platforms
            .clone()
            .unwrap_or_else(|| TelegramPlatform::DEFAULT_PROJECT_PLATFORMS.to_vec())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TabbarTabMeta {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub dynamic: bool,
    pub closable: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct User {
    pub id: i64,
    pub first_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub photo_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_premium: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allows_write_to_pm: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ActiveUser {
    Id(i64),
    None(String),
}

impl Default for ActiveUser {
    fn default() -> Self {
        Self::None("none".to_string())
    }
}

impl ActiveUser {
    pub fn as_id(&self) -> Option<i64> {
        match self {
            Self::Id(id) => Some(*id),
            Self::None(_) => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct UsersPreferences {
    pub users: Vec<User>,
    pub active: ActiveUser,
}

impl Default for UsersPreferences {
    fn default() -> Self {
        Self {
            users: Vec::new(),
            active: ActiveUser::default(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SidebarPreferences {
    pub visible: bool,
}

impl Default for SidebarPreferences {
    fn default() -> Self {
        Self { visible: true }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UiPreferences {
    pub scale: f64,
    pub sidebar: SidebarPreferences,
}

impl Default for UiPreferences {
    fn default() -> Self {
        Self {
            scale: 0.9,
            sidebar: SidebarPreferences::default(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProjectPreferences {
    pub floating_window_on_top: bool,
    pub floating_window_size: u32,
    pub shake_on_haptic: bool,
    pub macos_vibrate_on_haptic: bool,
}

impl Default for ProjectPreferences {
    fn default() -> Self {
        Self {
            floating_window_on_top: true,
            floating_window_size: 420,
            shake_on_haptic: true,
            macos_vibrate_on_haptic: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct IntroPreferences {
    pub skip: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TabbarPreferences {
    pub tabs: Vec<TabbarTabMeta>,
    pub active: String,
}

impl Default for TabbarPreferences {
    fn default() -> Self {
        Self {
            tabs: Vec::new(),
            active: "projects".to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ViewportPreferences {
    pub android: u32,
    pub ios: u32,
    pub tdesktop: u32,
    pub web: u32,
    pub weba: u32,
    pub macos: u32,
}

impl Default for ViewportPreferences {
    fn default() -> Self {
        Self {
            android: 411,
            ios: 414,
            tdesktop: 384,
            web: 480,
            weba: 420,
            macos: 400,
        }
    }
}

impl ViewportPreferences {
    pub fn get(&self, platform: TelegramPlatform) -> u32 {
        match platform {
            TelegramPlatform::Android => self.android,
            TelegramPlatform::Ios => self.ios,
            TelegramPlatform::Tdesktop => self.tdesktop,
            TelegramPlatform::Web => self.web,
            TelegramPlatform::Weba => self.weba,
            TelegramPlatform::Macos => self.macos,
        }
    }

    pub fn set(&mut self, platform: TelegramPlatform, width: u32) {
        match platform {
            TelegramPlatform::Android => self.android = width,
            TelegramPlatform::Ios => self.ios = width,
            TelegramPlatform::Tdesktop => self.tdesktop = width,
            TelegramPlatform::Web => self.web = width,
            TelegramPlatform::Weba => self.weba = width,
            TelegramPlatform::Macos => self.macos = width,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Preferences {
    pub theme_mode: ThemeMode,
    pub ui: UiPreferences,
    pub project: ProjectPreferences,
    pub intro: IntroPreferences,
    pub tabbar: TabbarPreferences,
    pub projects: Vec<Project>,
    pub users: UsersPreferences,
    pub viewport: ViewportPreferences,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TelegramMethodEvent {
    #[serde(rename = "eventType")]
    pub event_type: String,
    #[serde(rename = "eventData", default)]
    pub event_data: serde_json::Value,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TelegramPopupButton {
    #[serde(default)]
    pub id: Option<String>,
    #[serde(rename = "type", default)]
    pub button_type: Option<String>,
    #[serde(default)]
    pub text: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TelegramPopup {
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub message: String,
    #[serde(default)]
    pub buttons: Option<Vec<TelegramPopupButton>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TelegramScanQRPopup {
    #[serde(default)]
    pub text: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TelegramStoryWidgetLink {
    pub url: String,
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TelegramStory {
    pub media_url: String,
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub widget_link: Option<TelegramStoryWidgetLink>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TelegramButtonState {
    pub text: String,
    pub color: String,
    pub text_color: String,
    pub is_active: bool,
    pub has_shine_effect: bool,
    pub is_progress_visible: bool,
    pub is_visible: bool,
    #[serde(default)]
    pub position: Option<String>,
}

impl TelegramButtonState {
    pub fn default_for(platform: TelegramPlatform, mode: ThemeMode) -> Self {
        let theme = crate::themes::theme_params(platform, mode);
        Self {
            text: "Button".to_string(),
            color: theme.button_color,
            text_color: theme.button_text_color,
            is_active: true,
            has_shine_effect: false,
            is_progress_visible: false,
            is_visible: false,
            position: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TmaProjectFrame {
    pub platform: TelegramPlatform,
    pub inspect_element_open: bool,
    pub open: bool,
    pub expanded: bool,
    pub mode: ThemeMode,
    pub floating: bool,
}

impl TmaProjectFrame {
    pub fn from_project(platform: TelegramPlatform, project: &Project) -> Self {
        let s = project.settings.get(platform);
        Self {
            platform,
            inspect_element_open: false,
            open: s.open,
            expanded: s.expanded,
            mode: s.mode,
            floating: s.floating,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TmaThemeColors {
    pub header: Option<String>,
    pub header_text: Option<String>,
    pub background: Option<String>,
    pub bottom_bar: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TmaProjectInner {
    pub ready: bool,
    pub back_button_enabled: bool,
    pub settings_button_enabled: bool,
    pub shake: bool,
    pub regular_popup: Option<TelegramPopup>,
    pub regular_press_id: Option<String>,
    pub qr_popup: Option<TelegramScanQRPopup>,
    pub qr_data: Option<String>,
    pub story_popup: Option<TelegramStory>,
    pub theme_colors: TmaThemeColors,
    pub close_confirmation_enabled: bool,
    pub vertical_swipe_enabled: bool,
    pub button_main: TelegramButtonState,
    pub button_secondary: TelegramButtonState,
}

impl TmaProjectInner {
    pub fn from_frame(frame: &TmaProjectFrame) -> Self {
        Self {
            ready: false,
            back_button_enabled: false,
            settings_button_enabled: false,
            shake: false,
            regular_popup: None,
            regular_press_id: None,
            qr_popup: None,
            qr_data: None,
            story_popup: None,
            theme_colors: TmaThemeColors::default(),
            close_confirmation_enabled: false,
            vertical_swipe_enabled: false,
            button_main: TelegramButtonState::default_for(frame.platform, frame.mode),
            button_secondary: TelegramButtonState::default_for(frame.platform, frame.mode),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MenuMoreState {
    pub open: bool,
    pub reload_clicked: bool,
    pub settings_clicked: bool,
    pub close_or_back_clicked: bool,
}
