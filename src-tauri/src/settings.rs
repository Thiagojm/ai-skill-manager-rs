use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Write,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};
use tauri::{AppHandle, Manager};

use crate::manager::{Harness, BUILT_INS};

#[derive(Clone, Debug)]
struct ConfigurationRoots {
    codex: Option<PathBuf>,
    claude: Option<PathBuf>,
    antigravity: Option<PathBuf>,
    open_code: Option<PathBuf>,
    cursor: Option<PathBuf>,
    grok: Option<PathBuf>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HarnessDescriptor {
    pub id: Harness,
    pub label: String,
    pub built_in: bool,
    pub visible: bool,
    pub destination_available: bool,
    /// Nothing exists at the destination yet, unlike a file, a broken link, or an unreadable path.
    pub destination_missing: bool,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    Light,
    #[default]
    Dark,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(default)]
pub struct Settings {
    pub source: Option<PathBuf>,
    pub destinations: BTreeMap<Harness, PathBuf>,
    pub custom_harnesses: BTreeMap<Harness, String>,
    /// Only paths the user informed; built-ins otherwise use their default file.
    pub rules_files: BTreeMap<Harness, PathBuf>,
    pub theme: Theme,
    pub check_updates: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            source: None,
            destinations: BTreeMap::new(),
            custom_harnesses: BTreeMap::new(),
            rules_files: BTreeMap::new(),
            theme: Theme::Dark,
            check_updates: true,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsResponse {
    pub settings: Settings,
    pub settings_file: PathBuf,
    pub error: Option<String>,
    pub harnesses: Vec<HarnessDescriptor>,
    pub source_versioned: bool,
}

pub fn defaults() -> Settings {
    defaults_with_roots(&configuration_roots())
}

fn defaults_with_roots(roots: &ConfigurationRoots) -> Settings {
    let mut settings = Settings::default();
    for harness in BUILT_INS {
        if let Some(path) = default_destination(harness, roots) {
            settings.destinations.insert(harness.to_string(), path);
        }
    }
    settings
}

fn configuration_roots() -> ConfigurationRoots {
    let home =
        std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from);
    resolve_configuration_roots(
        home,
        std::env::var_os("CODEX_HOME").map(PathBuf::from),
        std::env::var_os("CLAUDE_CONFIG_DIR")
            .filter(|value| !value.is_empty())
            .map(PathBuf::from),
        std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from),
        std::env::var_os("GROK_HOME")
            .filter(|value| !value.is_empty())
            .map(PathBuf::from),
    )
}

fn resolve_configuration_roots(
    home: Option<PathBuf>,
    codex_home: Option<PathBuf>,
    claude_config_dir: Option<PathBuf>,
    xdg_config_home: Option<PathBuf>,
    grok_home: Option<PathBuf>,
) -> ConfigurationRoots {
    ConfigurationRoots {
        codex: codex_home.or_else(|| home.as_ref().map(|path| path.join(".codex"))),
        claude: claude_config_dir.or_else(|| home.as_ref().map(|path| path.join(".claude"))),
        antigravity: home
            .as_ref()
            .map(|path| path.join(".gemini").join("config")),
        open_code: xdg_config_home
            .or_else(|| home.as_ref().map(|path| path.join(".config")))
            .map(|path| path.join("opencode")),
        cursor: home.as_ref().map(|path| path.join(".cursor")),
        grok: grok_home.or_else(|| home.as_ref().map(|path| path.join(".grok"))),
    }
}

fn configuration_root<'a>(harness: &str, roots: &'a ConfigurationRoots) -> Option<&'a Path> {
    match harness {
        "codex" => roots.codex.as_deref(),
        "claude" => roots.claude.as_deref(),
        "antigravity" => roots.antigravity.as_deref(),
        "open_code" => roots.open_code.as_deref(),
        "cursor" => roots.cursor.as_deref(),
        "grok" => roots.grok.as_deref(),
        _ => None,
    }
}

fn default_destination(harness: &str, roots: &ConfigurationRoots) -> Option<PathBuf> {
    configuration_root(harness, roots).map(|path| path.join("skills"))
}

