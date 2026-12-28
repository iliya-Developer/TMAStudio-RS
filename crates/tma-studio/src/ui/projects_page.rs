use crate::state::AppStore;
use crate::ui::colors::{
    accent_blue, app_border, app_card_bg, app_muted_text, app_text, hex_to_hsla,
};
use crate::ui::dialogs::{
    open_create_project_dialog, open_edit_project_dialog, open_remove_project_dialog,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::kbd::Kbd;
use gpui_kit::component::menu::{ContextMenuExt as _, PopupMenuItem};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{Icon, Sizable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    App, InteractiveElement as _, IntoElement, ParentElement as _, StatefulInteractiveElement as _,
    Styled as _, div, px,
};
use tma_core::general::{get_name_initials, string_to_color_dark};

pub fn render_projects_page(cx: &App) -> impl IntoElement {
    let store = cx.global::<AppStore>();
    let mode = store.preferences.theme_mode;
    let projects = store.preferences.projects.clone();
    let open_tabs: Vec<String> = store.tabs.iter().map(|t| t.id.clone()).collect();

    if projects.is_empty() {
        let super_key = if cfg!(target_os = "macos") {
            "⌘"
        } else {
            "Ctrl"
        };
        let shortcuts: &[(&str, String)] = &[
            ("New Project", format!("{super_key} + N")),
            ("New User", format!("{super_key} + U")),
            ("Toggle Sidebar", format!("{super_key} + B")),
            ("Close Tab", format!("{super_key} + W")),
            ("Open Preferences", format!("{super_key} + ,")),
            ("Switch Tab", "Ctrl + Tab".to_string()),
        ];

        return div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_6()
            .p_8()
            .child(
                div()
                    .w(px(360.))
                    .rounded_xl()
                    .bg(app_card_bg(mode))
                    .border_1()
                    .border_color(app_border(mode))
                    .p_5()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .children(shortcuts.iter().map(|(label, combo)| {
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(app_muted_text(mode))
                                    .child(*label),
                            )
                            .child(Kbd::label(combo.clone()))
                    })),
            )
            .child(
                Button::new("empty-create-project")
                    .primary()
                    .large()
                    .bg(accent_blue())
                    .icon(Icon::new(IconName::Plus).size(px(16.)))
                    .label("Create New Project")
                    .on_click(|_, window, cx| {
                        open_create_project_dialog(window, cx);
                    }),
            )
            .into_any_element();
    }

    div()
        .size_full()
        .overflow_y_scrollbar()
        .p_8()
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap_5()
                .children(projects.into_iter().enumerate().map(|(idx, project)| {
                    let pid_open = project.id.clone();
                    let pid_ctx = project.id.clone();
                    let is_open = open_tabs.iter().any(|id| id == &format!("project-{}", project.id));
                    let avatar_bg = hex_to_hsla(&string_to_color_dark(&project.id));
                    let initials = get_name_initials(&project.name);

                    div()
                        .id(("project-card", idx))
                        .relative()
                        .w(px(240.))
                        .p_4()
                        .rounded_xl()
                        .bg(app_card_bg(mode))
                        .border_1()
                        .border_color(if is_open {
                            accent_blue()
                        } else {
                            app_border(mode)
                        })
                        .shadow_sm()
                        .cursor_pointer()
                        .hover(|s| s.border_color(accent_blue()))
                        .flex()
                        .items_center()
                        .gap_3()
                        .on_click(move |_, _, cx| {
                            let store = cx.global_mut::<AppStore>();
                            store.open_project_tab(&pid_open);
                            crate::state::sync_all_webview_visibility(cx);
                            cx.refresh_windows();
                        })
                        .context_menu(move |menu, _, _| {
                            let pid_1 = pid_ctx.clone();
                            let pid_2 = pid_ctx.clone();
                            let pid_3 = pid_ctx.clone();
                            menu.item(
                                PopupMenuItem::new("Open Project").on_click(move |_, _, cx| {
                                    let store = cx.global_mut::<AppStore>();
                                    store.open_project_tab(&pid_1);
                                    crate::state::sync_all_webview_visibility(cx);
                                    cx.refresh_windows();
                                }),
                            )
                            .separator()
                            .item(
                                PopupMenuItem::new("Edit Project").on_click(move |_, window, cx| {
                                    open_edit_project_dialog(pid_2.clone(), window, cx);
                                }),
                            )
                            .separator()
                            .item(
                                PopupMenuItem::new("Delete Project").on_click(
                                    move |_, window, cx| {
                                        open_remove_project_dialog(pid_3.clone(), window, cx);
                                    },
                                ),
                            )
                        })
                        .child(
                            div()
                                .size(px(44.))
                                .rounded_full()
                                .bg(avatar_bg)
                                .flex_shrink_0()
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_sm()
                                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                .text_color(hex_to_hsla("#ffffff"))
                                .child(initials),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.))
                                .flex()
                                .flex_col()
                                .gap_0p5()
                                .child(
                                    div()
                                        .text_sm()
                                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                        .text_color(app_text(mode))
                                        .truncate()
                                        .child(project.name),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(app_muted_text(mode))
                                        .truncate()
                                        .child(project.url),
                                ),
                        )
                        .when(is_open, |card| {
                            card.child(
                                div()
                                    .size(px(8.))
                                    .rounded_full()
                                    .bg(accent_blue())
                                    .flex_shrink_0(),
                            )
                        })
                })),
        )
        .into_any_element()
}
