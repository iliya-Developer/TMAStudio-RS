use crate::state::{AppStore, sync_all_webview_visibility};
use crate::ui::colors::accent_blue;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::dialog::{DialogClose, DialogFooter};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::notification::Notification;
use gpui_kit::component::select::{SearchableVec, Select, SelectState};
use gpui_kit::component::{IndexPath, WindowExt as _};
use gpui_kit::{
    App, AppContext as _, Focusable as _, ParentElement as _, SharedString, Styled as _, Window,
    div, px,
};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{SystemTime, UNIX_EPOCH};
use tma_core::general::{
    is_valid_bot_token, is_valid_numeric_id, is_valid_url, is_valid_username,
};
use tma_core::ietf::IETF_LANGUAGES;
use tma_core::models::{ActiveUser, Project, ProjectSettingsMap, TelegramPlatform, User};

pub fn begin_modal(cx: &mut App) {
    cx.global_mut::<AppStore>().modal_open_count += 1;
    sync_all_webview_visibility(cx);
}

pub fn end_modal(cx: &mut App) {
    let store = cx.global_mut::<AppStore>();
    store.modal_open_count = store.modal_open_count.saturating_sub(1);
    sync_all_webview_visibility(cx);
    cx.refresh_windows();
}

fn normalize_url(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.contains("://") {
        trimmed.to_string()
    } else {
        format!("http://{trimmed}")
    }
}

fn next_project_id() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(1);
    format!("proj-{nanos}")
}

pub fn open_create_project_dialog(window: &mut Window, cx: &mut App) {
    begin_modal(cx);

    let name_input = cx.new(|cx| InputState::new(window, cx).placeholder("My Mini App"));
    let url_input = cx.new(|cx| InputState::new(window, cx).placeholder("https://localhost:5173"));
    let token_input = cx.new(|cx| {
        InputState::new(window, cx)
            .placeholder("123456789:ABCdef... (optional)")
            .masked(true)
    });
    let name_focus = name_input.clone();
    let win_handle = window.window_handle();
    cx.spawn(async move |cx| {
        let _ = cx.update_window(win_handle, |_, window, cx| {
            name_focus.focus_handle(cx).focus(window, cx);
        });
    })
    .detach();

    window.open_dialog(cx, move |dialog, _, _| {
        let name_in = name_input.clone();
        let url_in = url_input.clone();
        let token_in = token_input.clone();

        dialog
            .title("New Project")
            .width(px(460.))
            .on_close(|_, _, cx| end_modal(cx))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(div().text_xs().font_weight(gpui_kit::FontWeight::MEDIUM).child("Project Name"))
                            .child(Input::new(&name_input)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(div().text_xs().font_weight(gpui_kit::FontWeight::MEDIUM).child("Mini App URL"))
                            .child(Input::new(&url_input)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(div().text_xs().font_weight(gpui_kit::FontWeight::MEDIUM).child("Bot Token (Optional)"))
                            .child(Input::new(&token_input)),
                    ),
            )
            .footer(
                DialogFooter::new()
                    .child(DialogClose::new().trigger(|btn| btn.label("Cancel")))
                    .child(
                        Button::new("create-project-submit")
                            .primary()
                            .bg(accent_blue())
                            .label("Create")
                            .on_click(move |_, window, cx| {
                                let name = name_in.read(cx).value().trim().to_string();
                                let raw_url = url_in.read(cx).value().trim().to_string();
                                let token = token_in.read(cx).value().trim().to_string();

                                if name.is_empty() {
                                    window.push_notification(
                                        Notification::error("Project name is required."),
                                        cx,
                                    );
                                    return;
                                }
                                if !is_valid_url(&raw_url) {
                                    window.push_notification(
                                        Notification::error("Please enter a valid HTTP/HTTPS URL."),
                                        cx,
                                    );
                                    return;
                                }
                                if !token.is_empty() && !is_valid_bot_token(&token) {
                                    window.push_notification(
                                        Notification::error("Bot token format is invalid."),
                                        cx,
                                    );
                                    return;
                                }

                                let project = Project {
                                    id: next_project_id(),
                                    name,
                                    url: normalize_url(&raw_url),
                                    token: if token.is_empty() { None } else { Some(token) },
                                    settings: ProjectSettingsMap::default(),
                                    platforms: Some(
                                        TelegramPlatform::DEFAULT_PROJECT_PLATFORMS.to_vec(),
                                    ),
                                };
                                let project_id = project.id.clone();
                                {
                                    let store = cx.global_mut::<AppStore>();
                                    store.preferences.projects.push(project);
                                    store.open_project_tab(&project_id);
                                    store.save();
                                }
                                window.close_dialog(cx);
                                end_modal(cx);
                                window.push_notification(
                                    Notification::success("Project created."),
                                    cx,
                                );
                            }),
                    ),
            )
    });
}

