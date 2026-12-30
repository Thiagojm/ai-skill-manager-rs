use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    path::{Path, PathBuf},
};

use crate::{
    manager::{path_key_for_ops, Harness},
    operations,
    settings::Settings,
};

const MAX_BYTES: usize = 1024 * 1024;
const MISSING: &str = "missing";

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RulesFile {
    pub harness: Harness,
    pub path: Option<PathBuf>,
    pub default_path: Option<PathBuf>,
    pub resolved_path: Option<PathBuf>,
    pub exists: bool,
    /// Text with LF line endings and no byte order mark, as an editor field reports it.
    pub content: String,
    pub crlf: bool,
    pub revision: String,
    pub warnings: Vec<String>,
    pub error: Option<String>,
}

/// What the user confirmed. The path is compared with the configured one, never written to directly.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RulesTarget {
    pub harness: Harness,
    pub resolved_path: PathBuf,
    pub revision: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RulesResult {
    pub harnesses: Vec<Harness>,
    pub path: PathBuf,
    pub outcome: &'static str,
    pub message: Option<String>,
}

struct Current {
    resolved: PathBuf,
    bytes: Option<Vec<u8>>,
    text: String,
}

impl Current {
    fn revision(&self) -> String {
        match &self.bytes {
            Some(bytes) => format!("{:x}", Sha256::digest(bytes)),
            None => MISSING.into(),
        }
    }

    fn crlf(&self) -> bool {
        self.bytes
            .as_ref()
            .is_some_and(|bytes| bytes.windows(2).any(|pair| pair == b"\r\n"))
    }
}

fn configured<'a>(
    settings: &'a Settings,
    defaults: &'a BTreeMap<Harness, PathBuf>,
    harness: &str,
) -> Option<&'a PathBuf> {
    settings
        .rules_files
        .get(harness)
        .or_else(|| defaults.get(harness))
}

fn normalize(text: &str) -> String {
    text.strip_prefix('\u{feff}')
        .unwrap_or(text)
        .replace("\r\n", "\n")
        .replace('\r', "\n")
}

fn read(path: &Path) -> Result<Current, String> {
    let missing = path
        .symlink_metadata()
        .is_err_and(|error| error.kind() == std::io::ErrorKind::NotFound);
    if missing {
        let (Some(parent), Some(name)) = (path.parent(), path.file_name()) else {
            return Err(format!("{} is not a file path.", path.display()));
        };
        let parent = parent.canonicalize().map_err(|error| {
            format!(
                "The folder of the rules file is unavailable: {}: {error}",
                parent.display()
            )
        })?;
        return Ok(Current {
            resolved: crate::normalize_explorer_target(parent.join(name)),
            bytes: None,
            text: String::new(),
        });
    }
    let failed = |error: std::io::Error| format!("Could not read {}: {error}", path.display());
    let resolved = path.canonicalize().map_err(failed)?;
    let metadata = resolved.metadata().map_err(failed)?;
    if !metadata.is_file() {
        return Err(format!("{} is not a regular file.", path.display()));
    }
    if metadata.len() > MAX_BYTES as u64 {
        return Err(format!("{} is larger than 1 MiB.", path.display()));
    }
    let bytes = fs::read(&resolved).map_err(failed)?;
    let text = std::str::from_utf8(&bytes)
        .map_err(|_| format!("{} is not UTF-8 text.", path.display()))?;
    Ok(Current {
        resolved: crate::normalize_explorer_target(resolved),
        text: normalize(text),
        bytes: Some(bytes),
    })
}

pub fn load(
    settings: &Settings,
    harnesses: &[Harness],
    defaults: &BTreeMap<Harness, PathBuf>,
) -> Vec<RulesFile> {
    harnesses
        .iter()
        .map(|harness| {
            let path = configured(settings, defaults, harness).cloned();
            let mut file = RulesFile {
                harness: harness.clone(),
                default_path: defaults.get(harness).cloned(),
                resolved_path: None,
                exists: false,
                content: String::new(),
                crlf: false,
                revision: String::new(),
                warnings: Vec::new(),
                error: None,
                path,
            };
            if let Some(path) = &file.path {
                match read(path) {
                    Ok(current) => {
                        file.exists = current.bytes.is_some();
                        file.crlf = current.crlf();
                        file.revision = current.revision();
                        file.warnings = warnings(harness, path, file.exists, defaults);
                        file.content = current.text;
                        file.resolved_path = Some(current.resolved);
                    }
                    Err(error) => file.error = Some(error),
                }
            }
            file
        })
        .collect()
}

