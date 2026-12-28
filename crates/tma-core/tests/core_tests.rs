use std::collections::BTreeMap;
use tma_core::color::{is_color_dark, is_hex_color};
use tma_core::general::{
    get_name_initials, is_valid_bot_token, is_valid_numeric_id, is_valid_url, is_valid_username,
    string_to_color, string_to_color_dark,
};
use tma_core::ietf::IETF_LANGUAGES;
use tma_core::models::{ActiveUser, Preferences, TelegramPlatform, ThemeMode};
use tma_core::telegram::{
    build_receive_event_js, build_tg_web_app_fragment, haptic_shake_timeout_ms,
    tg_web_app_data_hash,
};
use tma_core::themes::{all_theme_css_vars, theme_params};
use tma_core::viewport::{find_viewport_preset, viewport_presets};

#[test]
fn test_hmac_init_data_hash_matches_telegram_spec() {
    let mut data = BTreeMap::new();
    data.insert("auth_date".to_string(), "1700000000".to_string());
    data.insert("query_id".to_string(), "SomeRandomQueryID".to_string());
    data.insert("signature".to_string(), "SomeFakeSignature".to_string());
    data.insert(
        "user".to_string(),
        r#"{"id":1234567890,"first_name":"John","photo_url":"https://picsum.photos/256/256","language_code":"en"}"#.to_string(),
    );
    data.insert("hash".to_string(), "ignored".to_string());

    let token = "123456789:ABCdefGHIjklMNOpqrsTUVwxyz123456789";
    let hash = tg_web_app_data_hash(&data, token);
    assert_eq!(
        hash,
        "c3161eb48440ca3a1bb6b04d99fd1f1a12e723c22e733a6ac0ef07b1d15e5506"
    );
}

#[test]
fn test_build_tg_web_app_fragment_contains_expected_params() {
    let frag = build_tg_web_app_fragment(
        TelegramPlatform::Ios,
        ThemeMode::Dark,
        None,
        Some("123456789:ABCdefGHIjklMNOpqrsTUVwxyz123456789"),
        1700000000,
    );
    assert!(frag.starts_with('#'));
    assert!(frag.contains("tgWebAppData="));
    assert!(frag.contains("tgWebAppVersion=7.10"));
    assert!(frag.contains("tgWebAppPlatform=ios"));
    assert!(frag.contains("tgWebAppThemeParams="));
}

#[test]
fn test_build_receive_event_js_per_platform() {
    let payload = serde_json::json!({ "button_id": "ok" });
    let ios_js = build_receive_event_js(TelegramPlatform::Ios, "popup_closed", &payload);
    assert!(ios_js.contains("window.Telegram.WebView.receiveEvent('popup_closed'"));

    let desktop_js = build_receive_event_js(TelegramPlatform::Tdesktop, "theme_changed", &payload);
    assert!(desktop_js.contains("window.TelegramGameProxy.receiveEvent('theme_changed'"));

    let web_js = build_receive_event_js(TelegramPlatform::Web, "viewport_changed", &payload);
    assert!(web_js.contains("iframe#tma-webview-iframe"));
    assert!(web_js.contains("postMessage"));
}

#[test]
fn test_color_helpers() {
    assert!(is_hex_color("#fff"));
    assert!(is_hex_color("#ffffff"));
    assert!(is_hex_color("#11223344"));
    assert!(!is_hex_color("ffffff"));
    assert!(!is_hex_color("#12"));

    assert!(is_color_dark("#000000"));
    assert!(is_color_dark("#212d3b"));
    assert!(!is_color_dark("#ffffff"));
    assert!(!is_color_dark("#f8f8f8"));
    assert!(is_color_dark("rgb(10, 10, 10)"));
    assert!(!is_color_dark("rgb(240, 240, 240)"));
}

#[test]
fn test_general_helpers_and_validators() {
    assert_eq!(get_name_initials("My Mini App"), "MA");
    assert_eq!(get_name_initials("SimpList"), "S");
    assert_eq!(get_name_initials("   "), "");

    assert!(string_to_color("abc123").starts_with('#'));
    assert_eq!(string_to_color("abc123").len(), 7);
    assert!(string_to_color_dark("abc123").starts_with('#'));

    assert!(is_valid_url("http://localhost:8080"));
    assert!(is_valid_url("https://example.com/app"));
    assert!(is_valid_url("http://127.0.0.1:3000"));
    assert!(!is_valid_url("not a url"));
    assert!(!is_valid_url(""));

    assert!(is_valid_bot_token("123456789:ABCdefGHIjklMNOpqrsTUVwxyz123456789"));
    assert!(!is_valid_bot_token("123:short"));

    assert!(is_valid_username("John_Doe"));
    assert!(!is_valid_username("1bad"));
    assert!(!is_valid_username("ab"));

    assert!(is_valid_numeric_id("1234567890"));
    assert!(!is_valid_numeric_id("123abc"));
}

#[test]
fn test_themes_viewports_ietf_and_preferences_defaults() {
    assert_eq!(all_theme_css_vars().len(), 6 * 2 * 15);
    assert_eq!(theme_params(TelegramPlatform::Android, ThemeMode::Light).header_bg_color, "#527da3");
    assert_eq!(viewport_presets(TelegramPlatform::Ios).len(), 5);
    assert_eq!(find_viewport_preset(TelegramPlatform::Ios, 414).height, 896);
    assert!(IETF_LANGUAGES.contains(&"en"));
    assert!(IETF_LANGUAGES.contains(&"fa"));

    let prefs = Preferences::default();
    assert_eq!(prefs.ui.scale, 0.9);
    assert_eq!(prefs.project.floating_window_size, 420);
    assert_eq!(prefs.users.active, ActiveUser::None("none".to_string()));
    let json = serde_json::to_string(&prefs).unwrap();
    let parsed: Preferences = serde_json::from_str(&json).unwrap();
    assert_eq!(parsed, prefs);

    assert_eq!(
        haptic_shake_timeout_ms(&serde_json::json!({"type": "selection_change"})),
        50
    );
    assert_eq!(
        haptic_shake_timeout_ms(&serde_json::json!({"type": "impact", "impact_style": "rigid"})),
        400
    );
}
