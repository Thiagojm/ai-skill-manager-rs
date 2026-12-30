# Global rules design

Status: approved by the user on December 30, 2026.

## Context

Each harness reads a global instruction file that applies to every project. The app manages only skill folders today, so the user edits and copies these files by hand.

Relevant current behavior:
- `settings.rs` resolves the configuration root of each built-in, honoring `CODEX_HOME`, `CLAUDE_CONFIG_DIR`, `XDG_CONFIG_HOME`, and `GROK_HOME`.
- `operations.rs` serializes mutations with `acquire()` and recycles paths with `recycle_to_system`.
- Settings are one JSON file whose missing fields take defaults.

## Goals

1. View and edit the global rules file of each visible harness.
2. Copy one harness's rules to selected harnesses, or to all of them at once.
3. Let the user inform the rules folder and file name by hand, for custom harnesses and as an override for built-ins.

Non-goals: merging or appending text, automatic synchronization, a library of rule templates, modular `rules/` folders, project rules, Markdown preview, deleting a rules file, and in-app restore.

## Default files

| ID | Default file | Basis |
|---|---|---|
| `codex` | `<codex root>/AGENTS.md` | Official documentation |
| `claude` | `<claude root>/CLAUDE.md` | Official documentation |
| `open_code` | `<OpenCode root>/AGENTS.md` | Official documentation |
| `antigravity` | `~/.gemini/GEMINI.md` | Official documentation; its IDE section lists this path |
| `grok` | `<grok root>/AGENTS.md` | Documentation installed with the CLI |
| `cursor` (Grok Build desktop) | Same file as `grok` | Inferred, see below |
| Custom | None until the user informs it | |

The Grok Build desktop documentation mentions only User Rules set in **Customize → Rules**, with no file. On the user's machine, however, the desktop app runs its agent host from the runtime in `~/.grok`, and that runtime contains the `AGENTS.md` and `.grok/rules` names. This suggests, but does not prove, that both read the same file. The user confirms it in the native test. If it is wrong, `cursor` gets no default and behaves like an unconfigured harness.

## Behavior

### Rules view

- A **Rules** button beside **Overview** switches the workspace to the rules of the active harness. Rules and Overview are never shown together.
- The view shows the file path, its state (missing, empty, or present), warnings, and a plain multiline text field. Native copy and paste work in it.
- Actions: **Save**, **Copy to…**, **Reload**, and **Rules file…**.
- Unsaved text is kept in memory per harness while the app is open, and marked "Unsaved". Reload discards it after confirmation. Closing the app discards it without a prompt; this is a known limit.
- A harness without a rules file path shows an explanation and the **Rules file…** action instead of the editor.

### Rules file…

A dialog asks for a folder, by picker or literal path, and a file name, `AGENTS.md` by default. For a built-in it also offers the default path again. The folder must exist; the file may be missing. Saving a path never creates or changes the rules file.

### Copy to…

- The dialog lists every visible harness that has a path, including the current one, with checkboxes and **Select all**. Nothing starts selected.
- Each row shows the path and what will happen: create, replace, or already identical.
- Harnesses that share a file are shown as one row naming all of them.
- Harnesses without a path are listed as left out.
- The content copied is the text in the editor, saved or not. The dialog says so when there are unsaved changes.
- Confirming replaces each selected file entirely. One failure does not stop the others, and each file gets its own result.

### Warnings

Shown in the view and beside the row in the copy dialog, without blocking:
- Codex: a nonempty `AGENTS.override.md` in the same folder replaces this file.
- Antigravity: `~/.gemini/AGENTS.md`, when present, is loaded too; text above 24,000 bytes is truncated.
- Grok Build CLI: when Claude Code's rules file exists, the CLI loads it too by default, so equal rules are read twice.
- OpenCode: while its own file is missing, it reads Claude Code's; creating the file ends that.

## Design

### Settings

`Settings` gains `rules_files: BTreeMap<Harness, PathBuf>`, empty by default and holding only user-informed paths. Existing files load unchanged. An older app version ignores the field and drops it on its next save, which loses only these paths.

