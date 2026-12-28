use crate::assets::iframe_html_bytes;
#[cfg(not(target_os = "macos"))]
use crate::store::partition_dir;
use async_channel::Sender;
use gpui_kit::{App, AppContext as _, Entity, Window};
use gpui_webview::WebView;
use std::time::{SystemTime, UNIX_EPOCH};
use tma_core::models::{Project, TelegramMethodEvent, TelegramPlatform, ThemeMode, User};
use tma_core::telegram::build_tg_web_app_fragment;
use wry::http::{Response, header::CONTENT_TYPE};
use wry::{NewWindowResponse, PageLoadEvent, WebContext, WebViewBuilder};

#[cfg(target_os = "macos")]
use wry::WebViewBuilderExtDarwin as _;

pub const GUEST_INIT_SCRIPT: &str = r#"
(() => {
  if (window.__tmaStudioBridgeInstalled) return;
  window.__tmaStudioBridgeInstalled = true;

  const sendToHost = (eventType, eventData) => {
    try {
      let parsed = eventData;
      if (typeof eventData === "string") {
        try { parsed = JSON.parse(eventData); } catch (_) { parsed = eventData; }
      }
      if (window.ipc && typeof window.ipc.postMessage === "function") {
        window.ipc.postMessage(JSON.stringify({
          eventType: String(eventType || ""),
          eventData: parsed === undefined ? null : parsed
        }));
      }
    } catch (_) {}
  };

  window.TelegramWebviewProxy = {
    postEvent(eventType, eventData) {
      sendToHost(eventType, eventData);
    }
  };

  if (!window.external) {
    window.external = {};
  }
  if (typeof window.external.notify !== "function") {
    window.external.notify = (raw) => {
      try {
        const msg = typeof raw === "string" ? JSON.parse(raw) : raw;
        if (msg && msg.eventType) {
          sendToHost(msg.eventType, msg.eventData);
        }
      } catch (_) {}
    };
  }

  window.addEventListener("message", (event) => {
    try {
      const iframe = document.querySelector("iframe#tma-webview-iframe");
      if (iframe && event.source === iframe.contentWindow) {
        const payload = typeof event.data === "string" ? JSON.parse(event.data) : event.data;
        if (payload && payload.eventType) {
          sendToHost(payload.eventType, payload.eventData);
        }
      }
    } catch (_) {}
  });
})();
"#;

pub const SCROLLBAR_HIDE_JS: &str = r#"
(() => {
  if (document.getElementById("__tma_studio_scrollbar_css")) return;
  const style = document.createElement("style");
  style.id = "__tma_studio_scrollbar_css";
  style.textContent = "::-webkit-scrollbar { width: 0px !important; height: 0px !important; display: none !important; }";
  (document.head || document.documentElement).appendChild(style);
})();
"#;

pub fn platform_user_agent(platform: TelegramPlatform) -> &'static str {
    match platform {
        TelegramPlatform::Android => {
            "Mozilla/5.0 (Linux; Android 14; SM-S918B) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0.0.0 Mobile Safari/537.36"
        }
        TelegramPlatform::Ios => {
            "Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Mobile/15E148 Safari/604.1"
        }
        TelegramPlatform::Macos => {
            "Mozilla/5.0 (Macintosh; Intel Mac OS X 14_6) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.6 Safari/605.1.15"
        }
        TelegramPlatform::Tdesktop | TelegramPlatform::Web | TelegramPlatform::Weba => {
            "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0.0.0 Safari/537.36"
        }
    }
}

