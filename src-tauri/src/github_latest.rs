// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mr-Aurevo-X
use linux_command_core::{own_github_repo, repo_name, Catalog, CatalogApp};
use serde::{Deserialize, Serialize};
use std::process::Command;

const PRODUCT_REPO: &str = "Mr-Aurevo-X/Linux-Command";
// Kept after the move to MrAurevo: GitHub answers 301 and curl -L follows it.
const LATEST_API: &str = "https://api.github.com/repos/Mr-Aurevo-X/Linux-Command/releases/latest";
pub const RELEASES_PAGE: &str = "https://github.com/Mr-Aurevo-X/Linux-Command/releases/latest";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LatestCheck {
    pub ok: bool,
    pub skipped: bool,
    pub newer: bool,
    pub local: String,
    pub remote: String,
    pub html_url: String,
    pub repo: String,
}

pub fn check_latest(local_version: &str, enabled: bool) -> Result<LatestCheck, String> {
    let local = normalize_version(local_version);
    if !enabled {
        return Ok(LatestCheck {
            ok: true,
            skipped: true,
            newer: false,
            local,
            remote: String::new(),
            html_url: RELEASES_PAGE.to_string(),
            repo: PRODUCT_REPO.to_string(),
        });
    }

    let body = fetch_latest_json(LATEST_API)?;
    parse_latest_body(&body, &local)
}

fn parse_latest_body(body: &str, local: &str) -> Result<LatestCheck, String> {
    let local = normalize_version(local);
    if body.trim().is_empty() {
        return Ok(no_remote_release(local));
    }
    let value: serde_json::Value = match serde_json::from_str(body) {
        Ok(value) => value,
        Err(err) => {
            if body.contains("404") || body.contains("Not Found") {
                return Ok(no_remote_release(local));
            }
            return Err(format!("github latest json: {err}"));
        }
    };
    let tag = value
        .get("tag_name")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    if tag.is_empty() {
        return Ok(no_remote_release(local));
    }
    let html = value
        .get("html_url")
        .and_then(|v| v.as_str())
        .filter(|url| own_github_repo(url) == repo_name(PRODUCT_REPO))
        .unwrap_or(RELEASES_PAGE)
        .to_string();
    let remote = normalize_version(&tag);

    Ok(LatestCheck {
        ok: true,
        skipped: false,
        newer: is_remote_newer(&remote, &local),
        local,
        remote,
        html_url: html,
        repo: PRODUCT_REPO.to_string(),
    })
}

fn no_remote_release(local: String) -> LatestCheck {
    LatestCheck {
        ok: true,
        skipped: false,
        newer: false,
        local,
        remote: String::new(),
        html_url: RELEASES_PAGE.to_string(),
        repo: PRODUCT_REPO.to_string(),
    }
}