fn warnings(
    harness: &str,
    path: &Path,
    exists: bool,
    defaults: &BTreeMap<Harness, PathBuf>,
) -> Vec<String> {
    let has_text = |path: &Path| {
        path.metadata()
            .is_ok_and(|data| data.is_file() && data.len() > 0)
    };
    let claude = defaults.get("claude").filter(|path| has_text(path));
    let mut warnings = Vec::new();
    match harness {
        "codex" => {
            let other = path.with_file_name("AGENTS.override.md");
            if has_text(&other) {
                warnings.push(format!(
                    "Codex uses {} instead of this file.",
                    other.display()
                ));
            }
        }
        "antigravity" => {
            let other = defaults
                .get(harness)
                .map(|path| path.with_file_name("AGENTS.md"));
            if let Some(other) = other.filter(|other| other != path && has_text(other)) {
                warnings.push(format!("Antigravity also loads {}.", other.display()));
            }
        }
        "grok" => {
            if let Some(claude) = claude {
                warnings.push(format!(
                    "By default, Grok Build CLI also loads {}, so equal rules are read twice.",
                    claude.display()
                ));
            }
        }
        "open_code" => {
            if let Some(claude) = claude.filter(|_| !exists) {
                warnings.push(format!(
                    "Until this file exists, OpenCode reads {}.",
                    claude.display()
                ));
            }
        }
        _ => {}
    }
    warnings
}

pub fn save(
    settings: &Settings,
    harnesses: &[Harness],
    defaults: &BTreeMap<Harness, PathBuf>,
    content: &str,
    targets: Vec<RulesTarget>,
    mut recycle: impl FnMut(&Path) -> Result<(), String>,
    mut place: impl FnMut(&Path, &Path) -> Result<(), String>,
) -> Result<Vec<RulesResult>, String> {
    let content = normalize(content);
    let mut groups: BTreeMap<String, Vec<RulesTarget>> = BTreeMap::new();
    for target in targets {
        if !harnesses.contains(&target.harness) {
            return Err(format!("Unknown harness identity '{}'", target.harness));
        }
        groups
            .entry(path_key_for_ops(&target.resolved_path))
            .or_default()
            .push(target);
    }
    Ok(groups
        .into_values()
        .map(|group| {
            let result = check(settings, defaults, &group)
                .and_then(|current| write(&current, &content, &mut recycle, &mut place));
            let (outcome, message) = match result {
                Ok(outcome) => (outcome, None),
                Err(error) => ("failed", Some(error)),
            };
            RulesResult {
                path: group[0].resolved_path.clone(),
                harnesses: group.into_iter().map(|target| target.harness).collect(),
                outcome,
                message,
            }
        })
        .collect())
}

/// Every harness of the group must still point to the confirmed file, with the confirmed content.
fn check(
    settings: &Settings,
    defaults: &BTreeMap<Harness, PathBuf>,
    group: &[RulesTarget],
) -> Result<Current, String> {
    let mut checked = None;
    for target in group {
        let path = configured(settings, defaults, &target.harness)
            .ok_or("This harness has no rules file configured.")?;
        let current = read(path)?;
        if path_key_for_ops(&current.resolved) != path_key_for_ops(&target.resolved_path) {
            return Err(
                "The rules file now points to another location. Reload and try again.".into(),
            );
        }
        if current.revision() != target.revision {
            return Err(changed());
        }
        checked = Some(current);
    }
    checked.ok_or_else(|| "No rules file was selected.".into())
}

fn changed() -> String {
    "The file changed outside the app and was left untouched. Reload to see the current text."
        .into()
}

