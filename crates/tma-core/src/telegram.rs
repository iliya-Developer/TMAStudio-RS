use crate::models::{TelegramPlatform, ThemeMode, User};
use crate::themes::theme_params;
use hmac::{Hmac, Mac};
use sha2::Sha256;
use std::collections::BTreeMap;
use url::form_urlencoded;

pub const TG_WEB_APP_VERSION: &str = "7.10";

type HmacSha256 = Hmac<Sha256>;

pub fn default_guest_user() -> User {
    User {
        id: 1234567890,
        first_name: "John".to_string(),
        last_name: None,
        username: None,
        photo_url: Some("https://picsum.photos/256/256".to_string()),
        language_code: Some("en".to_string()),
        is_premium: None,
        allows_write_to_pm: None,
    }
}

pub fn tg_web_app_data_hash(web_app_data: &BTreeMap<String, String>, token: &str) -> String {
    let init_data_string = web_app_data
        .iter()
        .filter(|(k, _)| k.as_str() != "hash")
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join("\n")
        .replace('/', "\\/");

    let mut secret_mac =
        HmacSha256::new_from_slice(b"WebAppData").expect("HMAC accepts any key length");
    secret_mac.update(token.as_bytes());
    let secret_key = secret_mac.finalize().into_bytes();

    let mut data_mac =
        HmacSha256::new_from_slice(&secret_key).expect("HMAC accepts any key length");
    data_mac.update(init_data_string.as_bytes());
    hex::encode(data_mac.finalize().into_bytes())
}

pub fn build_tg_web_app_fragment(
    platform: TelegramPlatform,
    mode: ThemeMode,
    user: Option<&User>,
    token: Option<&str>,
    auth_date_unix: u64,
) -> String {
    let effective_user = user.cloned().unwrap_or_else(default_guest_user);
    let user_json = serde_json::to_string(&effective_user).unwrap_or_else(|_| "{}".to_string());

    let mut web_app_data = BTreeMap::new();
    web_app_data.insert("auth_date".to_string(), auth_date_unix.to_string());
    web_app_data.insert("query_id".to_string(), "SomeRandomQueryID".to_string());
    web_app_data.insert("user".to_string(), user_json);
    web_app_data.insert("signature".to_string(), "SomeFakeSignature".to_string());

    let effective_token = match token {
        Some(t) if !t.is_empty() => t,
        _ => "Nothing!",
    };
    let hash = tg_web_app_data_hash(&web_app_data, effective_token);
    web_app_data.insert("hash".to_string(), hash);

    let mut web_app_data_serializer = form_urlencoded::Serializer::new(String::new());
    for (k, v) in &web_app_data {
        web_app_data_serializer.append_pair(k, v);
    }
    let web_app_data_encoded = web_app_data_serializer.finish();

    let theme_json = serde_json::to_string(&theme_params(platform, mode))
        .unwrap_or_else(|_| "{}".to_string());

    let mut fragment_serializer = form_urlencoded::Serializer::new(String::new());
    fragment_serializer.append_pair("tgWebAppData", &web_app_data_encoded);
    fragment_serializer.append_pair("tgWebAppVersion", TG_WEB_APP_VERSION);
    fragment_serializer.append_pair("tgWebAppPlatform", platform.as_str());
    fragment_serializer.append_pair("tgWebAppThemeParams", &theme_json);

    format!("#{}", fragment_serializer.finish())
}

pub fn build_receive_event_js(
    platform: TelegramPlatform,
    event_type: &str,
    event_data: &serde_json::Value,
) -> String {
    let event_type_escaped = event_type.replace('\\', "\\\\").replace('\'', "\\'");
    let event_data_json = serde_json::to_string(event_data).unwrap_or_else(|_| "{}".to_string());
    let event_data_escaped = event_data_json.replace('\\', "\\\\").replace('\'', "\\'");

    match platform {
        TelegramPlatform::Android | TelegramPlatform::Ios => format!(
            "window.Telegram && window.Telegram.WebView && window.Telegram.WebView.receiveEvent('{event_type_escaped}', JSON.parse('{event_data_escaped}'));"
        ),
        TelegramPlatform::Tdesktop | TelegramPlatform::Macos => format!(
            "window.TelegramGameProxy && window.TelegramGameProxy.receiveEvent('{event_type_escaped}', JSON.parse('{event_data_escaped}'));"
        ),
        TelegramPlatform::Web | TelegramPlatform::Weba => {
            let envelope = serde_json::json!({
                "eventType": event_type,
                "eventData": event_data,
            });
            let envelope_escaped = serde_json::to_string(&envelope)
                .unwrap_or_else(|_| "{}".to_string())
                .replace('\\', "\\\\")
                .replace('\'', "\\'");
            format!(
                "document.querySelector('iframe#tma-webview-iframe')?.contentWindow?.postMessage('{envelope_escaped}', '*');"
            )
        }
    }
}

pub fn haptic_shake_timeout_ms(event_data: &serde_json::Value) -> u64 {
    match event_data.get("type").and_then(|v| v.as_str()) {
        Some("notification") => match event_data.get("notification_type").and_then(|v| v.as_str()) {
            Some("success") | Some("warning") => 100,
            Some("error") => 300,
            _ => 200,
        },
        Some("impact") => match event_data.get("impact_style").and_then(|v| v.as_str()) {
            Some("light") => 100,
            Some("medium") => 200,
            Some("heavy") => 300,
            Some("rigid") => 400,
            Some("soft") => 150,
            _ => 200,
        },
        Some("selection_change") => 50,
        _ => 200,
    }
}
