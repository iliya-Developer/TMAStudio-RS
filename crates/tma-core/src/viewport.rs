use crate::models::TelegramPlatform;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ViewportPreset {
    pub name: &'static str,
    pub width: u32,
    pub height: u32,
}

pub fn viewport_presets(platform: TelegramPlatform) -> &'static [ViewportPreset] {
    match platform {
        TelegramPlatform::Android => &[
            ViewportPreset { name: "Samsung Galaxy S23 Ultra", width: 412, height: 915 },
            ViewportPreset { name: "Samsung Galaxy S8+", width: 360, height: 740 },
            ViewportPreset { name: "Xiaomi 12", width: 390, height: 844 },
            ViewportPreset { name: "Samsung Galaxy A54", width: 411, height: 915 },
            ViewportPreset { name: "Xiaomi Redmi Note 12", width: 393, height: 873 },
        ],
        TelegramPlatform::Ios => &[
            ViewportPreset { name: "iPhone SE", width: 375, height: 667 },
            ViewportPreset { name: "iPhone XR", width: 414, height: 896 },
            ViewportPreset { name: "iPhone 16", width: 390, height: 844 },
            ViewportPreset { name: "iPhone 16 Plus", width: 428, height: 926 },
            ViewportPreset { name: "iPhone 16 Pro Max", width: 430, height: 932 },
        ],
        TelegramPlatform::Tdesktop => &[
            ViewportPreset { name: "Default", width: 384, height: 640 },
            ViewportPreset { name: "Zoom 125%", width: 480, height: 800 },
        ],
        TelegramPlatform::Web => &[ViewportPreset { name: "Default", width: 480, height: 640 }],
        TelegramPlatform::Weba => &[ViewportPreset { name: "Default", width: 420, height: 690 }],
        TelegramPlatform::Macos => &[ViewportPreset { name: "Default", width: 400, height: 644 }],
    }
}

pub fn find_viewport_preset(platform: TelegramPlatform, width: u32) -> ViewportPreset {
    let presets = viewport_presets(platform);
    presets
        .iter()
        .copied()
        .find(|p| p.width == width)
        .unwrap_or(presets[0])
}
