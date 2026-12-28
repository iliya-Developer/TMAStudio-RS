use gpui_kit::assets::IconName;
use gpui_kit::{Hsla, Rgba};
use tma_core::models::{TelegramPlatform, ThemeMode};

pub fn hex_to_hsla(hex: &str) -> Hsla {
    let trimmed = hex.trim();
    if let Some(stripped) = trimmed.strip_prefix('#') {
        let expanded = if stripped.len() == 3 || stripped.len() == 4 {
            stripped
                .chars()
                .flat_map(|c| [c, c])
                .collect::<String>()
        } else {
            stripped.to_string()
        };
        if expanded.len() >= 6 {
            let r = u8::from_str_radix(&expanded[0..2], 16).unwrap_or(0) as f32 / 255.0;
            let g = u8::from_str_radix(&expanded[2..4], 16).unwrap_or(0) as f32 / 255.0;
            let b = u8::from_str_radix(&expanded[4..6], 16).unwrap_or(0) as f32 / 255.0;
            let a = if expanded.len() >= 8 {
                u8::from_str_radix(&expanded[6..8], 16).unwrap_or(255) as f32 / 255.0
            } else {
                1.0
            };
            return Rgba { r, g, b, a }.into();
        }
    }
    Rgba {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 1.0,
    }
    .into()
}

pub fn app_bg(mode: ThemeMode) -> Hsla {
    match mode {
        ThemeMode::Light => hex_to_hsla("#f5f5f5"),
        ThemeMode::Dark => hex_to_hsla("#212529"),
    }
}

pub fn app_card_bg(mode: ThemeMode) -> Hsla {
    match mode {
        ThemeMode::Light => hex_to_hsla("#ffffff"),
        ThemeMode::Dark => hex_to_hsla("#2b3035"),
    }
}

pub fn app_text(mode: ThemeMode) -> Hsla {
    match mode {
        ThemeMode::Light => hex_to_hsla("#252525"),
        ThemeMode::Dark => hex_to_hsla("#f5f5f5"),
    }
}

pub fn app_muted_text(mode: ThemeMode) -> Hsla {
    match mode {
        ThemeMode::Light => hex_to_hsla("#6c757d"),
        ThemeMode::Dark => hex_to_hsla("#adb5bd"),
    }
}

pub fn app_border(mode: ThemeMode) -> Hsla {
    match mode {
        ThemeMode::Light => Rgba {
            r: 0.25,
            g: 0.25,
            b: 0.25,
            a: 0.12,
        }
        .into(),
        ThemeMode::Dark => Rgba {
            r: 0.75,
            g: 0.75,
            b: 0.75,
            a: 0.14,
        }
        .into(),
    }
}

pub fn accent_blue() -> Hsla {
    hex_to_hsla("#2979ff")
}

pub fn platform_icon(platform: TelegramPlatform) -> IconName {
    match platform {
        TelegramPlatform::Ios => IconName::Apple,
        TelegramPlatform::Android => IconName::Smartphone,
        TelegramPlatform::Tdesktop => IconName::Monitor,
        TelegramPlatform::Macos => IconName::Laptop,
        TelegramPlatform::Web => IconName::Globe,
        TelegramPlatform::Weba => IconName::Compass,
    }
}
