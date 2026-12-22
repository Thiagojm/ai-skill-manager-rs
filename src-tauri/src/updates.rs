use std::{
    sync::{Mutex, PoisonError},
    time::Duration,
};

use serde::Serialize;
use tauri::{ipc::Channel, utils::config::BundleType, AppHandle, Runtime, State};
use tauri_plugin_updater::{Update, UpdaterExt};

use crate::operations;

const CHECK_TIMEOUT: Duration = Duration::from_secs(15);
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(10 * 60);

/// The update last announced to the user; only this one can be installed.
#[derive(Default)]
pub struct Announced(Mutex<Option<Update>>);

impl Announced {
    fn set(&self, update: Option<Update>) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = update;
    }

    fn get(&self) -> Option<Update> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    version: String,
    current_version: String,
    notes: Option<String>,
}

#[derive(Clone, Serialize)]
#[serde(tag = "stage", rename_all = "snake_case")]
pub enum UpdateProgress {
    Downloading { percent: Option<u64> },
    Installing,
}

fn require_updatable(bundle: Option<BundleType>, pubkey: &str) -> Result<(), String> {
    if pubkey.trim().is_empty() {
        return Err("This build has no update key. Download new versions from GitHub.".into());
    }
    match bundle {
        Some(BundleType::Nsis | BundleType::Deb) => Ok(()),
        _ => Err("Only copies installed from a release package can be updated here.".into()),
    }
}

fn configured_pubkey<R: Runtime>(app: &AppHandle<R>) -> &str {
    app.config()
        .plugins
        .0
        .get("updater")
        .and_then(|updater| updater.get("pubkey"))
        .and_then(|key| key.as_str())
        .unwrap_or_default()
}

fn confirmed(announced: Option<Update>, version: &str) -> Result<Update, String> {
    announced
        .filter(|update| update.version == version)
        .ok_or_else(|| "The confirmed update is no longer available. Check again.".into())
}

fn percent(downloaded: u64, total: Option<u64>) -> Option<u64> {
    total
        .filter(|total| *total > 0)
        .map(|total| (downloaded.saturating_mul(100) / total).min(100))
}

#[tauri::command]
pub async fn check_for_update(
    app: AppHandle,
    announced: State<'_, Announced>,
) -> Result<Option<UpdateInfo>, String> {
    require_updatable(
        tauri::utils::platform::bundle_type(),
        configured_pubkey(&app),
    )?;
    let update = app
        .updater_builder()
        .timeout(CHECK_TIMEOUT)
        .build()
        .map_err(|error| format!("Could not check for updates: {error}"))?
        .check()
        .await
        .map_err(|error| format!("Could not check for updates: {error}"))?;
    let info = update.as_ref().map(|update| UpdateInfo {
        version: update.version.clone(),
        current_version: update.current_version.clone(),
        notes: update.body.clone(),
    });
    announced.set(update);
    Ok(info)
}

#[tauri::command]
pub async fn install_update(
    app: AppHandle,
    announced: State<'_, Announced>,
    version: String,
    on_progress: Channel<UpdateProgress>,
) -> Result<(), String> {
    let mut update = confirmed(announced.get(), &version)?;
    update.timeout = Some(DOWNLOAD_TIMEOUT);
    tauri::async_runtime::spawn_blocking(move || {
        // Held until the app exits, so no skill operation can be interrupted.
        let _guard = operations::acquire()?;
        let mut downloaded = 0;
        let mut last = None;
        let bytes = tauri::async_runtime::block_on(update.download(
            |chunk, total| {
                downloaded += chunk as u64;
                let current = percent(downloaded, total);
                if current != last {
                    last = current;
                    let _ = on_progress.send(UpdateProgress::Downloading { percent: current });
                }
            },
            || {},
        ))
        .map_err(|error| format!("Could not download a valid update: {error}"))?;
        let _ = on_progress.send(UpdateProgress::Installing);
        install(&app, &update, &bytes)
    })
    .await
    .map_err(|error| format!("The update could not finish: {error}"))?
}

/// Closes the app and lets the installer reopen it.
#[cfg(not(target_os = "linux"))]
fn install(_app: &AppHandle, update: &Update, bytes: &[u8]) -> Result<(), String> {
    update
        .install(bytes)
        .map_err(|error| format!("Could not start the installer: {error}"))
}

#[cfg(target_os = "linux")]
fn install(app: &AppHandle, _update: &Update, bytes: &[u8]) -> Result<(), String> {
    // `Update::download` already verified these bytes.
    install_deb(bytes, "pkexec")?;
    app.restart()
}

#[cfg(target_os = "linux")]
fn install_deb(bytes: &[u8], elevate: impl AsRef<std::ffi::OsStr>) -> Result<(), String> {
    let folder = tempfile::Builder::new()
        .prefix("ai-skill-manager-update")
        .tempdir()
        .map_err(|error| format!("Could not prepare the update: {error}"))?;
    let package = folder.path().join("update.deb");
    std::fs::write(&package, bytes)
        .map_err(|error| format!("Could not prepare the update: {error}"))?;
    let status = std::process::Command::new(elevate)
        .args(["/usr/bin/apt-get", "install", "--yes"])
        .arg(&package)
        .status()
        .map_err(|error| format!("Could not ask for permission to install: {error}"))?;
    match status.code() {
        Some(0) => Ok(()),
        // pkexec: 126 is a dismissed dialog, 127 a denied authorization.
        Some(126 | 127) => Err("The update was not installed: permission was not granted.".into()),
        _ => Err(format!(
            "The update was not installed: apt-get returned {status}."
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_packaged_copies_with_a_key_can_update() {
        assert!(require_updatable(Some(BundleType::Nsis), "key").is_ok());
        assert!(require_updatable(Some(BundleType::Deb), "key").is_ok());
        assert!(require_updatable(Some(BundleType::Nsis), " ").is_err());
        assert!(require_updatable(Some(BundleType::AppImage), "key").is_err());
        assert!(require_updatable(None, "key").is_err());
    }

    #[test]
    fn progress_is_a_bounded_percentage() {
        assert_eq!(percent(50, Some(200)), Some(25));
        assert_eq!(percent(300, Some(200)), Some(100));
        assert_eq!(percent(1, Some(0)), None);
        assert_eq!(percent(1, None), None);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn deb_install_passes_the_package_and_reports_refusals() {
        use std::os::unix::fs::PermissionsExt;
        let root = tempfile::tempdir().unwrap();
        let elevate = root.path().join("elevate");
        let write = |script: &str| {
            std::fs::write(&elevate, script).unwrap();
            std::fs::set_permissions(&elevate, std::fs::Permissions::from_mode(0o755)).unwrap();
        };
        write("#!/bin/sh\n[ \"$1 $2 $3\" = '/usr/bin/apt-get install --yes' ] && cp \"$4\" \"$0.package\"\n");
        install_deb(b"package", &elevate).unwrap();
        assert_eq!(
            std::fs::read(root.path().join("elevate.package")).unwrap(),
            b"package"
        );
        write("#!/bin/sh\nexit 126\n");
        assert!(install_deb(b"package", &elevate)
            .unwrap_err()
            .contains("permission was not granted"));
        write("#!/bin/sh\nexit 100\n");
        assert!(install_deb(b"package", &elevate)
            .unwrap_err()
            .contains("apt-get returned"));
    }
}
