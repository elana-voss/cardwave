//! The system's notification that a reply is ready, failed or waits for the
//! user's permission to use a tool (`notify`), by Tauri's notification plugin
//! called from here alone: the pages get none of its own commands. When and
//! with which words is the page's (web/src/chat/notify.ts); here only that
//! none shows while one of the app's windows has the focus, and the system's
//! own sound. On Windows also whether Windows lets them show
//! (`windows_notifications`, Settings' line under "Notifications") and its page
//! of notifications (`open_windows_notifications`); this file alone names the
//! `windows` crate in the desktop app.
//!
//! Traps: without a sound named, the toast on Windows is silent, so "Default"
//! (Windows' own notification sound) is always named; on Linux the name is a
//! hint from the freedesktop sound theme, which the desktop may play. Windows
//! is asked about the app id the plugin sends under, which is its own rule
//! repeated here (`app_id`), as the plugin tells it nowhere.

use tauri::{AppHandle, Manager};
use tauri_plugin_notification::NotificationExt;

/// The system's own notification sound, as the platform names it.
#[cfg(windows)]
const SOUND: &str = "Default";
#[cfg(not(windows))]
const SOUND: &str = "message-new-instant";

/// Shows `title` and `body` in a notification of the system's, with its
/// sound, unless one of the app's windows has the focus: whether it showed.
#[tauri::command]
pub fn notify(app: AppHandle, title: String, body: String) -> Result<bool, String> {
    let focused = app
        .webview_windows()
        .values()
        // A window that cannot say counts as not focused: a notification too many beats a reply missed.
        .map(|window| window.is_focused().unwrap_or(false))
        .collect::<Vec<_>>();
    if !to_show(focused) {
        return Ok(false);
    }
    app.notification()
        .builder()
        .title(title)
        .body(body)
        .sound(SOUND)
        .show()
        .map_err(|failure| failure.to_string())?;
    Ok(true)
}

/// Whether a notification shows, given whether each of the app's windows has the focus.
fn to_show(focused: impl IntoIterator<Item = bool>) -> bool {
    !focused.into_iter().any(|on| on)
}

/// Windows' page of notifications, the only address of its kind the app opens.
#[cfg(windows)]
const WINDOWS_PAGE: &str = "ms-settings:notifications";

/// Why Windows shows none of the app's notifications: "app" (off for Cardwave),
/// "all" (off for all apps) or "policy" (by the organization); none while they
/// are on, Windows cannot tell, or the system is not Windows.
#[tauri::command]
pub fn windows_notifications(app: AppHandle) -> Option<&'static str> {
    #[cfg(windows)]
    {
        windows_setting(&app).and_then(blocked)
    }
    #[cfg(not(windows))]
    {
        let _ = app;
        None
    }
}

/// Opens Windows' page of notifications; elsewhere nothing.
#[tauri::command]
pub fn open_windows_notifications() -> Result<(), String> {
    #[cfg(windows)]
    return crate::system_open(&["explorer"], WINDOWS_PAGE).map_err(|failure| failure.to_string());
    #[cfg(not(windows))]
    Ok(())
}

/// What Windows says of the notifications of the app id the plugin sends under; none where it cannot tell (an
/// app id it does not know), which is logged.
#[cfg(windows)]
fn windows_setting(app: &AppHandle) -> Option<windows::UI::Notifications::NotificationSetting> {
    use windows::UI::Notifications::ToastNotificationManager;
    let exe = tauri::utils::platform::current_exe().ok()?;
    let folder = exe.parent()?.display().to_string();
    let id = app_id(&folder, &app.config().identifier);
    let asked =
        ToastNotificationManager::CreateToastNotifierWithId(&windows::core::HSTRING::from(id))
            .and_then(|notifier| notifier.Setting());
    asked
        .inspect_err(|failure| {
            tracing::warn!("Windows cannot tell its notification setting for {id}: {failure}")
        })
        .ok()
}

/// The app id tauri-plugin-notification 2.8.1 sends under (its src/desktop.rs, `build`, lines 512-515): the app's
/// identifier, but from a folder `target\debug` or `target\release` (a build not installed) none, so notify-rust
/// takes PowerShell's (its src/windows.rs, `Toast::POWERSHELL_APP_ID` of tauri-winrt-notification).
#[cfg(windows)]
fn app_id<'a>(exe_folder: &str, identifier: &'a str) -> &'a str {
    const POWERSHELL: &str =
        "{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}\\WindowsPowerShell\\v1.0\\powershell.exe";
    let built = [r"\target\debug", r"\target\release"];
    if built.iter().any(|end| exe_folder.ends_with(end)) {
        POWERSHELL
    } else {
        identifier
    }
}

/// What the page is told of Windows' `setting`: why none show, or none while they do.
#[cfg(windows)]
fn blocked(setting: windows::UI::Notifications::NotificationSetting) -> Option<&'static str> {
    use windows::UI::Notifications::NotificationSetting as Is;
    match setting {
        Is::DisabledForApplication | Is::DisabledByManifest => Some("app"),
        Is::DisabledForUser => Some("all"),
        Is::DisabledByGroupPolicy => Some("policy"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::to_show;

    #[test]
    fn none_while_a_window_of_the_app_has_the_focus() {
        assert!(to_show([false, false]));
        assert!(!to_show([false, true]));
    }

    #[cfg(windows)]
    #[test]
    fn windows_setting_told_as_why_none_show() {
        use super::blocked;
        use windows::UI::Notifications::NotificationSetting as Is;
        let told = [
            Is::Enabled,
            Is::DisabledForApplication,
            Is::DisabledByManifest,
            Is::DisabledForUser,
            Is::DisabledByGroupPolicy,
        ]
        .map(blocked);
        assert_eq!(
            told,
            [None, Some("app"), Some("app"), Some("all"), Some("policy")]
        );
    }

    #[cfg(windows)]
    #[test]
    fn the_app_id_the_plugin_sends_under() {
        use super::app_id;
        assert_eq!(
            app_id(r"C:\Program Files\Cardwave", "cc.cardwave.app"),
            "cc.cardwave.app"
        );
        assert!(
            app_id(r"C:\src\cardwave-next\target\debug", "cc.cardwave.app")
                .ends_with("powershell.exe")
        );
        assert!(
            app_id(r"C:\src\cardwave-next\target\release", "cc.cardwave.app")
                .ends_with("powershell.exe")
        );
    }
}