pub fn default_rules_files() -> BTreeMap<Harness, PathBuf> {
    default_rules_files_with_roots(&configuration_roots())
}

fn default_rules_files_with_roots(roots: &ConfigurationRoots) -> BTreeMap<Harness, PathBuf> {
    BUILT_INS
        .into_iter()
        .filter_map(|id| {
            let path = match id {
                "claude" => configuration_root(id, roots)?.join("CLAUDE.md"),
                // Skills live in ~/.gemini/config, but the IDE reads its global rules one level up.
                "antigravity" => configuration_root(id, roots)?.parent()?.join("GEMINI.md"),
                // The Grok Build desktop app runs its agents from the CLI's folder.
                "cursor" => roots.grok.as_deref()?.join("AGENTS.md"),
                _ => configuration_root(id, roots)?.join("AGENTS.md"),
            };
            Some((id.to_string(), path))
        })
        .collect()
}

fn harness_descriptors(settings: &Settings, roots: &ConfigurationRoots) -> Vec<HarnessDescriptor> {
    let mut descriptors: Vec<_> = BUILT_INS
        .into_iter()
        .map(|id| {
            let default = default_destination(id, roots);
            let destination = settings.destinations.get(id);
            let destination_available = destination.is_some_and(|path| path.is_dir());
            let configured_override = destination
                .is_some_and(|path| default.as_ref().is_none_or(|default| path != default));
            let configured = configuration_root(id, roots).is_some_and(Path::is_dir);
            HarnessDescriptor {
                id: id.to_string(),
                label: builtin_label(id).unwrap_or(id).to_string(),
                built_in: true,
                visible: configured || (configured_override && destination_available),
                destination_available,
                destination_missing: destination.is_some_and(|path| is_missing(path)),
            }
        })
        .collect();
    descriptors.extend(settings.custom_harnesses.iter().map(|(id, name)| {
        HarnessDescriptor {
            id: id.clone(),
            label: name.clone(),
            built_in: false,
            visible: true,
            destination_available: settings
                .destinations
                .get(id)
                .is_some_and(|path| path.is_dir()),
            destination_missing: settings
                .destinations
                .get(id)
                .is_some_and(|path| is_missing(path)),
        }
    }));
    descriptors
}

fn is_missing(path: &Path) -> bool {
    path.symlink_metadata()
        .is_err_and(|error| error.kind() == std::io::ErrorKind::NotFound)
}

fn builtin_label(id: &str) -> Option<&'static str> {
    match id {
        "codex" => Some("Codex"),
        "claude" => Some("Claude Code"),
        "antigravity" => Some("Antigravity IDE"),
        "open_code" => Some("OpenCode"),
        "cursor" => Some("Grok Build"),
        "grok" => Some("Grok Build CLI"),
        _ => None,
    }
}

pub fn harness_label<'a>(settings: &'a Settings, id: &str) -> Option<&'a str> {
    if BUILT_INS.contains(&id) {
        builtin_label(id)
    } else {
        settings.custom_harnesses.get(id).map(String::as_str)
    }
}

fn settings_file(app: &AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_config_dir()
        .map(|path| path.join("settings.json"))
        .map_err(|error| format!("Could not locate the app settings folder: {error}"))
}

pub fn load(app: &AppHandle) -> SettingsResponse {
    let file = match settings_file(app) {
        Ok(file) => file,
        Err(error) => {
            let settings = defaults();
            return SettingsResponse {
                harnesses: harness_descriptors(&settings, &configuration_roots()),
                settings,
                settings_file: PathBuf::new(),
                error: Some(error),
                source_versioned: false,
            };
        }
    };
    let (settings, error) = load_file(&file);
    let harnesses = harness_descriptors(&settings, &configuration_roots());
    SettingsResponse {
        source_versioned: settings
            .source
            .as_deref()
            .is_some_and(crate::git::is_versioned),
        settings,
        settings_file: file,
        error,
        harnesses,
    }
}