pub fn open_edit_project_dialog(project_id: String, window: &mut Window, cx: &mut App) {
    let Some(existing) = cx.global::<AppStore>().find_project(&project_id).cloned() else {
        return;
    };
    begin_modal(cx);

    let name_input = cx.new(|cx| {
        InputState::new(window, cx)
            .placeholder("My Mini App")
            .default_value(existing.name.clone())
    });
    let url_input = cx.new(|cx| {
        InputState::new(window, cx)
            .placeholder("https://localhost:5173")
            .default_value(existing.url.clone())
    });
    let token_input = cx.new(|cx| {
        InputState::new(window, cx)
            .placeholder("123456789:ABCdef... (optional)")
            .default_value(existing.token.clone().unwrap_or_default())
            .masked(true)
    });
    let name_focus = name_input.clone();
    let win_handle = window.window_handle();
    cx.spawn(async move |cx| {
        let _ = cx.update_window(win_handle, |_, window, cx| {
            name_focus.focus_handle(cx).focus(window, cx);
        });
    })
    .detach();

    window.open_dialog(cx, move |dialog, _, _| {
        let name_in = name_input.clone();
        let url_in = url_input.clone();
        let token_in = token_input.clone();
        let pid = project_id.clone();

        dialog
            .title("Edit Project")
            .width(px(460.))
            .on_close(|_, _, cx| end_modal(cx))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(div().text_xs().font_weight(gpui_kit::FontWeight::MEDIUM).child("Project Name"))
                            .child(Input::new(&name_input)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(div().text_xs().font_weight(gpui_kit::FontWeight::MEDIUM).child("Mini App URL"))
                            .child(Input::new(&url_input)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(div().text_xs().font_weight(gpui_kit::FontWeight::MEDIUM).child("Bot Token (Optional)"))
                            .child(Input::new(&token_input)),
                    ),
            )
            .footer(
                DialogFooter::new()
                    .child(DialogClose::new().trigger(|btn| btn.label("Cancel")))
                    .child(
                        Button::new("edit-project-submit")
                            .primary()
                            .bg(accent_blue())
                            .label("Save")
                            .on_click(move |_, window, cx| {
                                let name = name_in.read(cx).value().trim().to_string();
                                let raw_url = url_in.read(cx).value().trim().to_string();
                                let token = token_in.read(cx).value().trim().to_string();

                                if name.is_empty() {
                                    window.push_notification(
                                        Notification::error("Project name is required."),
                                        cx,
                                    );
                                    return;
                                }
                                if !is_valid_url(&raw_url) {
                                    window.push_notification(
                                        Notification::error("Please enter a valid HTTP/HTTPS URL."),
                                        cx,
                                    );
                                    return;
                                }
                                if !token.is_empty() && !is_valid_bot_token(&token) {
                                    window.push_notification(
                                        Notification::error("Bot token format is invalid."),
                                        cx,
                                    );
                                    return;
                                }

                                let normalized = normalize_url(&raw_url);
                                let opt_token = if token.is_empty() { None } else { Some(token) };
                                let page_entity = {
                                    let store = cx.global_mut::<AppStore>();
                                    if let Some(proj) = store.find_project_mut(&pid) {
                                        proj.name = name.clone();
                                        proj.url = normalized;
                                        proj.token = opt_token;
                                    }
                                    let tab_id = format!("project-{pid}");
                                    if let Some(tab) = store.tabs.iter_mut().find(|t| t.id == tab_id) {
                                        tab.title = name;
                                    }
                                    store.save();
                                    store.project_views.get(&pid).cloned()
                                };
                                if let Some(page) = page_entity {
                                    page.update(cx, |p, cx| p.reload_all_webviews(window, cx));
                                }
                                window.close_dialog(cx);
                                end_modal(cx);
                                window.push_notification(
                                    Notification::success("Project updated."),
                                    cx,
                                );
                            }),
                    ),
            )
    });
}