`validate_registry` rejects keys of unknown harnesses. New or changed paths must be absolute, have an existing parent folder, and not be a directory. Removing a custom harness also removes its entry, never the file. A change here does not invalidate skill plans.

### Backend

A new `src-tauri/src/rules.rs` holds the logic, testable without Tauri. Two narrow commands use it:

- `load_rules()` returns, for each visible harness: ID, configured path, resolved path, content, revision, warnings, and error.
- `save_rules(content, targets)` takes a harness, resolved path, and revision per target and returns one result per file. Saving in the editor is this command with one target.

The webview never supplies a path to write: the backend derives it from settings and only compares the one the user confirmed.

Reading:
- The revision is a hash of the file bytes, or a distinct value for a missing file.
- Files that are not UTF-8, are above 1 MiB, or are not regular files report an error and cannot be edited or replaced.
- A leading byte order mark is removed from the text shown.

Writing, for each distinct resolved file, under `operations::acquire()`:
1. Resolve the path again and refuse if it or the revision differs from what the user confirmed.
2. Skip the file if its text is identical, ignoring line endings and the byte order mark.
3. Write and sync a temporary file in the same folder, keeping CRLF when the current file uses it and, on Linux, its permission bits.
4. Check the revision again, then recycle the current file, unless it is empty.
5. Move the temporary file into place, only if nothing appeared there meanwhile.

### Frontend

`RulesView.svelte` and `RulesDialogs.svelte` hold the view and its two dialogs, using existing dialog, notice, and button styles. `App.svelte` keeps state and IPC, and `api.ts` gains the typed commands.

## Platforms

The feature must work on Windows x64, Ubuntu 22.04 x64, and the user's Omarchy machine. Omarchy keeps its current status: tested by the user, not claimed as supported.

- Paths: defaults come from the existing root resolution, so OpenCode follows `XDG_CONFIG_HOME` on Linux. An app started from a desktop menu may not see variables set only in a shell; **Rules file…** covers that case.
- Links: dotfile managers, common on Omarchy, link these files into a repository. The link stays and the file in the repository is replaced, which the resolved path makes visible before saving.
- Trash: Windows uses the existing `IFileOperation` path and Linux the `trash` crate. Where no trash is available, the save is refused and the file stays untouched.
- Shared files are detected by resolved path, so letter case matters on Linux and not on Windows.
- Folder picker: the desktop portal on Linux, with literal path entry always available.
- Layout: no minimum window size on Linux; the view and dialogs must scroll instead of clipping when tiled.
- No new system library or package is needed, so Omarchy copies can receive this through the in-app update.

## Failure and edge cases

- File changed outside the app: the save is refused, the unsaved text stays, and the message points to Reload.
- Symbolic link: the link stays and its target is replaced. The view shows the resolved path. A broken link is an error.
- Recycling fails: the file is untouched and the temporary file is removed.
- Placement fails after recycling: keep the temporary file and report its path and that the original is in the system trash.
- Parent folder missing: report it; never create configuration folders.
- Saving empty text is allowed and leaves an empty file.

## Alternatives rejected

- Appending to the destination: repeated copies would duplicate text. The user chose full replacement on December 30, 2026.
- Links to one shared file: automatic, but Windows symbolic links need extra rights and it hides that an edit affects every harness.
- A central rules file in the skill library: adds a second concept; Copy to… already covers applying one text to all.

## Acceptance and validation

1. Defaults honor the environment overrides, and old settings files load unchanged.
2. Editing and saving changes only the chosen file, and the previous version is in the system trash.
3. Copy to all creates missing files, replaces different ones, skips identical ones, and writes a shared file once.
4. External changes, invalid text, broken links, and recycling failures never lose content.
5. A custom harness works after the user informs its folder and file name.
6. The view is usable at 920x620 and at half a screen, by keyboard, in both themes.

Automated Rust tests cover 1 to 5 with disposable folders and an injected recycler. CI runs them on Windows and Ubuntu, including link and permission cases on Linux. A mocked browser covers the view. The user validates native saving, linked files, and recycling on Windows and Omarchy, on Ubuntu 22.04 when they have access to it again, and whether Grok Build desktop reads `~/.grok/AGENTS.md`. Evidence is reported separately, and automated tests never touch real rules files.
