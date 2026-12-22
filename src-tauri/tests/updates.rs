//! Checks and downloads against a local server, with the updater settings that ship.

use std::{
    io::{BufRead, BufReader, Write},
    net::TcpListener,
};
use tauri_plugin_updater::{Update, UpdaterExt};

// Disposable test key: its private half was discarded and signs no release.
const PUBKEY: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDVCMDc3QTA5MkYyRDRBMkUKUldRdVNpMHZDWG9IV3dWK1JqVlZoTDczaUFVNW1tN1YvT2FiY1djOWVqaC8yQUkzSUFKT0x0R2UK";
const PACKAGE: &[u8] = b"disposable update package";
/// Signature of `PACKAGE` for version 9.9.9.
const SIGNATURE: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IHNpZ25hdHVyZSBmcm9tIHRhdXJpIHNlY3JldCBrZXkKUlVRdVNpMHZDWG9IVzV2dGozTEZIdElyeUp6Wk5LMUpUUDFQUmszNzlWZUZMeUo1ejhkSmUvVmNsRUxhMTJWeW5ieDVRSHFyTkZranNhYnBnUkJlaXhTZFp5QkJqNWJSdUFBPQp0cnVzdGVkIGNvbW1lbnQ6IHRpbWVzdGFtcDoxNzk3ODk3MDQxCWZpbGU6cGFja2FnZS5iaW4JdmVyc2lvbjo5LjkuOQpGSFV0UU9wZ1FKQUcrUHVJMytIc2dZWjJRbTVqUzc4MmswRzkzU0d5dGd2WHlldnFkclRJUm16Tjd5N1JTLzk5NmJKR09VejlMOHpheHBTRDYzVnRCQT09Cg==";

/// Serves `latest.json` and the package from a local port.
fn serve(version: &str, package: &'static [u8]) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let entry = serde_json::json!({ "url": format!("{base}/package"), "signature": SIGNATURE });
    let manifest = serde_json::json!({
        "version": version,
        "notes": "Test notes",
        "platforms": { "windows-x86_64": entry, "linux-x86_64": entry },
    })
    .to_string();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let mut lines = BufReader::new(stream.try_clone().unwrap()).lines();
            let request = lines.next().unwrap().unwrap();
            while !lines.next().unwrap().unwrap().is_empty() {}
            let body = if request.contains("/package") {
                package
            } else {
                manifest.as_bytes()
            };
            write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            )
            .unwrap();
            stream.write_all(body).unwrap();
        }
    });
    base
}

/// Checks a local release with the settings shipped in `tauri.conf.json`.
fn check(version: &str, package: &'static [u8]) -> Option<Update> {
    let shipped: serde_json::Value =
        serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
    let mut context = tauri::test::mock_context(tauri::test::noop_assets());
    context.package_info_mut().version = env!("CARGO_PKG_VERSION").parse().unwrap();
    context
        .config_mut()
        .plugins
        .0
        .insert("updater".into(), shipped["plugins"]["updater"].clone());
    let app = tauri::test::mock_builder()
        .plugin(tauri_plugin_updater::Builder::new().pubkey(PUBKEY).build())
        .build(context)
        .unwrap();
    let endpoint = format!("{}/latest.json", serve(version, package));
    tauri::async_runtime::block_on(
        app.updater_builder()
            .endpoints(vec![endpoint.parse().unwrap()])
            .unwrap()
            .no_proxy()
            .timeout(std::time::Duration::from_secs(15))
            .build()
            .unwrap()
            .check(),
    )
    .unwrap()
}

fn download(update: &Update) -> Result<Vec<u8>, String> {
    tauri::async_runtime::block_on(update.download(|_, _| {}, || {}))
        .map_err(|error| error.to_string())
}

#[test]
fn a_newer_signed_release_is_announced_and_downloaded() {
    let update = check("9.9.9", PACKAGE).unwrap();
    assert_eq!(update.version, "9.9.9");
    assert_eq!(update.body.as_deref(), Some("Test notes"));
    assert_eq!(download(&update).unwrap(), PACKAGE);
}

#[test]
fn older_releases_are_not_announced() {
    assert!(check("0.0.1", PACKAGE).is_none());
    assert!(check(env!("CARGO_PKG_VERSION"), PACKAGE).is_none());
}

#[test]
fn altered_packages_and_mismatched_signed_versions_are_rejected() {
    let altered = check("9.9.9", b"altered update package!!!").unwrap();
    assert!(download(&altered).is_err());
    let relabelled = check("10.0.0", PACKAGE).unwrap();
    assert!(download(&relabelled).is_err());
}
