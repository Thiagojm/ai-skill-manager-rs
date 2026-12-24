# Project context

## What it is

A Tauri desktop app for Windows x64 and Ubuntu 22.04 x64 that compares, installs, updates, and uninstalls whole local skill folders across AI coding tools ("harnesses"). Version 0.3.0 is the latest published release; the source is at 0.4.0.

## Map

- `src/App.svelte`: all frontend state, sequence guards, and IPC; `src/components/` holds the views and `src/api.ts` the typed commands.
- `src-tauri/src/lib.rs`: Tauri command wrappers.
- `src-tauri/src/manager.rs`: discovery, whole-tree comparison, source cache, and overview.
- `src-tauri/src/operations.rs`: scan baselines, confirmation tokens, staging, and recycling.
- `src-tauri/src/settings.rs`: harness registry, default paths, and saved settings.
- `src-tauri/src/updates.rs`: application updates; `scripts/prepare-release.mjs` verifies and prepares release files.
- `docs/specs/`: approved designs. The newest one wins where they conflict.

## Decisions and constraints

Skill operations ([v1 design](specs/2026-10-01-ai-skill-manager-design.md)):
- The folder name identifies a skill (case-insensitive on Windows); metadata names never merge folders.
- Compare complete trees by content, never by timestamp alone, so supporting files count.
- Update replaces the whole folder, including destination-only files; it is not a merge.
- Removed folders go to the system trash, with no permanent-delete fallback, so they stay recoverable.
- On Windows, recycle through `IFileOperation` with the unresolved item path; the `trash` crate can follow a junction to its external target.
- Copies materialize links only after acknowledgement; removal must preserve external targets.
- Revalidate inputs before every mutation, even after a cached scan, and keep operations serialized.
- Reuse the source snapshot only when switching harnesses; always rescan the destination.
- Hidden selections stay in the operation and must be disclosed, never silently dropped.
- The overview is read-only: it never records a baseline or authorizes an operation.
- On Linux, compare and preserve file permission bits; directory modes, ownership, ACLs, and xattrs are out of scope.

Harnesses and discovery:
- Rust owns filesystem access through narrow commands; the webview gets no general filesystem, shell, or updater permission.
- Settings are a local JSON file, with no database or service. Never overwrite malformed settings automatically.
- Show built-ins when their configuration folder or saved destination exists; detection never creates folders.
- `cursor` (`~/.cursor/skills`) is Grok Build and `grok` is Grok Build CLI. Keep both IDs: the rename did not move the folders.
- Never rewrite settings to merge a custom harness that shares a built-in's path; show the shared-destination warning.
- `~/.agents/skills` is not a built-in destination, although other tools read it. Do not claim harness isolation.
- Removing a custom harness clears only its registration, never its files.
- Ignore source folders without `SKILL.md` and top-level `.git`, at the user's request; this supersedes the v1 design. An unreadable `SKILL.md` is still reported as invalid.

Interface:
- Keep Tailwind installed although no utility classes are used; the user chose to retain it.
- Keep list and details side by side at the 920x620 minimum, and text contrast at WCAG AA.
- Keep the native folder picker and literal path entry; do not replace GTK to control its window.

Updates and releases ([updates design](specs/2026-12-21-app-updates-design.md)):
- Install an update only after confirmation. Signatures are mandatory and bind the version.
- The user alone holds the private signing key; losing it ends updates for installed copies.
- On Ubuntu, install through `pkexec`, not the updater plugin's path, which can ask for the password itself.
- Packages runs manually and never publishes. Publish as the latest release, not a prerelease, with every file from the `release` artifact.
- Do not claim support for Ubuntu 24.04 or other distributions; only 22.04 was validated.

## Where we are

All approved plans are complete. Version 0.4.0 is merged, and its signed packages were built from `main` ([Packages run](https://github.com/Thiagojm/ai-skill-manager-rs/actions/runs/50943395716)), but it is not published. The artifacts expire on January 5, 2027.

## Next

1. With the user's authorization, publish 0.4.0 from the `release` artifact using its [notes](releases/v0.4.0.md). If it has expired, run Packages again.
2. After a later signed release, the user accepts a real update on Windows and Ubuntu, including the Ubuntu password dialog.

Pending user tests:
- Grok Build harnesses and the hiding of folders without `SKILL.md`, in the desktop app.
- Windows symbolic links, volumes without a Recycle Bin, and manual restore from Explorer.
- Ubuntu 24.04, when an environment is available.

Deferred: Windows code signing, Debian, ARM, AppImage, project-local skills, remote downloads, skill editing, automatic synchronization, in-app restore, and cancelling a running operation.
