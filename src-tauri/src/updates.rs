#[cfg(target_os = "linux")]
use std::path::Path;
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
    use tauri::Manager;
    // `Update::download` already verified these bytes.
    // Tauri resolves this path before `main`, so it still names the program after the swap, and
    // `restart` opens the same path. `/proc/self/exe` would follow the replaced file instead.
    let program = tauri::process::current_binary(&app.env())
        .map_err(|error| format!("Could not find the installed program: {error}"))?;
    let home = app
        .path()
        .home_dir()
        .and_then(|home| Ok(home.canonicalize()?));
    if home.is_ok_and(|home| is_home_copy(&program, &home)) {
        replace_program(bytes, &program, "bsdtar")?;
    } else {
        install_deb(bytes, "pkexec")?;
    }
    app.restart()
}

/// A copy the user placed in the home folder, which no package manager owns.
#[cfg(target_os = "linux")]
fn is_home_copy(program: &Path, home: &Path) -> bool {
    program.starts_with(home) && !program.starts_with("/usr")
}

/// Swaps only the program, keeping the replaced one beside it as `<name>.previous`.
#[cfg(target_os = "linux")]
fn replace_program(
    bytes: &[u8],
    program: &Path,
    bsdtar: impl AsRef<std::ffi::OsStr>,
) -> Result<(), String> {
    let failed = |error: std::io::Error| format!("The update was not installed: {error}");
    let folder = program
        .parent()
        .ok_or("The update was not installed: the program has no parent folder.")?;
    let permissions = std::fs::metadata(program).map_err(failed)?.permissions();
    let mut previous = program.as_os_str().to_owned();
    previous.push(".previous");

    let work = tempfile::Builder::new()
        .prefix("ai-skill-manager-update")
        .tempdir()
        .map_err(failed)?;
    let package = work.path().join("update.deb");
    let data = work.path().join("data.tar");
    std::fs::write(&package, bytes).map_err(failed)?;
    let bsdtar = bsdtar.as_ref();
    extract(
        bsdtar,
        &package,
        "data.tar*",
        std::fs::File::create(&data).map_err(failed)?,
    )?;

    // Staged beside the program, so each rename is atomic; dropped files are deleted.
    let staged = tempfile::NamedTempFile::new_in(folder).map_err(failed)?;
    extract(
        bsdtar,
        &data,
        "usr/bin/ai-skill-manager",
        staged.as_file().try_clone().map_err(failed)?,
    )?;
    if staged.as_file().metadata().map_err(failed)?.len() == 0 {
        return Err("The update was not installed: the package has no program.".into());
    }
    staged
        .as_file()
        .set_permissions(permissions)
        .map_err(failed)?;
    staged.as_file().sync_all().map_err(failed)?;

    let backup = tempfile::NamedTempFile::new_in(folder).map_err(failed)?;
    std::fs::copy(program, backup.path()).map_err(failed)?;
    backup
        .persist(&previous)
        .map_err(|error| failed(error.error))?;
    staged
        .persist(program)
        .map_err(|error| failed(error.error))?;
    Ok(())
}

