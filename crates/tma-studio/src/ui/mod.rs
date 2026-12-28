pub mod colors;
pub mod device_frames;
pub mod dialogs;
pub mod floating_window;
pub mod main_window;
pub mod popups;
pub mod preferences_page;
pub mod project_page;
pub mod projects_page;
pub mod titlebar;
pub mod viewport;
pub mod welcome;

gpui_kit::actions!(
    tma_studio,
    [
        NewProject,
        NewUser,
        CloseActiveTab,
        ToggleSidebar,
        OpenPreferences,
        NextTab,
        PrevTab,
        CloseModal,
        MoreMenuSettings,
        MoreMenuReload,
        MoreMenuClose,
        MoreMenuBack,
    ]
);
