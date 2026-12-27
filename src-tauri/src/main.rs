// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mr-Aurevo-X
mod catalog_loader;
mod github_latest;
mod suite_settings;

use linux_command_core::{
    build_platform_snapshot, flatpak_is_installed, launch_flatpak_app, list_installed_apps,
    Catalog, PlatformSnapshot,
};
use linux_command_core::native::{
    host_command, local_profile_commands, merge_native_installed, native_launcher_path,
};
use serde::Serialize;
use std::path::PathBuf;
use std::process::Command;

type CommandResult<T> = Result<T, String>;

#[derive(Debug, Clone, Serialize)]
struct AboutPath {
    id: String,
    path: String,
}

fn strip_host_gtk_modules() {
    std::env::remove_var("GTK_MODULES");
    std::env::remove_var("GTK3_MODULES");
}

fn home_dir() -> CommandResult<PathBuf> {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .ok_or_else(|| "$HOME is not set".into())
}

fn platform_snapshot() -> CommandResult<PlatformSnapshot> {
    let catalog = catalog_loader::load_catalog().map_err(|err| err.to_string())?;
    let installed = merge_native_installed(&home_dir()?, list_installed_apps());
    Ok(build_platform_snapshot(&catalog, &installed))
}

// async: `flatpak list` runs off the UI thread.
#[tauri::command(async)]
fn get_platform_snapshot() -> CommandResult<PlatformSnapshot> {
    platform_snapshot()
}

fn launch_native(path: &std::path::Path) -> CommandResult<()> {
    // Inside the Flatpak sandbox a ~/.local/bin launcher must run on the host.
    host_command(path)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(|err| err.to_string())?;
    Ok(())
}

/// Only app ids listed in the catalog may be launched from the UI.
fn ensure_catalog_app(catalog: &Catalog, app_id: &str) -> CommandResult<()> {
    if catalog.apps.iter().any(|app| app.id == app_id) {
        Ok(())
    } else {
        Err(format!("app not in catalog: {app_id}"))
    }
}

#[tauri::command(async)]
fn launch_app(app_id: String) -> CommandResult<()> {
    let catalog = catalog_loader::load_catalog().map_err(|err| err.to_string())?;
    ensure_catalog_app(&catalog, &app_id)?;
    if flatpak_is_installed(&app_id) {
        return launch_flatpak_app(&app_id);
    }
    if let Some(path) = native_launcher_path(&home_dir()?, &app_id) {
        return launch_native(&path);
    }
    Err(format!("app not installed: {app_id}"))
}

#[derive(Debug, Clone, Serialize)]
struct LocalProfile {
    id: String,
    command: String,
}

#[tauri::command]
fn get_local_profiles() -> CommandResult<Vec<LocalProfile>> {
    Ok(local_profile_commands(&home_dir()?)
        .into_iter()
        .map(|(id, command)| LocalProfile { id, command })
        .collect())
}

#[tauri::command]
fn open_support(kind: String) -> CommandResult<()> {
    let url = match kind.trim().to_ascii_lowercase().as_str() {
        "discord" => "https://discord.com/users/406891052516114442",
        "github" => "https://github.com/Mr-Aurevo-X",
        _ => return Err("unsupported support link".into()),
    };
    open_url(url)
}

#[tauri::command]
fn open_release(url: Option<String>) -> CommandResult<()> {
    let raw = url.unwrap_or_else(|| github_latest::RELEASES_PAGE.to_string());
    let catalog = catalog_loader::load_catalog().map_err(|err| err.to_string())?;
    let url = github_latest::allowlisted_release_url(&raw, &catalog)?;
    open_url(&url)
}

#[tauri::command]
fn open_loopback(url: String) -> CommandResult<()> {
    let url = validate_loopback_url(&url)?;
    open_url(&url)
}

#[tauri::command]
fn get_suite_settings() -> CommandResult<suite_settings::SuiteSettings> {
    suite_settings::load()
}

#[tauri::command]
fn set_suite_language(lang: String) -> CommandResult<suite_settings::SuiteSettings> {
    suite_settings::set_language(&lang)
}

#[tauri::command]
fn set_check_github_updates(enabled: bool) -> CommandResult<suite_settings::SuiteSettings> {
    suite_settings::set_check_github_updates(enabled)
}

#[tauri::command]
fn get_app_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