pub fn open_remove_project_dialog(project_id: String, window: &mut Window, cx: &mut App) {
    let Some(project) = cx.global::<AppStore>().find_project(&project_id).cloned() else {
        return;
    };
    begin_modal(cx);

    window.open_dialog(cx, move |dialog, _, _| {
        let pid = project_id.clone();
        let pname = project.name.clone();

        dialog
            .title("Delete Project")
            .width(px(400.))
            .on_close(|_, _, cx| end_modal(cx))
            .child(
                div()
                    .text_sm()
                    .child(format!("Are you sure you want to delete \"{pname}\"?")),
            )
            .footer(
                DialogFooter::new()
                    .child(DialogClose::new().trigger(|btn| btn.label("Cancel")))
                    .child(
                        Button::new("remove-project-confirm")
                            .danger()
                            .label("Delete")
                            .on_click(move |_, window, cx| {
                                let floating_handles = {
                                    let store = cx.global_mut::<AppStore>();
                                    store.preferences.projects.retain(|p| p.id != pid);
                                    let tab_id = format!("project-{pid}");
                                    let removed_page = store.close_tab(&tab_id);
                                    store.save();
                                    let keys: Vec<_> = store
                                        .floating_windows
                                        .keys()
                                        .filter(|(id, _)| id == &pid)
                                        .cloned()
                                        .collect();
                                    let handles: Vec<_> = keys
                                        .into_iter()
                                        .filter_map(|k| {
                                            store.floating_views.remove(&k);
                                            store.floating_windows.remove(&k)
                                        })
                                        .collect();
                                    (removed_page, handles)
                                };
                                if let Some(page) = floating_handles.0 {
                                    page.update(cx, |p, cx| p.destroy_all_webviews(cx));
                                }
                                for handle in floating_handles.1 {
                                    let _ = handle.update(cx, |_, win, _| win.remove_window());
                                }
                                window.close_dialog(cx);
                                end_modal(cx);
                                window.push_notification(
                                    Notification::success("Project deleted."),
                                    cx,
                                );
                            }),
                    ),
            )
    });
}