pub fn build_target_url(
    project: &Project,
    platform: TelegramPlatform,
    mode: ThemeMode,
    user: Option<&User>,
) -> String {
    let auth_date = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(1_700_000_000);
    let fragment = build_tg_web_app_fragment(
        platform,
        mode,
        user,
        project.token.as_deref(),
        auth_date,
    );
    let full_url = format!("{}{}", project.url.trim(), fragment);
    if platform.is_web_iframe() {
        let encoded: String = url::form_urlencoded::byte_serialize(full_url.as_bytes()).collect();
        #[cfg(target_os = "windows")]
        {
            format!("http://tma.localhost/iframe.html#/?url={encoded}")
        }
        #[cfg(not(target_os = "windows"))]
        {
            format!("tma://localhost/iframe.html#/?url={encoded}")
        }
    } else {
        full_url
    }
}

#[cfg(target_os = "macos")]
fn partition_uuid(project_id: &str, platform: TelegramPlatform) -> [u8; 16] {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let key = format!("{project_id}-{}", platform.as_str());
    let mut h1 = DefaultHasher::new();
    key.hash(&mut h1);
    let a = h1.finish().to_le_bytes();
    let mut h2 = DefaultHasher::new();
    format!("tma:{key}").hash(&mut h2);
    let b = h2.finish().to_le_bytes();
    let mut out = [0u8; 16];
    out[..8].copy_from_slice(&a);
    out[8..].copy_from_slice(&b);
    out
}

pub fn wry_theme(mode: ThemeMode) -> wry::Theme {
    match mode {
        ThemeMode::Dark => wry::Theme::Dark,
        ThemeMode::Light => wry::Theme::Light,
    }
}

pub fn build_tma_webview(
    project: &Project,
    platform: TelegramPlatform,
    mode: ThemeMode,
    user: Option<&User>,
    ipc_tx: Sender<TelegramMethodEvent>,
    load_tx: Sender<bool>,
    window: &mut Window,
    cx: &mut App,
) -> anyhow::Result<(Entity<WebView>, WebContext)> {
    let target_url = build_target_url(project, platform, mode, user);

    #[cfg(target_os = "linux")]
    if !gtk::is_initialized_main_thread() {
        gtk::gdk::set_allowed_backends("x11");
        gtk::init().map_err(|e| anyhow::anyhow!("GTK init failed: {e}"))?;
    }

    #[cfg(not(target_os = "macos"))]
    let mut web_context = {
        let dir = partition_dir(&project.id, platform);
        let _ = std::fs::create_dir_all(&dir);
        WebContext::new(Some(dir))
    };
    #[cfg(target_os = "macos")]
    let mut web_context = WebContext::new(None);

    #[cfg_attr(not(target_os = "macos"), allow(unused_mut))]
    let mut builder = WebViewBuilder::new_with_web_context(&mut web_context)
        .with_url(&target_url)
        .with_user_agent(platform_user_agent(platform))
        .with_devtools(true)
        .with_initialization_script(GUEST_INIT_SCRIPT)
        .with_custom_protocol("tma".into(), |_id, _req| {
            Response::builder()
                .status(200)
                .header(CONTENT_TYPE, "text/html; charset=utf-8")
                .body(iframe_html_bytes())
                .unwrap_or_else(|_| Response::new(std::borrow::Cow::Borrowed(b"")))
        })
        .with_ipc_handler(move |req| {
            let body = req.body();
            if let Ok(ev) = serde_json::from_str::<TelegramMethodEvent>(body) {
                let _ = ipc_tx.try_send(ev);
            }
        })
        .with_new_window_req_handler(|url, _features| {
            if url.starts_with("http://") || url.starts_with("https://") {
                let _ = open::that_detached(&url);
            }
            NewWindowResponse::Deny
        })
        .with_on_page_load_handler(move |event, _url| {
            if matches!(event, PageLoadEvent::Finished) {
                let _ = load_tx.try_send(true);
            }
        });

    #[cfg(target_os = "macos")]
    {
        builder = builder.with_data_store_identifier(partition_uuid(&project.id, platform));
    }

    let webview = WebView::build(builder, window, cx)?;
    let _ = webview.set_theme(wry_theme(mode));
    let entity = cx.new(|_| webview);
    Ok((entity, web_context))
}
