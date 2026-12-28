#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod assets;
mod state;
mod store;
mod ui;
mod webview_bridge;

use crate::assets::{CombinedAssets, init_device_frame_images, register_fonts};
use crate::state::AppStore;
use crate::ui::main_window::open_main_window;
use crate::ui::welcome::open_welcome_window;
use crate::ui::{
    CloseActiveTab, CloseModal, NewProject, NewUser, NextTab, OpenPreferences, PrevTab,
    ToggleSidebar,
};
use gpui_kit::KeyBinding;

fn main() {
    #[cfg(target_os = "windows")]
    unsafe {
        std::env::set_var("GPUI_DISABLE_DIRECT_COMPOSITION", "true");
    }

    #[cfg(target_os = "linux")]
    let app = gpui_kit::platform::linux(gpui_kit::WindowingModes::X11);
    #[cfg(not(target_os = "linux"))]
    let app = gpui_kit::application();

    app.with_assets(CombinedAssets).run(|cx| {
        gpui_kit::init(cx);
        register_fonts(cx);
        init_device_frame_images(cx);
        AppStore::init(cx);

        #[cfg(target_os = "macos")]
        cx.bind_keys([
            KeyBinding::new("cmd-n", NewProject, None),
            KeyBinding::new("cmd-u", NewUser, None),
            KeyBinding::new("cmd-w", CloseActiveTab, None),
            KeyBinding::new("cmd-b", ToggleSidebar, None),
            KeyBinding::new("cmd-,", OpenPreferences, None),
            KeyBinding::new("ctrl-tab", NextTab, None),
            KeyBinding::new("ctrl-shift-tab", PrevTab, None),
            KeyBinding::new("escape", CloseModal, None),
        ]);

        #[cfg(not(target_os = "macos"))]
        cx.bind_keys([
            KeyBinding::new("ctrl-n", NewProject, None),
            KeyBinding::new("ctrl-u", NewUser, None),
            KeyBinding::new("ctrl-w", CloseActiveTab, None),
            KeyBinding::new("ctrl-b", ToggleSidebar, None),
            KeyBinding::new("ctrl-,", OpenPreferences, None),
            KeyBinding::new("ctrl-tab", NextTab, None),
            KeyBinding::new("ctrl-shift-tab", PrevTab, None),
            KeyBinding::new("escape", CloseModal, None),
        ]);

        let skip_intro = cx.global::<AppStore>().preferences.intro.skip;
        if skip_intro {
            open_main_window(cx);
        } else {
            open_welcome_window(cx);
        }
    });
}