fn load_file(file: &Path) -> (Settings, Option<String>) {
    match fs::read(file) {
        Ok(bytes) => match serde_json::from_slice::<Settings>(&bytes) {
            Ok(mut settings) => {
                if let Err(error) = validate_registry(&settings) {
                    return (defaults(), Some(format!(
                        "Settings at {} are invalid: {error}. Correct the file before changing settings.", file.display()
                    )));
                }
                for (harness, path) in defaults().destinations {
                    settings.destinations.entry(harness).or_insert(path);
                }
                (settings, None)
            }
            Err(error) => (defaults(), Some(format!(
                "Settings at {} are invalid: {error}. Correct the file before changing settings.", file.display()
            ))),
        },
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => (defaults(), None),
        Err(error) => (defaults(), Some(format!("Could not read {}: {error}", file.display()))),
    }
}

pub fn save(app: &AppHandle, settings: Settings) -> Result<bool, String> {
    let file = settings_file(app)?;
    save_file(&file, settings)
}

pub(crate) fn save_file(file: &Path, settings: Settings) -> Result<bool, String> {
    let previous = match fs::read(file) {
        Ok(bytes) => {
            let previous = serde_json::from_slice::<Settings>(&bytes).map_err(|error| {
                format!(
                    "Settings at {} are invalid and were not overwritten: {error}",
                    file.display()
                )
            })?;
            validate_registry(&previous).map_err(|error| {
                format!(
                    "Settings at {} are invalid and were not overwritten: {error}",
                    file.display()
                )
            })?;
            Some(previous)
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(error) => return Err(format!("Could not read {}: {error}", file.display())),
    };
    validate_registry(&settings)?;
    if previous
        .as_ref()
        .is_none_or(|old| old.source != settings.source)
    {
        validate_source(&settings)?;
    }
    validate_destinations(&settings, previous.as_ref())?;
    validate_rules_files(&settings, previous.as_ref())?;

    let mut effective_previous = previous.clone().unwrap_or_else(defaults);
    let mut effective_next = settings.clone();
    for (harness, path) in defaults().destinations {
        effective_previous
            .destinations
            .entry(harness.clone())
            .or_insert(path.clone());
        effective_next.destinations.entry(harness).or_insert(path);
    }
    let operational_change = effective_previous.source != effective_next.source
        || effective_previous.destinations != effective_next.destinations
        || effective_previous.custom_harnesses != effective_next.custom_harnesses;
    let bytes = serde_json::to_vec_pretty(&settings).map_err(|error| error.to_string())?;
    let parent = file
        .parent()
        .ok_or_else(|| "Settings path has no parent folder".to_string())?;
    fs::create_dir_all(parent).map_err(|error| {
        format!(
            "Could not create settings folder {}: {error}",
            parent.display()
        )
    })?;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let temporary = parent.join(format!("settings-{now}-{}.tmp", std::process::id()));
    let write_result = (|| {
        let mut output = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)?;
        output.write_all(&bytes)?;
        output.sync_all()?;
        fs::rename(&temporary, file)
    })();
    if write_result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    write_result.map_err(|error| format!("Could not save {}: {error}", file.display()))?;
    Ok(operational_change)
}

fn validate_registry(settings: &Settings) -> Result<(), String> {
    let built_ins: BTreeSet<&str> = BUILT_INS.into_iter().collect();
    for id in settings
        .destinations
        .keys()
        .chain(settings.rules_files.keys())
    {
        if !built_ins.contains(id.as_str()) && !settings.custom_harnesses.contains_key(id) {
            return Err(format!("Unknown harness identity '{id}'"));
        }
    }
    for (id, name) in &settings.custom_harnesses {
        if !valid_custom_id(id) || built_ins.contains(id.as_str()) {
            return Err(format!("Malformed custom harness identity '{id}'"));
        }
        if name.trim().is_empty() {
            return Err(format!("Custom harness '{id}' needs a nonempty name"));
        }
        if !settings.destinations.contains_key(id) {
            return Err(format!("Custom harness '{id}' has no destination"));
        }
    }
    Ok(())
}