fn fetch_latest_json(url: &str) -> Result<String, String> {
    let output = Command::new("curl")
        .args([
            "-fsSL",
            "--connect-timeout",
            "5",
            "--max-time",
            "10",
            "-H",
            "Accept: application/vnd.github+json",
            "-H",
            "User-Agent: Linux-Command",
            url,
        ])
        .output()
        .map_err(|err| format!("curl: {err}"))?;
    if !output.status.success() {
        return Ok(String::new());
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Only the page or the releases of a repository listed in the catalogue, under either owner.
pub fn allowlisted_release_url(raw: &str, catalog: &Catalog) -> Result<String, String> {
    let url = raw.trim();
    let repo = own_github_repo(url).ok_or("release url not allowlisted")?;
    let listed = |app: &CatalogApp| app.release_repo.as_deref().and_then(repo_name) == Some(repo);
    if !catalog.apps.iter().any(listed) {
        return Err("release url not allowlisted".into());
    }
    Ok(url.to_string())
}

fn normalize_version(raw: &str) -> String {
    raw.trim()
        .trim_start_matches('v')
        .trim_start_matches('V')
        .to_string()
}

fn is_remote_newer(remote: &str, local: &str) -> bool {
    let remote_parts = parse_version_parts(remote);
    let local_parts = parse_version_parts(local);
    for i in 0..3 {
        let r = remote_parts.get(i).copied().unwrap_or(0);
        let l = local_parts.get(i).copied().unwrap_or(0);
        if r > l {
            return true;
        }
        if r < l {
            return false;
        }
    }
    false
}

fn parse_version_parts(raw: &str) -> Vec<u32> {
    raw.split(|c| c == '.' || c == '-')
        .filter_map(|part| part.parse::<u32>().ok())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{
        allowlisted_release_url, check_latest, fetch_latest_json, is_remote_newer,
        parse_latest_body, LatestCheck, PRODUCT_REPO,
    };
    use linux_command_core::{load_catalog_from_json, Catalog};
    use std::io::{Read, Write};
    use std::net::TcpListener;

    const MOVED_PAGE: &str = "https://github.com/MrAurevo/Linux-Command/releases/tag/v9.9.9";

    fn catalog() -> Catalog {
        load_catalog_from_json(include_str!("../../resources/catalog.json")).expect("catalog")
    }

    fn page_kept(html_url: &str) -> bool {
        let body = serde_json::json!({"tag_name": "v9.9.9", "html_url": html_url}).to_string();
        let check = parse_latest_body(&body, "0.2.7").expect("parse");
        assert!(check.newer);
        assert!(check.html_url == html_url || check.html_url == super::RELEASES_PAGE);
        check.html_url == html_url
    }

    #[test]
    fn disabled_check_makes_no_request() {
        // With the toggle off, check_latest returns before calling curl.
        let check = check_latest("v0.2.7", false).expect("skipped");
        assert!(check.skipped);
        assert!(!check.newer);
        assert_eq!(check.local, "0.2.7");
        assert!(check.remote.is_empty());
    }

    #[test]
    fn unreachable_or_missing_release_is_not_an_error() {
        let check = parse_latest_body("", "0.2.7").expect("empty body");
        assert!(!check.newer);
        let check = parse_latest_body(r#"{"message":"Not Found"}"#, "0.2.7").expect("404");
        assert!(!check.newer);
    }

    #[test]
    fn foreign_html_url_falls_back_to_releases_page() {
        let body = r#"{"tag_name":"v9.9.9","html_url":"https://evil.example/x"}"#;
        let check = parse_latest_body(body, "0.2.7").expect("parse");
        assert_eq!(check.html_url, super::RELEASES_PAGE);
    }

    #[test]
    fn remote_semver_is_newer() {
        assert!(is_remote_newer("0.2.3", "0.2.2"));
        assert!(!is_remote_newer("0.2.3", "0.2.3"));
        assert!(!is_remote_newer("0.2.2", "0.2.3"));
    }

    #[test]
    fn parse_marks_newer_when_tag_ahead() {
        let body = r#"{"tag_name":"v0.2.3","html_url":"https://github.com/Mr-Aurevo-X/Linux-Command/releases/tag/v0.2.3"}"#;
        let check = parse_latest_body(body, "0.2.2").expect("parse");
        assert!(check.newer);
        assert_eq!(check.remote, "0.2.3");
    }

    #[test]
    fn latest_check_serializes_html_url_as_camel_case() {
        let check = LatestCheck {
            ok: true,
            skipped: false,
            newer: true,
            local: "0.2.2".into(),
            remote: "0.2.3".into(),
            html_url: "https://github.com/Mr-Aurevo-X/Linux-Command/releases/tag/v0.2.3".into(),
            repo: PRODUCT_REPO.into(),
        };
        let json = serde_json::to_value(&check).expect("json");
        assert!(json.get("htmlUrl").is_some(), "UI reads check.htmlUrl");
        assert!(json.get("html_url").is_none());
    }

    #[test]
    fn update_link_is_kept_under_both_owners() {
        for good in [
            "https://github.com/Mr-Aurevo-X/Linux-Command/releases/tag/v9.9.9",
            "https://github.com/mr-aurevo-x/Linux-Command/releases/tag/v9.9.9",
            MOVED_PAGE,
            "https://github.com/mraurevo/Linux-Command/releases/tag/v9.9.9",
        ] {
            assert!(page_kept(good), "{good}");
        }
    }

    #[test]
    fn update_link_of_another_repository_is_dropped() {
        for bad in [
            "https://github.com/Mr-Aurevo-X/Linux-Command-evil/releases/tag/v9.9.9",
            "https://github.com/MrAurevo/Hub-Dev-Linux/releases/tag/v9.9.9",
            "https://github.com/mr-aurevo/Linux-Command/releases/tag/v9.9.9",
            "https://github.com/mraurevox/Linux-Command/releases/tag/v9.9.9",
            "https://github.com/evil/MrAurevo/Linux-Command/releases/tag/v9.9.9",
            "https://github.com.evil.example/MrAurevo/Linux-Command/releases/tag/v9.9.9",
            "https://github.com@evil.example/MrAurevo/Linux-Command/releases/tag/v9.9.9",
            "http://github.com/MrAurevo/Linux-Command/releases/tag/v9.9.9",
        ] {
            assert!(!page_kept(bad), "{bad}");
        }
    }

    #[test]
    fn opens_repo_site_and_releases_of_catalogue_apps_under_both_owners() {
        let catalog = catalog();
        for good in [
            "https://github.com/Mr-Aurevo-X/Hub-Systeme-Linux",
            "https://github.com/MrAurevo/Hub-Systeme-Linux",
            "https://github.com/mraurevo/Hub-Systeme-Linux/releases",
            "https://github.com/Mr-Aurevo-X/Linux-Command/releases/latest",
            MOVED_PAGE,
        ] {
            assert_eq!(allowlisted_release_url(good, &catalog).as_deref(), Ok(good));
        }
    }

    #[test]
    fn refuses_every_other_link() {
        let catalog = catalog();
        for bad in [
            "https://evil.example/foo",
            "https://github.com/Mr-Aurevo-X/../etc",
            "https://github.com/Mr-Aurevo-X/",
            "https://github.com/Mr-Aurevo-X/not-in-the-catalogue",
            "https://github.com/MrAurevo/Hub-Systeme-Linux-evil",
            "https://github.com/mr-aurevo/Hub-Systeme-Linux",
            "https://github.com/mraurevox/Hub-Systeme-Linux",
            "https://github.com/evil/MrAurevo/Hub-Systeme-Linux",
            "https://github.com.evil.example/MrAurevo/Hub-Systeme-Linux",
            "https://github.com@evil.example/MrAurevo/Hub-Systeme-Linux",
            "http://github.com/MrAurevo/Hub-Systeme-Linux",
            "https://github.com/MrAurevo/Hub-Systeme-Linux/issues",
            "https://github.com/MrAurevo/Hub-Systeme-Linux/releases/../../../evil/x",
            "https://github.com/MrAurevo/Hub-Systeme-Linux/releases/%2e%2e/%2e%2e/%2e%2e/evil/x",
            "https://github.com/MrAurevo/Hub-Systeme-Linux/releases\\..\\evil",
        ] {
            assert!(allowlisted_release_url(bad, &catalog).is_err(), "{bad}");
        }
    }

    #[test]
    fn redirect_after_the_move_is_followed() {
        // Loopback stand-in for api.github.com: 301 to /repositories/<id>, then the release.
        let server = TcpListener::bind("127.0.0.1:0").expect("bind");
        let base = format!("http://{}", server.local_addr().expect("addr"));
        let moved = format!("{base}/repositories/123456/releases/latest");
        let body = format!(r#"{{"tag_name":"v9.9.9","html_url":"{MOVED_PAGE}"}}"#);
        let answers = [
            format!("HTTP/1.1 301 Moved Permanently\r\nLocation: {moved}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"),
            format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()),
        ];
        let github = std::thread::spawn(move || {
            answers.map(|answer| {
                let (mut stream, _) = server.accept().expect("accept");
                let mut request = Vec::new();
                let mut chunk = [0u8; 1024];
                while !request.windows(4).any(|w| w == b"\r\n\r\n") {
                    let read = stream.read(&mut chunk).expect("read");
                    assert!(read > 0, "request cut short");
                    request.extend_from_slice(&chunk[..read]);
                }
                stream.write_all(answer.as_bytes()).expect("write");
                let request = String::from_utf8_lossy(&request).into_owned();
                request.split(' ').nth(1).unwrap_or("").to_string()
            })
        });
        let asked = super::LATEST_API.replace("https://api.github.com", &base);
        let json = fetch_latest_json(&asked).expect("fetch");
        assert!(!json.is_empty(), "curl failed");
        assert_eq!(
            github.join().expect("server"),
            [
                "/repos/Mr-Aurevo-X/Linux-Command/releases/latest",
                "/repositories/123456/releases/latest"
            ]
        );
        let check = parse_latest_body(&json, "0.2.7").expect("parse");
        assert!(check.newer);
        assert_eq!(check.html_url, MOVED_PAGE);
    }
}