pub fn open_create_user_dialog(window: &mut Window, cx: &mut App) {
    begin_modal(cx);

    let id_input = cx.new(|cx| InputState::new(window, cx).placeholder("123456789"));
    let first_name_input = cx.new(|cx| InputState::new(window, cx).placeholder("John"));
    let last_name_input = cx.new(|cx| InputState::new(window, cx).placeholder("Doe (optional)"));
    let username_input = cx.new(|cx| InputState::new(window, cx).placeholder("johndoe (optional)"));
    let photo_input = cx.new(|cx| {
        InputState::new(window, cx).placeholder("https://picsum.photos/256/256 (optional)")
    });

    let langs: Vec<SharedString> = IETF_LANGUAGES.iter().map(|s| SharedString::from(*s)).collect();
    let en_idx = IETF_LANGUAGES
        .iter()
        .position(|&s| s == "en")
        .map(|row| IndexPath::default().row(row));
    let lang_select = cx.new(|cx| {
        SelectState::new(SearchableVec::new(langs), en_idx, window, cx).searchable(true)
    });

    let is_premium = Rc::new(Cell::new(false));
    let allows_write = Rc::new(Cell::new(true));
    let error_msg: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));

    let id_focus = id_input.clone();
    let win_handle = window.window_handle();
    cx.spawn(async move |cx| {
        let _ = cx.update_window(win_handle, |_, window, cx| {
            id_focus.focus_handle(cx).focus(window, cx);
        });
    })
    .detach();

    window.open_dialog(cx, move |dialog, _, _| {
        let id_in = id_input.clone();
        let fn_in = first_name_input.clone();
        let ln_in = last_name_input.clone();
        let un_in = username_input.clone();
        let ph_in = photo_input.clone();
        let lang_sel = lang_select.clone();
        let prem_flag = is_premium.clone();
        let write_flag = allows_write.clone();
        let prem_toggle = is_premium.clone();
        let write_toggle = allows_write.clone();
        let err_ref = error_msg.clone();

        dialog
            .title("New User")
            .width(px(480.))
            .on_close(|_, _, cx| end_modal(cx))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .flex()
                            .gap_3()
                            .child(
                                div()
                                    .flex_1()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .child(div().text_xs().font_weight(gpui_kit::FontWeight::MEDIUM).child("User ID"))
                                    .child(Input::new(&id_input)),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .child(div().text_xs().font_weight(gpui_kit::FontWeight::MEDIUM).child("Language Code"))
                                    .child(Select::new(&lang_select)),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .gap_3()
                            .child(
                                div()
                                    .flex_1()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .child(div().text_xs().font_weight(gpui_kit::FontWeight::MEDIUM).child("First Name"))
                                    .child(Input::new(&first_name_input)),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .child(div().text_xs().font_weight(gpui_kit::FontWeight::MEDIUM).child("Last Name"))
                                    .child(Input::new(&last_name_input)),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .gap_3()
                            .child(
                                div()
                                    .flex_1()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .child(div().text_xs().font_weight(gpui_kit::FontWeight::MEDIUM).child("Username"))
                                    .child(Input::new(&username_input)),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .child(div().text_xs().font_weight(gpui_kit::FontWeight::MEDIUM).child("Photo URL"))
                                    .child(Input::new(&photo_input)),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_6()
                            .pt_1()
                            .child(
                                Checkbox::new("user-is-premium")
                                    .checked(is_premium.get())
                                    .label("Telegram Premium")
                                    .on_click(move |checked, _, _| {
                                        prem_toggle.set(*checked);
                                    }),
                            )
                            .child(
                                Checkbox::new("user-allows-write")
                                    .checked(allows_write.get())
                                    .label("Allows Write To PM")
                                    .on_click(move |checked, _, _| {
                                        write_toggle.set(*checked);
                                    }),
                            ),
                    ),
            )
            .footer(
                DialogFooter::new()
                    .child(DialogClose::new().trigger(|btn| btn.label("Cancel")))
                    .child(
                        Button::new("create-user-submit")
                            .primary()
                            .bg(accent_blue())
                            .label("Create")
                            .on_click(move |_, window, cx| {
                                let raw_id = id_in.read(cx).value().trim().to_string();
                                let first_name = fn_in.read(cx).value().trim().to_string();
                                let last_name = ln_in.read(cx).value().trim().to_string();
                                let username = un_in.read(cx).value().trim().to_string();
                                let photo_url = ph_in.read(cx).value().trim().to_string();
                                let lang = lang_sel
                                    .read(cx)
                                    .selected_value()
                                    .map(|s| s.to_string())
                                    .unwrap_or_else(|| "en".to_string());

                                if !is_valid_numeric_id(&raw_id) {
                                    window.push_notification(
                                        Notification::error("User ID must be numeric."),
                                        cx,
                                    );
                                    return;
                                }
                                let Ok(uid) = raw_id.parse::<i64>() else {
                                    window.push_notification(
                                        Notification::error("User ID is out of range."),
                                        cx,
                                    );
                                    return;
                                };
                                if first_name.is_empty() {
                                    window.push_notification(
                                        Notification::error("First name is required."),
                                        cx,
                                    );
                                    return;
                                }
                                if !username.is_empty() && !is_valid_username(&username) {
                                    window.push_notification(
                                        Notification::error("Username must be 4-32 alphanumeric/underscore chars starting with a letter."),
                                        cx,
                                    );
                                    return;
                                }
                                if !photo_url.is_empty() && !is_valid_url(&photo_url) {
                                    window.push_notification(
                                        Notification::error("Photo URL must be a valid HTTP/HTTPS URL."),
                                        cx,
                                    );
                                    return;
                                }

                                let duplicate = cx
                                    .global::<AppStore>()
                                    .preferences
                                    .users
                                    .users
                                    .iter()
                                    .any(|u| u.id == uid);
                                if duplicate {
                                    *err_ref.borrow_mut() = Some("Duplicate user ID".to_string());
                                    window.push_notification(
                                        Notification::error("A user with this ID already exists."),
                                        cx,
                                    );
                                    return;
                                }

                                let user = User {
                                    id: uid,
                                    first_name,
                                    last_name: if last_name.is_empty() { None } else { Some(last_name) },
                                    username: if username.is_empty() { None } else { Some(username) },
                                    photo_url: if photo_url.is_empty() {
                                        None
                                    } else {
                                        Some(normalize_url(&photo_url))
                                    },
                                    language_code: Some(lang),
                                    is_premium: Some(prem_flag.get()),
                                    allows_write_to_pm: Some(write_flag.get()),
                                };

                                {
                                    let store = cx.global_mut::<AppStore>();
                                    store.preferences.users.users.push(user);
                                    store.preferences.users.active = ActiveUser::Id(uid);
                                    store.save();
                                }
                                window.close_dialog(cx);
                                end_modal(cx);
                                window.push_notification(
                                    Notification::success("User created."),
                                    cx,
                                );
                            }),
                    ),
            )
    });
}

