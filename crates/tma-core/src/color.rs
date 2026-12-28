pub fn is_hex_color(color: &str) -> bool {
    let Some(hex) = color.strip_prefix('#') else {
        return false;
    };
    matches!(hex.len(), 3 | 4 | 6 | 8) && hex.bytes().all(|b| b.is_ascii_hexdigit())
}

pub fn is_color_dark(color_input: &str) -> bool {
    let trimmed = color_input.trim();
    let (r, g, b) = if trimmed.starts_with("rgb") {
        let inner = trimmed
            .trim_start_matches("rgba(")
            .trim_start_matches("rgb(")
            .trim_end_matches(')');
        let mut parts = inner.split(',').map(|s| s.trim().parse::<f64>().unwrap_or(0.0));
        let r = parts.next().unwrap_or(0.0);
        let g = parts.next().unwrap_or(0.0);
        let b = parts.next().unwrap_or(0.0);
        (r, g, b)
    } else if let Some(hex) = trimmed.strip_prefix('#') {
        let expanded = if hex.len() < 5 {
            hex.chars()
                .flat_map(|c| [c, c])
                .collect::<String>()
        } else {
            hex.to_string()
        };
        let val = u32::from_str_radix(&expanded[..expanded.len().min(6)], 16).unwrap_or(0);
        let r = ((val >> 16) & 0xff) as f64;
        let g = ((val >> 8) & 0xff) as f64;
        let b = (val & 0xff) as f64;
        (r, g, b)
    } else {
        (0.0, 0.0, 0.0)
    };

    let hsp = (0.299 * r * r + 0.587 * g * g + 0.114 * b * b).sqrt();
    hsp <= 127.5
}