// async: runs on a worker thread, never blocks the UI (curl has a 10 s timeout).
#[tauri::command(async)]
fn check_github_latest() -> CommandResult<github_latest::LatestCheck> {
    let settings = suite_settings::load()?;
    github_latest::check_latest(env!("CARGO_PKG_VERSION"), settings.check_github_updates)
}

#[tauri::command]
fn get_about_local_paths() -> CommandResult<Vec<AboutPath>> {
    let mut paths = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            if !suite_settings::looks_like_clone_path(dir) {
                paths.push(AboutPath {
                    id: "app".into(),
                    path: dir.display().to_string(),
                });
            }
        }
    }
    if let Ok(path) = catalog_loader::catalog_override_path() {
        if let Some(parent) = path.parent() {
            paths.push(AboutPath {
                id: "data".into(),
                path: parent.display().to_string(),
            });
        }
        paths.push(AboutPath {
            id: "catalog_override".into(),
            path: path.display().to_string(),
        });
    }
    paths.push(AboutPath {
        id: "settings".into(),
        path: suite_settings::settings_path()?.display().to_string(),
    });
    Ok(paths)
}

fn validate_loopback_url(raw: &str) -> CommandResult<String> {
    let rest = if let Some(rest) = raw.strip_prefix("http://127.0.0.1:") {
        rest
    } else if let Some(rest) = raw.strip_prefix("http://localhost:") {
        rest
    } else {
        return Err("only http://127.0.0.1:* or http://localhost:* is allowed".into());
    };

    let port_end = rest
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(rest.len());
    if port_end == 0 {
        return Err("loopback URL must include a numeric port".into());
    }
    let port = rest[..port_end]
        .parse::<u16>()
        .map_err(|_| "loopback URL port is invalid".to_string())?;
    if port == 0 {
        return Err("loopback URL port must be greater than zero".into());
    }
    // After the port only a path, query or fragment may follow: anything
    // else (e.g. "@evil.example") would change the host the browser opens.
    let tail = &rest[port_end..];
    if !(tail.is_empty() || tail.starts_with('/') || tail.starts_with('?') || tail.starts_with('#')) {
        return Err("loopback URL must not change host after the port".into());
    }
    if tail.chars().any(|c| c.is_whitespace() || c.is_control() || c == '\\') {
        return Err("loopback URL contains invalid characters".into());
    }
    Ok(raw.to_string())
}

fn open_url(url: &str) -> CommandResult<()> {
    let status = Command::new("xdg-open")
        .arg(url)
        .status()
        .map_err(|err| err.to_string())?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("open url failed with status {status}"))
    }
}

fn main() {
    strip_host_gtk_modules();

    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_platform_snapshot,
            launch_app,
            open_support,
            open_release,
            open_loopback,
            get_suite_settings,
            set_suite_language,
            set_check_github_updates,
            get_app_version,
            check_github_latest,
            get_about_local_paths,
            get_local_profiles,
        ])
        .run(tauri::generate_context!())
        .expect("run Linux Command Tauri application");
}

#[cfg(test)]
mod tests {
    use super::{ensure_catalog_app, validate_loopback_url};
    use linux_command_core::load_catalog_from_json;

    #[test]
    fn loopback_accepts_local_urls() {
        assert!(validate_loopback_url("http://127.0.0.1:8080").is_ok());
        assert!(validate_loopback_url("http://localhost:3000/").is_ok());
        assert!(validate_loopback_url("http://localhost:3000/path?q=1#x").is_ok());
    }

    #[test]
    fn loopback_rejects_host_switch_and_bad_ports() {
        assert!(validate_loopback_url("http://localhost:80@evil.example/").is_err());
        assert!(validate_loopback_url("http://127.0.0.1:80.evil.example").is_err());
        assert!(validate_loopback_url("http://localhost:80:81").is_err());
        assert!(validate_loopback_url("http://localhost:/").is_err());
        assert!(validate_loopback_url("http://localhost:0").is_err());
        assert!(validate_loopback_url("http://localhost:70000").is_err());
        assert!(validate_loopback_url("https://example.com").is_err());
        assert!(validate_loopback_url("http://localhost:80/ x").is_err());
    }

    #[test]
    fn launch_only_allows_catalog_apps() {
        let catalog = load_catalog_from_json(include_str!("../../resources/catalog.json"))
            .expect("embedded catalog");
        assert!(ensure_catalog_app(&catalog, "org.mraurevox.HubDev").is_ok());
        assert!(ensure_catalog_app(&catalog, "org.mozilla.firefox").is_err());
        assert!(ensure_catalog_app(&catalog, "--command=sh").is_err());
    }
}