fn valid_custom_id(id: &str) -> bool {
    let Some(uuid) = id.strip_prefix("custom-") else {
        return false;
    };
    uuid.len() == 36
        && uuid.bytes().enumerate().all(|(i, byte)| {
            if [8, 13, 18, 23].contains(&i) {
                byte == b'-'
            } else {
                byte.is_ascii_hexdigit()
            }
        })
}

fn validate_destinations(settings: &Settings, previous: Option<&Settings>) -> Result<(), String> {
    for (id, destination) in &settings.destinations {
        let changed = previous.and_then(|old| old.destinations.get(id)) != Some(destination);
        if changed {
            if !destination.is_absolute() {
                return Err("Destination folder must use an absolute path.".into());
            }
            match fs::read_dir(destination) {
                Ok(_) => {}
                Err(error)
                    if error.kind() == std::io::ErrorKind::NotFound
                        && !settings.custom_harnesses.contains_key(id) => {}
                Err(error) => {
                    return Err(format!(
                        "Destination is not an accessible directory: {}: {error}",
                        destination.display()
                    ));
                }
            }
        }
    }
    Ok(())
}

fn validate_rules_files(settings: &Settings, previous: Option<&Settings>) -> Result<(), String> {
    for (id, file) in &settings.rules_files {
        if previous.and_then(|old| old.rules_files.get(id)) == Some(file) {
            continue;
        }
        if !file.is_absolute() {
            return Err("Rules file must use an absolute path.".into());
        }
        if !file.parent().is_some_and(Path::is_dir) {
            return Err(format!(
                "The folder of the rules file does not exist: {}",
                file.display()
            ));
        }
        if file.is_dir() {
            return Err(format!(
                "Rules file is a folder, not a file: {}",
                file.display()
            ));
        }
    }
    Ok(())
}

fn validate_source(settings: &Settings) -> Result<(), String> {
    if let Some(source) = &settings.source {
        if !source.is_absolute() {
            return Err("Source folder must use an absolute path.".into());
        }
        fs::read_dir(source).map_err(|error| {
            format!(
                "Source folder is not accessible: {}: {error}",
                source.display()
            )
        })?;
    }
    Ok(())
}