/// Writes one archive member to `output`, so no archive path ever reaches the disk.
#[cfg(target_os = "linux")]
fn extract(
    bsdtar: &std::ffi::OsStr,
    archive: &Path,
    member: &str,
    output: std::fs::File,
) -> Result<(), String> {
    let result = std::process::Command::new(bsdtar)
        .arg("-xOf")
        .arg(archive)
        .arg(member)
        .stdout(output)
        .output()
        .map_err(|error| {
            format!("The update was not installed: could not run bsdtar, which unpacks it: {error}")
        })?;
    if result.status.success() {
        return Ok(());
    }
    Err(format!(
        "The update was not installed: the package could not be unpacked. {}",
        String::from_utf8_lossy(&result.stderr).trim()
    ))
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

    #[cfg(target_os = "linux")]
    #[test]
    fn only_programs_in_the_home_folder_are_replaced_directly() {
        let home = Path::new("/home/user");
        let copy = |path: &str| is_home_copy(Path::new(path), home);
        assert!(copy("/home/user/.local/bin/ai-skill-manager"));
        assert!(!copy("/usr/bin/ai-skill-manager"));
        assert!(!copy("/home/username/ai-skill-manager"));
        assert!(!copy("/opt/ai-skill-manager"));
        assert!(!is_home_copy(
            Path::new("/usr/bin/ai-skill-manager"),
            Path::new("/")
        ));
    }

    /// A package laid out like the released one, with the program at `member`.
    #[cfg(target_os = "linux")]
    fn package(root: &Path, member: &str, content: &[u8]) -> Vec<u8> {
        let tree = root.join("tree");
        let program = tree.join(member);
        std::fs::create_dir_all(program.parent().unwrap()).unwrap();
        std::fs::write(program, content).unwrap();
        let bsdtar = |args: &[&str], folder: &Path| {
            let status = std::process::Command::new("bsdtar")
                .args(args)
                .current_dir(folder)
                .status()
                .expect("these tests need bsdtar (libarchive-tools on Ubuntu)");
            assert!(status.success());
        };
        bsdtar(&["-czf", "../data.tar.gz", "./usr"], &tree);
        std::fs::write(root.join("debian-binary"), "2.0\n").unwrap();
        bsdtar(
            &[
                "--format=ar",
                "-cf",
                "update.deb",
                "debian-binary",
                "data.tar.gz",
            ],
            root,
        );
        std::fs::remove_dir_all(tree).unwrap();
        std::fs::read(root.join("update.deb")).unwrap()
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn home_copy_is_swapped_and_the_previous_program_is_kept() {
        use std::os::unix::fs::PermissionsExt;
        let root = tempfile::tempdir().unwrap();
        let bin = root.path().join("bin");
        std::fs::create_dir(&bin).unwrap();
        let program = bin.join("ai-skill-manager");
        let previous = bin.join("ai-skill-manager.previous");
        std::fs::write(&program, "one").unwrap();
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
        for (old, new) in [("one", "two"), ("two", "three")] {
            let bytes = package(root.path(), "usr/bin/ai-skill-manager", new.as_bytes());
            replace_program(&bytes, &program, "bsdtar").unwrap();
            assert_eq!(std::fs::read_to_string(&program).unwrap(), new);
            assert_eq!(std::fs::read_to_string(&previous).unwrap(), old);
            for path in [&program, &previous] {
                let mode = std::fs::metadata(path).unwrap().permissions().mode();
                assert_eq!(mode & 0o777, 0o755);
            }
            assert_eq!(std::fs::read_dir(&bin).unwrap().count(), 2);
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn failed_replacement_leaves_the_home_copy_untouched() {
        let root = tempfile::tempdir().unwrap();
        let bin = root.path().join("bin");
        std::fs::create_dir(&bin).unwrap();
        let program = bin.join("ai-skill-manager");
        std::fs::write(&program, "current").unwrap();
        let good = package(root.path(), "usr/bin/ai-skill-manager", b"new");
        let missing = package(root.path(), "usr/bin/other", b"new");
        let empty = package(root.path(), "usr/bin/ai-skill-manager", b"");
        let absent = root.path().join("no-bsdtar");
        for (bytes, bsdtar, reason) in [
            (&b"not a package"[..], Path::new("bsdtar"), "unpacked"),
            (&missing, Path::new("bsdtar"), "unpacked"),
            (&empty, Path::new("bsdtar"), "has no program"),
            (&good, &absent, "could not run bsdtar"),
        ] {
            let error = replace_program(bytes, &program, bsdtar).unwrap_err();
            assert!(error.contains(reason), "{error}");
            assert_eq!(std::fs::read_to_string(&program).unwrap(), "current");
            assert_eq!(std::fs::read_dir(&bin).unwrap().count(), 1);
        }
    }
}