fn write(
    current: &Current,
    content: &str,
    recycle: &mut impl FnMut(&Path) -> Result<(), String>,
    place: &mut impl FnMut(&Path, &Path) -> Result<(), String>,
) -> Result<&'static str, String> {
    let destination = &current.resolved;
    if current.bytes.is_some() && current.text == content {
        return Ok("identical");
    }
    let output = if current.crlf() {
        content.replace('\n', "\r\n")
    } else {
        content.to_string()
    };
    if output.len() > MAX_BYTES {
        return Err("The text is larger than 1 MiB.".into());
    }
    let staged = destination.with_file_name(operations::new_stage_name());
    let prepared = stage(&staged, destination, output.as_bytes(), current).and_then(|()| {
        // The content may have changed while the new file was being prepared.
        if read(destination)?.revision() != current.revision() {
            return Err(changed());
        }
        match &current.bytes {
            None => Ok(false),
            Some(bytes) if bytes.is_empty() => fs::remove_file(destination)
                .map(|()| false)
                .map_err(|error| format!("Could not replace {}: {error}", destination.display())),
            Some(_) => recycle(destination).map(|()| true).map_err(|error| {
                format!("Could not move the current file to the system trash; it was left in place: {error}")
            }),
        }
    });
    let recycled = match prepared {
        Ok(recycled) => recycled,
        Err(error) => {
            let _ = fs::remove_file(&staged);
            return Err(error);
        }
    };
    // shortcut: another program can still create the file between this check and the rename.
    let placed = if destination.symlink_metadata().is_ok() {
        Err("a file with this name appeared meanwhile".into())
    } else {
        place(&staged, destination)
    };
    placed.map_err(|error| {
        if recycled {
            format!(
                "The previous file is in the system trash, but the new one could not be placed: {error}. The new text is in {}.",
                staged.display()
            )
        } else {
            let _ = fs::remove_file(&staged);
            format!("Could not create {}: {error}", destination.display())
        }
    })?;
    Ok(if current.bytes.is_some() {
        "replaced"
    } else {
        "created"
    })
}

