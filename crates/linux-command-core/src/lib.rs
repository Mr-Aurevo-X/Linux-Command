// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mr-Aurevo-X
pub mod catalog;
pub mod flatpak;
pub mod native;

pub use catalog::{
    build_platform_snapshot, install_command, load_catalog_from_json, own_github_repo, repo_name,
    repo_site_url, AppLifecycle, Catalog, CatalogApp, CatalogError, HubDef, HubStatus, HubView,
    PlatformMeta, PlatformSnapshot, PrimaryAppStatus,
};
pub use flatpak::{
    flatpak_is_installed, launch_flatpak_app, list_installed_apps, running_in_flatpak,
};