pub fn user_display_name(user: &User) -> String {
    match &user.last_name {
        Some(last) if !last.is_empty() => format!("{} {last}", user.first_name),
        _ => user.first_name.clone(),
    }
}

pub fn open_remove_user_dialog(user_id: i64, window: &mut Window, cx: &mut App) {
    let Some(user) = cx
        .global::<AppStore>()
        .preferences
        .users
        .users
        .iter()
        .find(|u| u.id == user_id)
        .cloned()
    else {
        return;
    };
    begin_modal(cx);

    window.open_dialog(cx, move |dialog, _, _| {
        let display = user_display_name(&user);
        dialog
            .title("Delete User")
            .width(px(400.))
            .on_close(|_, _, cx| end_modal(cx))
            .child(
                div()
                    .text_sm()
                    .child(format!("Are you sure you want to delete user \"{display}\"?")),
            )
            .footer(
                DialogFooter::new()
                    .child(DialogClose::new().trigger(|btn| btn.label("Cancel")))
                    .child(
                        Button::new("remove-user-confirm")
                            .danger()
                            .label("Delete")
                            .on_click(move |_, window, cx| {
                                {
                                    let store = cx.global_mut::<AppStore>();
                                    store.preferences.users.users.retain(|u| u.id != user_id);
                                    if matches!(store.preferences.users.active, ActiveUser::Id(id) if id == user_id) {
                                        store.preferences.users.active = ActiveUser::None("none".to_string());
                                    }
                                    store.save();
                                }
                                window.close_dialog(cx);
                                end_modal(cx);
                                window.push_notification(
                                    Notification::success("User deleted."),
                                    cx,
                                );
                            }),
                    ),
            )
    });
}