pub fn configured_destination<'a>(settings: &'a Settings, harness: &str) -> Option<&'a Path> {
    harness_label(settings, harness)?;
    settings.destinations.get(harness).map(PathBuf::as_path)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CUSTOM: &str = "custom-550e8400-e29b-41d4-a716-446655440000";

    #[test]
    fn missing_defaults_are_effective_noops_and_registry_changes_are_operational() {
        let temp = tempfile::tempdir().unwrap();
        let file = temp.path().join("settings.json");
        fs::write(&file, b"{}").unwrap();
        let (mut current, error) = load_file(&file);
        assert!(error.is_none());
        assert!(!save_file(&file, current.clone()).unwrap());
        current.theme = Theme::Light;
        assert!(!save_file(&file, current.clone()).unwrap());
        let id = "custom-00000000-0000-0000-0000-000000000001".to_string();
        current
            .custom_harnesses
            .insert(id.clone(), "Example".into());
        current
            .destinations
            .insert(id.clone(), temp.path().to_path_buf());
        assert!(save_file(&file, current.clone()).unwrap());
        current.custom_harnesses.insert(id, "Renamed".into());
        assert!(save_file(&file, current).unwrap());
    }

    #[test]
    fn old_settings_load_with_empty_custom_registry_and_builtin_defaults() {
        let directory = tempfile::tempdir().unwrap();
        let file = directory.path().join("settings.json");
        let source = directory.path().join("source");
        let override_path = directory.path().join("codex-override");
        let mut old = serde_json::to_value(Settings {
            source: Some(source.clone()),
            destinations: [("codex".into(), override_path.clone())].into(),
            theme: Theme::Light,
            ..Settings::default()
        })
        .unwrap();
        old.as_object_mut().unwrap().remove("custom_harnesses");
        old.as_object_mut().unwrap().remove("rules_files");
        old.as_object_mut().unwrap().remove("check_updates");
        let original = serde_json::to_vec(&old).unwrap();
        fs::write(&file, &original).unwrap();
        let (settings, error) = load_file(&file);
        assert!(error.is_none());
        assert_eq!(settings.custom_harnesses.len(), 0);
        assert!(settings.rules_files.is_empty());
        assert_eq!(settings.destinations.len(), 6);
        assert_eq!(settings.destinations["codex"], override_path);
        assert_eq!(settings.source, Some(source));
        assert_eq!(settings.theme, Theme::Light);
        assert!(settings.check_updates);
        assert_eq!(fs::read(&file).unwrap(), original);
    }

    #[test]
    fn defaults_resolve_all_harnesses_without_creating_directories() {
        let home = tempfile::tempdir().unwrap();
        let roots =
            resolve_configuration_roots(Some(home.path().to_path_buf()), None, None, None, None);
        let settings = defaults_with_roots(&roots);
        assert_eq!(settings.destinations.len(), 6);
        assert_eq!(
            settings.destinations["grok"],
            home.path().join(".grok/skills")
        );
        assert_eq!(
            settings.destinations["cursor"],
            home.path().join(".cursor/skills")
        );
        assert_eq!(harness_label(&settings, "cursor"), Some("Grok Build"));
        assert_eq!(settings.theme, Theme::Dark);
        assert!(settings
            .destinations
            .values()
            .all(|destination| !destination.exists()));
        assert!(home.path().read_dir().unwrap().next().is_none());
    }

    #[test]
    fn default_rules_files_follow_configuration_roots() {
        let home = PathBuf::from("home");
        let roots = resolve_configuration_roots(Some(home.clone()), None, None, None, None);
        let files = default_rules_files_with_roots(&roots);
        assert_eq!(files.len(), 6);
        assert_eq!(files["codex"], home.join(".codex/AGENTS.md"));
        assert_eq!(files["claude"], home.join(".claude/CLAUDE.md"));
        assert_eq!(files["antigravity"], home.join(".gemini/GEMINI.md"));
        assert_eq!(files["open_code"], home.join(".config/opencode/AGENTS.md"));
        assert_eq!(files["grok"], home.join(".grok/AGENTS.md"));
        assert_eq!(files["cursor"], files["grok"]);

        let roots = resolve_configuration_roots(
            Some(home),
            Some("codex".into()),
            Some("claude".into()),
            Some("xdg".into()),
            Some("grok".into()),
        );
        let files = default_rules_files_with_roots(&roots);
        assert_eq!(files["codex"], PathBuf::from("codex/AGENTS.md"));
        assert_eq!(files["claude"], PathBuf::from("claude/CLAUDE.md"));
        assert_eq!(files["open_code"], PathBuf::from("xdg/opencode/AGENTS.md"));
        assert_eq!(files["grok"], PathBuf::from("grok/AGENTS.md"));
        assert_eq!(files["cursor"], files["grok"]);
    }

    #[test]
    fn informed_rules_files_are_validated_when_changed_and_are_not_operational() {
        let root = tempfile::tempdir().unwrap();
        let file = root.path().join("settings.json");
        let folder = root.path().join("rules");
        fs::create_dir(&folder).unwrap();
        let mut settings = defaults();
        save_file(&file, settings.clone()).unwrap();
        for (id, path) in [
            ("codex", PathBuf::from("AGENTS.md")),
            ("codex", root.path().join("missing/AGENTS.md")),
            ("codex", folder.clone()),
            ("rogue", folder.join("AGENTS.md")),
        ] {
            let mut invalid = settings.clone();
            invalid.rules_files.insert(id.into(), path);
            assert!(save_file(&file, invalid).is_err());
        }
        settings
            .rules_files
            .insert("codex".into(), folder.join("AGENTS.md"));
        assert!(!save_file(&file, settings.clone()).unwrap());
        assert!(!folder.join("AGENTS.md").exists());
        fs::remove_dir(&folder).unwrap();
        settings.theme = Theme::Light;
        save_file(&file, settings.clone()).unwrap();
        assert_eq!(load_file(&file).0.rules_files, settings.rules_files);
    }

    #[test]
    fn grok_visibility_follows_configuration_and_destination_override() {
        let home = tempfile::tempdir().unwrap();
        let roots = resolve_configuration_roots(Some(home.path().into()), None, None, None, None);
        let mut settings = defaults_with_roots(&roots);
        let descriptor = |settings: &Settings| {
            harness_descriptors(settings, &roots)
                .into_iter()
                .find(|descriptor| descriptor.id == "grok")
                .unwrap()
        };
        assert!(!descriptor(&settings).visible);
        fs::create_dir(home.path().join(".grok")).unwrap();
        let grok = descriptor(&settings);
        assert!(grok.visible && grok.built_in);
        assert_eq!(grok.label, "Grok Build CLI");
        assert!(!grok.destination_available && grok.destination_missing);
        assert!(!settings.destinations["grok"].exists());
        fs::write(home.path().join(".grok/skills"), "not a folder").unwrap();
        let grok = descriptor(&settings);
        assert!(!grok.destination_available && !grok.destination_missing);
        fs::remove_file(home.path().join(".grok/skills")).unwrap();
        fs::remove_dir(home.path().join(".grok")).unwrap();
        let destination = home.path().join("override");
        fs::create_dir(&destination).unwrap();
        settings.destinations.insert("grok".into(), destination);
        assert!(descriptor(&settings).visible);
        assert!(descriptor(&settings).destination_available);
        assert!(validate_registry(&settings).is_ok());
    }

    #[test]
    fn configuration_roots_follow_runtime_environment_values() {
        let home = PathBuf::from("home-root");
        let codex_home = PathBuf::from("codex-root");
        let claude_home = PathBuf::from("claude-root");
        let xdg_home = PathBuf::from("xdg-root");
        let grok_home = PathBuf::from("grok-root");
        let roots = resolve_configuration_roots(
            Some(home.clone()),
            Some(codex_home.clone()),
            Some(claude_home.clone()),
            Some(xdg_home.clone()),
            Some(grok_home.clone()),
        );
        assert_eq!(roots.codex, Some(codex_home));
        assert_eq!(roots.claude, Some(claude_home));
        assert_eq!(roots.antigravity, Some(home.join(".gemini").join("config")));
        assert_eq!(roots.open_code, Some(xdg_home.join("opencode")));
        assert_eq!(roots.cursor, Some(home.join(".cursor")));
        assert_eq!(roots.grok, Some(grok_home));

        let fallback = resolve_configuration_roots(Some(home.clone()), None, None, None, None);
        assert_eq!(fallback.claude, Some(home.join(".claude")));
        assert_eq!(fallback.grok, Some(home.join(".grok")));
    }

    #[test]
    fn built_in_visibility_uses_existing_configuration_or_directory_override() {
        let root = tempfile::tempdir().unwrap();
        let codex_config = root.path().join(".codex");
        let override_destination = root.path().join("override");
        fs::create_dir(&codex_config).unwrap();
        fs::create_dir(&override_destination).unwrap();
        let roots = resolve_configuration_roots(Some(root.path().into()), None, None, None, None);
        let mut settings = Settings::default();
        settings
            .destinations
            .insert("codex".into(), codex_config.join("skills"));
        settings
            .destinations
            .insert("claude".into(), override_destination.clone());
        let descriptors = harness_descriptors(&settings, &roots);
        assert!(descriptors[0].visible);
        assert!(!descriptors[0].destination_available);
        assert!(descriptors[1].visible && descriptors[1].destination_available);
        assert!(!descriptors[2].visible);
        assert!(!descriptors[3].visible);
        assert_eq!(fs::read_dir(&codex_config).unwrap().count(), 0);
        assert_eq!(fs::read_dir(&override_destination).unwrap().count(), 0);
    }

    #[test]
    fn override_is_visible_without_a_resolved_default_root() {
        let root = tempfile::tempdir().unwrap();
        let override_destination = root.path().join("skills");
        fs::create_dir(&override_destination).unwrap();
        let settings = Settings {
            destinations: [("codex".into(), override_destination)].into(),
            ..Settings::default()
        };
        let descriptors = harness_descriptors(
            &settings,
            &resolve_configuration_roots(None, None, None, None, None),
        );
        assert!(descriptors[0].visible);
        assert!(descriptors[0].destination_available);
    }

    #[test]
    fn descriptors_keep_missing_custom_and_filter_builtins() {
        let root = tempfile::tempdir().unwrap();
        let codex_config = root.path().join(".codex");
        fs::create_dir(&codex_config).unwrap();
        let missing = root.path().join("missing-custom");
        let mut settings = Settings::default();
        settings
            .destinations
            .insert("codex".into(), codex_config.join("skills"));
        settings.destinations.insert(CUSTOM.into(), missing.clone());
        settings
            .custom_harnesses
            .insert(CUSTOM.into(), "Research".into());
        let descriptors = harness_descriptors(
            &settings,
            &resolve_configuration_roots(Some(root.path().into()), None, None, None, None),
        );
        assert!(descriptors[0].visible);
        assert_eq!(descriptors.last().unwrap().id, CUSTOM);
        assert!(descriptors.last().unwrap().visible);
        assert!(!descriptors.last().unwrap().destination_available);
        assert!(!missing.exists());
    }

    #[test]
    fn registry_rejects_unknown_malformed_and_incomplete_entries() {
        let mut settings = Settings::default();
        settings
            .destinations
            .insert("rogue".into(), PathBuf::from("x"));
        assert!(validate_registry(&settings)
            .unwrap_err()
            .contains("Unknown"));
        settings.destinations.clear();
        settings
            .custom_harnesses
            .insert("custom-bad".into(), "Name".into());
        assert!(validate_registry(&settings)
            .unwrap_err()
            .contains("Malformed"));
        settings.custom_harnesses.clear();
        settings.custom_harnesses.insert(CUSTOM.into(), " ".into());
        assert!(validate_registry(&settings)
            .unwrap_err()
            .contains("nonempty"));
        settings
            .custom_harnesses
            .insert(CUSTOM.into(), "Name".into());
        assert!(validate_registry(&settings)
            .unwrap_err()
            .contains("no destination"));
    }

    #[test]
    fn custom_destination_is_checked_only_when_added_or_changed() {
        let root = tempfile::tempdir().unwrap();
        let destination = root.path().join("skills");
        fs::create_dir(&destination).unwrap();
        let mut settings = defaults();
        settings
            .destinations
            .insert(CUSTOM.into(), destination.clone());
        settings
            .custom_harnesses
            .insert(CUSTOM.into(), "Research".into());
        validate_destinations(&settings, None).unwrap();
        let file = root.path().join("settings.json");
        save_file(&file, settings.clone()).unwrap();
        let previous = settings.clone();
        fs::remove_dir(&destination).unwrap();
        let mut renamed = settings;
        renamed
            .custom_harnesses
            .insert(CUSTOM.into(), "Renamed".into());
        validate_destinations(&renamed, Some(&previous)).unwrap();
        assert!(validate_destinations(&renamed, None).is_err());
        let original = fs::read(&file).unwrap();
        let mut invalid_path = previous.clone();
        invalid_path
            .destinations
            .insert(CUSTOM.into(), root.path().join("other-missing"));
        assert!(save_file(&file, invalid_path).is_err());
        assert_eq!(fs::read(&file).unwrap(), original);
        renamed.theme = Theme::Light;
        save_file(&file, renamed).unwrap();
        let (reloaded, error) = load_file(&file);
        assert!(error.is_none());
        assert_eq!(reloaded.custom_harnesses[CUSTOM], "Renamed");
        assert_eq!(reloaded.theme, Theme::Light);
    }

    #[test]
    fn typed_paths_reject_relative_and_file_destinations_without_saving() {
        let root = tempfile::tempdir().unwrap();
        let file = root.path().join("settings.json");
        let source = root.path().join("source");
        fs::create_dir(&source).unwrap();
        let missing = root.path().join("missing");
        let original = Settings {
            source: Some(source.clone()),
            destinations: [("codex".into(), missing.clone())].into(),
            ..Settings::default()
        };
        save_file(&file, original.clone()).unwrap();
        assert!(!missing.exists());
        let bytes = fs::read(&file).unwrap();
        let not_directory = root.path().join("file");
        fs::write(&not_directory, b"keep").unwrap();
        for destination in [PathBuf::from("relative"), not_directory] {
            let mut next = original.clone();
            next.destinations.insert("codex".into(), destination);
            assert!(save_file(&file, next).is_err());
            assert_eq!(fs::read(&file).unwrap(), bytes);
        }
        for invalid_source in [PathBuf::from("relative"), missing] {
            let mut next = original.clone();
            next.source = Some(invalid_source);
            assert!(save_file(&file, next).is_err());
            assert_eq!(fs::read(&file).unwrap(), bytes);
        }
    }

    #[test]
    fn custom_registration_rename_and_removal_persist_without_touching_folder() {
        let root = tempfile::tempdir().unwrap();
        let folder = root.path().join("skills");
        fs::create_dir(&folder).unwrap();
        fs::write(folder.join("keep.txt"), "untouched").unwrap();
        let file = root.path().join("settings.json");
        let mut settings = defaults();
        settings.destinations.insert(CUSTOM.into(), folder.clone());
        settings
            .custom_harnesses
            .insert(CUSTOM.into(), "Research".into());
        save_file(&file, settings.clone()).unwrap();
        settings
            .custom_harnesses
            .insert(CUSTOM.into(), "Renamed".into());
        save_file(&file, settings.clone()).unwrap();
        let (loaded, error) = load_file(&file);
        assert!(error.is_none());
        assert_eq!(loaded.custom_harnesses[CUSTOM], "Renamed");
        settings.custom_harnesses.remove(CUSTOM);
        settings.destinations.remove(CUSTOM);
        save_file(&file, settings).unwrap();
        let (loaded, error) = load_file(&file);
        assert!(error.is_none());
        assert!(!loaded.custom_harnesses.contains_key(CUSTOM));
        assert_eq!(
            fs::read_to_string(folder.join("keep.txt")).unwrap(),
            "untouched"
        );
    }

    #[test]
    fn semantic_malformed_settings_are_not_overwritten() {
        let root = tempfile::tempdir().unwrap();
        let file = root.path().join("settings.json");
        fs::write(
            &file,
            r#"{"source":null,"destinations":{"rogue":"x"},"theme":"dark"}"#,
        )
        .unwrap();
        let original = fs::read(&file).unwrap();
        assert!(load_file(&file).1.unwrap().contains("Unknown harness"));
        assert!(save_file(&file, Settings::default())
            .unwrap_err()
            .contains("Unknown harness"));
        assert_eq!(fs::read(&file).unwrap(), original);
    }

    #[test]
    fn malformed_settings_are_not_overwritten() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("settings.json");
        fs::write(&path, "{broken").unwrap();
        let original = fs::read(&path).unwrap();
        assert!(save_file(&path, Settings::default()).is_err());
        assert_eq!(fs::read(&path).unwrap(), original);
    }

    #[test]
    fn settings_round_trip_and_unavailable_remembered_source() {
        let directory = tempfile::tempdir().unwrap();
        let source = directory.path().join("source");
        fs::create_dir(&source).unwrap();
        let file = directory.path().join("settings.json");
        let settings = Settings {
            source: Some(source.clone()),
            theme: Theme::Light,
            ..defaults()
        };
        save_file(&file, settings).unwrap();
        let (mut loaded, error) = load_file(&file);
        assert!(error.is_none());
        assert_eq!(loaded.theme, Theme::Light);
        fs::remove_dir(&source).unwrap();
        loaded.theme = Theme::Dark;
        save_file(&file, loaded).unwrap();
        let (loaded, error) = load_file(&file);
        assert!(error.is_none());
        assert_eq!(loaded.source, Some(source));
    }
}
