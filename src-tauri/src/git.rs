use std::{path::Path, process::Command};

/// True when the folder is inside a Git work tree. Reads the disk only and never runs Git.
pub fn is_versioned(folder: &Path) -> bool {
    folder
        .canonicalize()
        .is_ok_and(|path| path.ancestors().any(|parent| parent.join(".git").exists()))
}

/// Fast-forwards the current branch. Git refuses, changing no files, when local work would be lost.
pub fn pull(folder: &Path) -> Result<String, String> {
    let mut command = Command::new("git");
    command
        .arg("-C")
        .arg(folder)
        .args(["pull", "--no-rebase", "--ff-only", "--no-stat"])
        // English output, and no terminal prompt that nobody could see or answer.
        .env("LC_ALL", "C")
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("SSH_ASKPASS_REQUIRE", "force")
        .stdin(std::process::Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let output = command.output().map_err(|error| {
        if error.kind() == std::io::ErrorKind::NotFound {
            "Git was not found. Install Git and restart the app to pull changes.".to_string()
        } else {
            format!("Could not run Git: {error}")
        }
    })?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "Could not pull the skill library. {}",
            if stderr.trim().is_empty() {
                stdout.trim()
            } else {
                stderr.trim()
            }
        ));
    }
    Ok(if stdout.contains("Already up to date") {
        "Skill library is already up to date.".into()
    } else {
        "Skill library updated from Git.".into()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn git(folder: &Path, args: &[&str]) {
        let output = Command::new("git")
            .arg("-C")
            .arg(folder)
            .args(["-c", "user.name=test", "-c", "user.email=test@localhost"])
            .args(["-c", "commit.gpgsign=false", "-c", "core.autocrlf=false"])
            .args(args)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    #[test]
    fn pull_fast_forwards_a_library_and_keeps_local_changes() {
        let root = tempfile::tempdir().unwrap();
        let origin = root.path().join("origin");
        let clone = root.path().join("clone");
        let skill = Path::new("skills").join("One").join("SKILL.md");
        fs::create_dir_all(origin.join("skills/One")).unwrap();
        assert!(!is_versioned(&origin.join("skills")));
        fs::write(origin.join(&skill), "one").unwrap();
        git(&origin, &["init", "-q"]);
        git(&origin, &["add", "."]);
        git(&origin, &["commit", "-qm", "one"]);
        git(root.path(), &["clone", "-q", "origin", "clone"]);

        // The library may be a folder inside the repository.
        let library = clone.join("skills");
        assert!(is_versioned(&library));
        assert!(pull(&library).unwrap().contains("already up to date"));

        fs::write(origin.join(&skill), "two").unwrap();
        git(&origin, &["commit", "-qam", "two"]);
        assert!(pull(&library).unwrap().contains("updated"));
        assert_eq!(fs::read_to_string(clone.join(&skill)).unwrap(), "two");

        fs::write(origin.join(&skill), "three").unwrap();
        git(&origin, &["commit", "-qam", "three"]);
        fs::write(clone.join(&skill), "local edit").unwrap();
        assert!(pull(&library).unwrap_err().contains("Could not pull"));
        assert_eq!(
            fs::read_to_string(clone.join(&skill)).unwrap(),
            "local edit"
        );
    }
}
