use regex::Regex;
use std::sync::OnceLock;
use url::Url;

pub fn string_to_color(s: &str) -> String {
    let mut hash: i32 = 0;
    for code in s.encode_utf16() {
        hash = (code as i32).wrapping_add(hash.wrapping_shl(5).wrapping_sub(hash));
    }
    let mut color = String::from("#");
    for i in 0..3 {
        let value = (hash >> (i * 8)) & 0xff;
        color.push_str(&format!("{value:02x}"));
    }
    color
}

pub fn string_to_color_dark(s: &str) -> String {
    let mut hash: i32 = 0;
    for code in s.encode_utf16() {
        hash = (code as i32).wrapping_add(hash.wrapping_shl(5).wrapping_sub(hash));
    }
    let mut color = String::from("#");
    for i in 0..3 {
        let value = ((hash >> (i * 8)) & 0xff).min(180);
        color.push_str(&format!("{value:02x}"));
    }
    color
}

pub fn get_name_initials(name: &str) -> String {
    let parts: Vec<char> = name
        .trim()
        .split_whitespace()
        .filter_map(|part| part.chars().next())
        .collect();

    match parts.len() {
        0 => String::new(),
        1 => parts[0].to_string(),
        n => format!("{}{}", parts[0], parts[n - 1]),
    }
}

pub fn is_valid_url(raw: &str) -> bool {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.contains(char::is_whitespace) {
        return false;
    }
    let candidate = if trimmed.contains("://") {
        trimmed.to_string()
    } else {
        format!("http://{trimmed}")
    };
    let Ok(parsed) = Url::parse(&candidate) else {
        return false;
    };
    if !matches!(parsed.scheme(), "http" | "https") {
        return false;
    }
    let Some(host) = parsed.host_str() else {
        return false;
    };
    if host.eq_ignore_ascii_case("localhost") {
        return true;
    }
    if host.parse::<std::net::IpAddr>().is_ok() {
        return true;
    }
    host.contains('.') && !host.starts_with('.') && !host.ends_with('.')
}

pub fn is_valid_bot_token(token: &str) -> bool {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| Regex::new(r"^\d{9,16}:[A-Za-z0-9_-]{32,}$").unwrap());
    re.is_match(token)
}

pub fn is_valid_username(username: &str) -> bool {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| Regex::new(r"^[a-zA-Z][a-zA-Z0-9_]{3,31}$").unwrap());
    re.is_match(username)
}

pub fn is_valid_numeric_id(id: &str) -> bool {
    !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit())
}
