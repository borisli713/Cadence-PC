use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, State, Theme};

use crate::local_store::{resolve_store_file, LocalStoreState};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ThemeStatePayload {
    pub preference: String,
    pub resolved_theme: String,
    pub system_theme: String,
}

pub fn normalize_theme_preference(raw: Option<&str>) -> String {
    match raw.unwrap_or("system").trim().to_ascii_lowercase().as_str() {
        "light" => "light".to_string(),
        "dark" => "dark".to_string(),
        _ => "system".to_string(),
    }
}

#[cfg(target_os = "windows")]
pub fn detect_os_theme_hint() -> Option<String> {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    if let Ok(personalize) =
        hkcu.open_subkey("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize")
    {
        if let Ok(apps_use_light) = personalize.get_value::<u32, _>("AppsUseLightTheme") {
            return Some(if apps_use_light == 0 {
                "dark".to_string()
            } else {
                "light".to_string()
            });
        }
    }
    None
}

#[cfg(not(target_os = "windows"))]
pub fn detect_os_theme_hint() -> Option<String> {
    None
}

fn theme_to_str(t: Theme) -> &'static str {
    match t {
        Theme::Dark => "dark",
        _ => "light",
    }
}

pub fn resolve_effective_theme(preference: &str, system_theme: &str) -> String {
    match normalize_theme_preference(Some(preference)).as_str() {
        "light" => "light".to_string(),
        "dark" => "dark".to_string(),
        _ => {
            if system_theme.eq_ignore_ascii_case("dark") {
                "dark".to_string()
            } else {
                "light".to_string()
            }
        }
    }
}

pub fn apply_window_theme(app: &AppHandle, preference: &str) {
    let normalized = normalize_theme_preference(Some(preference));
    if let Some(main_win) = app.get_webview_window("main") {
        let target = match normalized.as_str() {
            "light" => Some(Theme::Light),
            "dark" => Some(Theme::Dark),
            _ => None,
        };
        let _ = main_win.set_theme(target);
    }
}

fn detect_system_theme(app: &AppHandle, client_hint: Option<&str>) -> String {
    if let Some(os_hint) = detect_os_theme_hint() {
        return os_hint;
    }
    if let Some(main_win) = app.get_webview_window("main") {
        if let Ok(t) = main_win.theme() {
            return theme_to_str(t).to_string();
        }
    }
    if let Some(hint) = client_hint {
        if hint.trim().eq_ignore_ascii_case("dark") {
            return "dark".to_string();
        }
    }
    "light".to_string()
}

#[tauri::command]
pub fn get_theme_preference_cmd(
    app: AppHandle,
    store: State<'_, LocalStoreState>,
    preference: Option<String>,
    client_hint: Option<String>,
) -> ThemeStatePayload {
    let store_file = resolve_store_file(&app);
    let stored = preference
        .map(|p| normalize_theme_preference(Some(&p)))
        .or_else(|| {
            store
                .load_theme_preference(store_file.as_deref())
                .map(|p| normalize_theme_preference(Some(&p)))
        })
        .unwrap_or_else(|| "system".to_string());

    apply_window_theme(&app, &stored);
    let system_theme = detect_system_theme(&app, client_hint.as_deref());
    let resolved_theme = resolve_effective_theme(&stored, &system_theme);

    ThemeStatePayload {
        preference: stored,
        resolved_theme,
        system_theme,
    }
}

#[tauri::command]
pub fn save_theme_preference_cmd(
    app: AppHandle,
    store: State<'_, LocalStoreState>,
    theme: String,
    client_hint: Option<String>,
) -> ThemeStatePayload {
    let normalized = normalize_theme_preference(Some(&theme));
    let store_file = resolve_store_file(&app);
    store.save_theme_preference(store_file.as_deref(), &normalized);
    apply_window_theme(&app, &normalized);

    let system_theme = detect_system_theme(&app, client_hint.as_deref());
    let resolved_theme = resolve_effective_theme(&normalized, &system_theme);

    ThemeStatePayload {
        preference: normalized,
        resolved_theme,
        system_theme,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_and_resolves_theme_preferences() {
        assert_eq!(normalize_theme_preference(None), "system");
        assert_eq!(normalize_theme_preference(Some("DARK")), "dark");
        assert_eq!(normalize_theme_preference(Some(" light ")), "light");
        assert_eq!(normalize_theme_preference(Some("unknown")), "system");

        assert_eq!(resolve_effective_theme("system", "dark"), "dark");
        assert_eq!(resolve_effective_theme("system", "light"), "light");
        assert_eq!(resolve_effective_theme("light", "dark"), "light");
        assert_eq!(resolve_effective_theme("dark", "light"), "dark");
    }
}
