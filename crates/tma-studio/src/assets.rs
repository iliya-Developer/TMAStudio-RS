use gpui_kit::assets::AllAssets;
use gpui_kit::{
    App, AssetSource, DevicePixels, Global, RenderImage, Result, SharedString, SvgSize, size,
};
use rust_embed::RustEmbed;
use std::borrow::Cow;
use std::sync::Arc;

#[derive(RustEmbed)]
#[folder = "../../assets"]
pub struct EmbeddedAssets;

#[derive(RustEmbed)]
#[folder = "../../icons"]
pub struct EmbeddedIcons;

#[derive(Clone, Copy, Default)]
pub struct CombinedAssets;

impl AssetSource for CombinedAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if let Some(file) = EmbeddedAssets::get(path) {
            return Ok(Some(file.data));
        }
        if let Some(file) = EmbeddedIcons::get(path) {
            return Ok(Some(file.data));
        }
        AllAssets.load(path)
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut out: Vec<SharedString> = EmbeddedAssets::iter()
            .filter(|p| p.starts_with(path))
            .map(|p| SharedString::from(p.into_owned()))
            .collect();
        out.extend(
            EmbeddedIcons::iter()
                .filter(|p| p.starts_with(path))
                .map(|p| SharedString::from(p.into_owned())),
        );
        if let Ok(lucide) = AllAssets.list(path) {
            out.extend(lucide);
        }
        Ok(out)
    }
}

pub fn register_fonts(cx: &App) {
    if let Some(font) = EmbeddedAssets::get("fonts/Inter/Inter-VariableFont_opsz,wght.ttf") {
        let _ = cx.text_system().add_fonts(vec![font.data]);
    }
}

pub fn iframe_html_bytes() -> Cow<'static, [u8]> {
    EmbeddedAssets::get("iframe.html")
        .map(|f| f.data)
        .unwrap_or_else(|| Cow::Borrowed(b"<!doctype html><html><body></body></html>"))
}

pub fn window_icon_rgba() -> Option<Arc<image::RgbaImage>> {
    let file = EmbeddedIcons::get("icon.png")?;
    let img = image::load_from_memory(&file.data).ok()?.into_rgba8();
    Some(Arc::new(img))
}

pub fn tray_icon_rgba() -> Option<(Vec<u8>, u32, u32)> {
    let file = EmbeddedIcons::get("tray.png").or_else(|| EmbeddedIcons::get("32x32.png"))?;
    let img = image::load_from_memory(&file.data).ok()?.into_rgba8();
    let (w, h) = img.dimensions();
    Some((img.into_raw(), w, h))
}

#[derive(Clone)]
pub struct DeviceFrameImages {
    pub iphone: Option<Arc<RenderImage>>,
    pub android: Option<Arc<RenderImage>>,
    pub pattern_1: Option<Arc<RenderImage>>,
    pub pattern_2: Option<Arc<RenderImage>>,
    pub pattern_3: Option<Arc<RenderImage>>,
}

impl Global for DeviceFrameImages {}

fn rasterize_svg(cx: &App, path: &str, width: i32, height: i32) -> Option<Arc<RenderImage>> {
    let file = EmbeddedAssets::get(path)?;
    let renderer = cx.svg_renderer();
    let parsed = renderer.parse_svg(&file.data).ok()?;
    renderer
        .render_parsed(
            &parsed,
            SvgSize::ExactSize(size(DevicePixels(width), DevicePixels(height))),
        )
        .ok()
}

pub fn init_device_frame_images(cx: &mut App) {
    let images = DeviceFrameImages {
        iphone: rasterize_svg(cx, "devices/iPhone-16-Pro.svg", 754, 1554),
        android: rasterize_svg(cx, "devices/Samsung-S22.svg", 754, 1554),
        pattern_1: rasterize_svg(cx, "patterns/pattern-1.svg", 512, 512),
        pattern_2: rasterize_svg(cx, "patterns/pattern-2.svg", 512, 512),
        pattern_3: rasterize_svg(cx, "patterns/pattern-3.svg", 512, 512),
    };
    cx.set_global(images);
}