fn stage(staged: &Path, destination: &Path, bytes: &[u8], current: &Current) -> Result<(), String> {
    (|| {
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(staged)?;
        file.write_all(bytes)?;
        if cfg!(unix) && current.bytes.is_some() {
            file.set_permissions(destination.metadata()?.permissions())?;
        }
        file.sync_all()
    })()
    .map_err(|error| {
        format!(
            "Could not prepare the new file beside {}: {error}",
            destination.display()
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fixture {
        root: tempfile::TempDir,
        settings: Settings,
        harnesses: Vec<Harness>,
        defaults: BTreeMap<Harness, PathBuf>,
    }

    impl Fixture {
        fn new(files: &[(&str, &str)]) -> Self {
            let root = tempfile::tempdir().unwrap();
            let defaults: BTreeMap<_, _> = files
                .iter()
                .map(|(id, file)| (id.to_string(), root.path().join(file)))
                .collect();
            for path in defaults.values() {
                fs::create_dir_all(path.parent().unwrap()).unwrap();
            }
            Self {
                root,
                settings: Settings::default(),
                harnesses: defaults.keys().cloned().collect(),
                defaults,
            }
        }

        fn put(&self, id: &str, bytes: impl AsRef<[u8]>) {
            fs::write(&self.defaults[id], bytes).unwrap();
        }

        fn bytes(&self, id: &str) -> Vec<u8> {
            fs::read(&self.defaults[id]).unwrap()
        }

        fn load(&self) -> Vec<RulesFile> {
            load(&self.settings, &self.harnesses, &self.defaults)
        }

        fn file(&self, id: &str) -> RulesFile {
            self.load()
                .into_iter()
                .find(|file| file.harness == id)
                .unwrap()
        }

        fn targets(&self) -> Vec<RulesTarget> {
            self.load()
                .into_iter()
                .filter_map(|file| {
                    Some(RulesTarget {
                        harness: file.harness,
                        resolved_path: file.resolved_path?,
                        revision: file.revision,
                    })
                })
                .collect()
        }

        fn trash(&self) -> PathBuf {
            self.root.path().join("trash")
        }

        fn recycle(&self, path: &Path) -> Result<(), String> {
            fs::rename(path, self.trash()).map_err(|error| error.to_string())
        }

        fn save(&self, content: &str, targets: Vec<RulesTarget>) -> Vec<RulesResult> {
            save(
                &self.settings,
                &self.harnesses,
                &self.defaults,
                content,
                targets,
                |path| self.recycle(path),
                |from, to| fs::rename(from, to).map_err(|error| error.to_string()),
            )
            .unwrap()
        }

        fn names(&self, id: &str) -> Vec<String> {
            fs::read_dir(self.defaults[id].parent().unwrap())
                .unwrap()
                .map(|entry| entry.unwrap().file_name().into_string().unwrap())
                .collect()
        }
    }

    #[test]
    fn copy_creates_replaces_and_skips_identical_files() {
        let fixture = Fixture::new(&[
            ("claude", "c/CLAUDE.md"),
            ("codex", "x/AGENTS.md"),
            ("grok", "g/AGENTS.md"),
        ]);
        fixture.put("codex", "old");
        fixture.put("grok", "\u{feff}one\r\ntwo\r\n");
        let results = fixture.save("one\ntwo\n", fixture.targets());
        let outcome = |id: &str| {
            results
                .iter()
                .find(|result| result.harnesses == [id])
                .unwrap()
                .outcome
        };
        assert_eq!(outcome("claude"), "created");
        assert_eq!(outcome("codex"), "replaced");
        assert_eq!(outcome("grok"), "identical");
        assert_eq!(fixture.bytes("claude"), b"one\ntwo\n");
        assert_eq!(fixture.bytes("codex"), b"one\ntwo\n");
        assert_eq!(fixture.bytes("grok"), "\u{feff}one\r\ntwo\r\n".as_bytes());
        assert_eq!(fs::read(fixture.trash()).unwrap(), b"old");
        assert_eq!(fixture.names("codex"), ["AGENTS.md"]);
        assert_eq!(fixture.file("grok").content, "one\ntwo\n");
    }

    #[test]
    fn replacement_keeps_crlf_and_empty_files_skip_the_trash() {
        let fixture = Fixture::new(&[("codex", "x/AGENTS.md")]);
        fixture.put("codex", "a\r\nb");
        assert!(fixture.file("codex").crlf);
        fixture.save("c\nd\r\n", fixture.targets());
        assert_eq!(fixture.bytes("codex"), b"c\r\nd\r\n");
        fixture.save("", fixture.targets());
        assert_eq!(fixture.bytes("codex"), b"");
        fs::remove_file(fixture.trash()).unwrap();
        assert_eq!(
            fixture.save("new", fixture.targets())[0].outcome,
            "replaced"
        );
        assert_eq!(fixture.bytes("codex"), b"new");
        assert!(!fixture.trash().exists());
    }

    #[test]
    fn saving_empty_text_creates_a_missing_file() {
        let fixture = Fixture::new(&[("codex", "x/AGENTS.md")]);
        assert_eq!(fixture.save("", fixture.targets())[0].outcome, "created");
        assert_eq!(fixture.bytes("codex"), b"");
    }

    #[test]
    fn a_shared_file_is_written_once_for_all_its_harnesses() {
        let fixture = Fixture::new(&[("cursor", "g/AGENTS.md"), ("grok", "g/AGENTS.md")]);
        fixture.put("grok", "old");
        let results = fixture.save("new", fixture.targets());
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].harnesses, ["cursor", "grok"]);
        assert_eq!(results[0].outcome, "replaced");
    }

    #[test]
    fn informed_path_overrides_the_default_and_unconfigured_harnesses_have_none() {
        let mut fixture = Fixture::new(&[("codex", "x/AGENTS.md")]);
        fixture.harnesses.push("custom".into());
        assert!(fixture.file("custom").path.is_none());
        let informed = fixture.root.path().join("RULES.md");
        fixture
            .settings
            .rules_files
            .insert("custom".into(), informed.clone());
        fixture.save("text", fixture.targets());
        assert_eq!(fs::read(informed).unwrap(), b"text");
    }

    #[test]
    fn stale_or_redirected_targets_fail_without_stopping_the_others() {
        let mut fixture = Fixture::new(&[
            ("claude", "c/CLAUDE.md"),
            ("codex", "x/AGENTS.md"),
            ("grok", "g/AGENTS.md"),
        ]);
        fixture.put("claude", "old");
        fixture.put("codex", "old");
        let targets = fixture.targets();
        fixture.put("codex", "external");
        fixture
            .settings
            .rules_files
            .insert("grok".into(), fixture.root.path().join("elsewhere.md"));
        let results = fixture.save("new", targets);
        assert_eq!(results.iter().filter(|r| r.outcome == "failed").count(), 2);
        assert_eq!(fixture.bytes("claude"), b"new");
        assert_eq!(fixture.bytes("codex"), b"external");
        assert!(!fixture.defaults["grok"].exists());
        assert!(!fixture.root.path().join("elsewhere.md").exists());
    }

    #[test]
    fn unreadable_files_report_errors_and_are_never_targets() {
        let fixture = Fixture::new(&[
            ("claude", "c/CLAUDE.md"),
            ("codex", "x/AGENTS.md"),
            ("grok", "g/AGENTS.md"),
            ("open_code", "o/AGENTS.md"),
        ]);
        fixture.put("claude", [0xff, 0xfe, 0x00]);
        fixture.put("codex", vec![b'a'; MAX_BYTES + 1]);
        fs::create_dir(&fixture.defaults["grok"]).unwrap();
        fs::remove_dir(fixture.defaults["open_code"].parent().unwrap()).unwrap();
        for file in fixture.load() {
            assert!(file.error.is_some(), "{}", file.harness);
            assert!(file.resolved_path.is_none());
        }
        let target = RulesTarget {
            harness: "claude".into(),
            resolved_path: fixture.defaults["claude"].clone(),
            revision: MISSING.into(),
        };
        assert_eq!(fixture.save("new", vec![target])[0].outcome, "failed");
        assert_eq!(fixture.bytes("claude"), [0xff, 0xfe, 0x00]);
    }

    #[test]
    fn size_limit_applies_to_the_bytes_written() {
        let fixture = Fixture::new(&[("codex", "x/AGENTS.md")]);
        for (size, outcome) in [
            (MAX_BYTES - 1, "created"),
            (MAX_BYTES, "replaced"),
            (MAX_BYTES + 1, "failed"),
        ] {
            let results = fixture.save(&"a".repeat(size), fixture.targets());
            assert_eq!(results[0].outcome, outcome);
            assert!(fixture.file("codex").error.is_none());
        }
        fixture.put("codex", "a\r\n");
        let text = "\n".repeat(MAX_BYTES / 2 + 1);
        assert_eq!(fixture.save(&text, fixture.targets())[0].outcome, "failed");
        assert_eq!(fixture.bytes("codex"), b"a\r\n");
    }

    #[test]
    fn unknown_harness_is_rejected() {
        let fixture = Fixture::new(&[("codex", "x/AGENTS.md")]);
        let mut targets = fixture.targets();
        targets[0].harness = "rogue".into();
        assert!(save(
            &fixture.settings,
            &fixture.harnesses,
            &fixture.defaults,
            "new",
            targets,
            |_| panic!("must not recycle"),
            |_, _| panic!("must not place"),
        )
        .is_err());
    }

    #[test]
    fn failures_keep_the_previous_or_the_new_text() {
        let fixture = Fixture::new(&[("codex", "x/AGENTS.md")]);
        fixture.put("codex", "old");
        let attempt = |recycle: &dyn Fn(&Path) -> Result<(), String>,
                       place: &dyn Fn(&Path, &Path) -> Result<(), String>| {
            save(
                &fixture.settings,
                &fixture.harnesses,
                &fixture.defaults,
                "new",
                fixture.targets(),
                recycle,
                place,
            )
            .unwrap()
            .remove(0)
        };
        let rename = |from: &Path, to: &Path| fs::rename(from, to).map_err(|e| e.to_string());

        let result = attempt(&|_| Err("no trash".into()), &rename);
        assert_eq!(result.outcome, "failed");
        assert_eq!(fixture.bytes("codex"), b"old");
        assert_eq!(fixture.names("codex"), ["AGENTS.md"]);

        let result = attempt(
            &|path| {
                fixture.recycle(path)?;
                fs::write(path, "intruder").map_err(|e| e.to_string())
            },
            &rename,
        );
        assert_eq!(result.outcome, "failed");
        assert_eq!(fixture.bytes("codex"), b"intruder");
        assert_eq!(fs::read(fixture.trash()).unwrap(), b"old");
        assert_eq!(fixture.names("codex").len(), 2);

        fs::remove_dir_all(fixture.defaults["codex"].parent().unwrap()).unwrap();
        fs::create_dir(fixture.defaults["codex"].parent().unwrap()).unwrap();
        fixture.put("codex", "old");
        let result = attempt(&|path| fixture.recycle(path), &|_, _| Err("denied".into()));
        let message = result.message.unwrap();
        let names = fixture.names("codex");
        assert_eq!(names.len(), 1);
        assert!(message.contains(&names[0]));
        let staged = fixture.defaults["codex"].with_file_name(&names[0]);
        assert_eq!(fs::read(staged).unwrap(), b"new");
    }

    #[test]
    fn warnings_describe_other_files_each_harness_reads() {
        let fixture = Fixture::new(&[
            ("antigravity", "a/GEMINI.md"),
            ("claude", "c/CLAUDE.md"),
            ("codex", "x/AGENTS.md"),
            ("grok", "g/AGENTS.md"),
            ("open_code", "o/AGENTS.md"),
        ]);
        let override_file = fixture.defaults["codex"].with_file_name("AGENTS.override.md");
        fs::write(&override_file, "").unwrap();
        assert!(fixture.load().iter().all(|file| file.warnings.is_empty()));
        fs::write(&override_file, "x").unwrap();
        fs::write(
            fixture.defaults["antigravity"].with_file_name("AGENTS.md"),
            "x",
        )
        .unwrap();
        fixture.put("claude", "x");
        for file in fixture.load() {
            assert_eq!(
                file.warnings.len(),
                usize::from(file.harness != "claude"),
                "{}",
                file.harness
            );
        }
        fixture.put("open_code", "x");
        assert!(fixture.file("open_code").warnings.is_empty());
    }

    #[test]
    fn names_differing_only_by_case_follow_the_platform() {
        let mut fixture = Fixture::new(&[("codex", "x/AGENTS.md"), ("grok", "x/agents.md")]);
        fixture.harnesses.sort();
        let results = fixture.save("new", fixture.targets());
        assert_eq!(results.len(), if cfg!(windows) { 1 } else { 2 });
        assert!(results.iter().all(|result| result.outcome == "created"));
    }

    #[cfg(unix)]
    #[test]
    fn links_are_kept_and_permissions_preserved() {
        use std::os::unix::fs::{symlink, PermissionsExt};
        let fixture = Fixture::new(&[("codex", "x/AGENTS.md"), ("grok", "g/AGENTS.md")]);
        let real = fixture.root.path().join("dotfiles.md");
        fs::write(&real, "old").unwrap();
        fs::set_permissions(&real, fs::Permissions::from_mode(0o600)).unwrap();
        symlink(&real, &fixture.defaults["codex"]).unwrap();
        symlink("nowhere", &fixture.defaults["grok"]).unwrap();
        assert!(fixture.file("grok").error.is_some());
        assert_eq!(
            fixture.save("new", fixture.targets())[0].outcome,
            "replaced"
        );
        assert!(fixture.defaults["codex"].is_symlink());
        assert_eq!(fs::read(&real).unwrap(), b"new");
        assert_eq!(real.metadata().unwrap().permissions().mode() & 0o777, 0o600);
        assert_eq!(fs::read(fixture.trash()).unwrap(), b"old");
    }
}
