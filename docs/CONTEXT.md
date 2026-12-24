# Project context

## What it is

A Tauri desktop app for Windows x64 and Ubuntu 22.04 x64 that compares, installs, updates, and uninstalls whole local skill folders across AI coding tools ("harnesses"). Version 0.4.0 is the latest published release.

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
- The Grok Build desktop app also creates `~/.grok` for its own data, so the CLI tab can appear without the CLI installed.
- A built-in destination that does not exist yet is a normal first-use state, shown as information, not an error.
- Never rewrite settings to merge a custom harness that shares a built-in's path; show the shared-destination warning.
- `~/.agents/skills` is not a built-in destination, although other tools read it. Do not claim harness isolation.
- Removing a custom harness clears only its registration, never its files.
- Ignore source folders without `SKILL.md` and top-level `.git`, at the user's request; this supersedes the v1 design. An unreadable `SKILL.md` is still reported as invalid.

Interface:
- Keep Tailwind installed although no utility classes are used; the user chose to retain it.
- The skill list is the app's main function: keep one line per skill and spend vertical space on the list before anything else.
- Keep list and details side by side at 920x620 (the Windows minimum) and at half a screen, and text contrast at WCAG AA. Linux has no minimum size, because tiling window managers ignore it and clip the content.
- On Linux, open folders through the desktop portal, not GTK in-process, at the user's request: tiling window managers tile the GTK dialog. Keep literal path entry, the only way in when no portal answers.

Updates and releases ([updates design](specs/2026-12-21-app-updates-design.md)):
- Install an update only after confirmation. Signatures are mandatory and bind the version.
- The user alone holds the private signing key; losing it ends updates for installed copies.
- On Ubuntu, install through `pkexec`, not the updater plugin's path, which can ask for the password itself.
- A Linux copy in the home folder replaces its own program from the same signed `.deb`, unpacked with `bsdtar`, and keeps the old one as `<name>.previous`. Restart through Tauri's cached startup path; `/proc/self/exe` can follow the replaced file.
- Only copies taken from a `.deb` can update; `--no-bundle` builds have no bundle type and refuse.
- Packages runs manually and never publishes. Publish as the latest release, not a prerelease, with every file from the `release` artifact.
- Do not claim support for Ubuntu 24.04 or other distributions; only 22.04 was validated.

## Where we are

Version 0.4.0 is [published](https://github.com/Thiagojm/ai-skill-manager-rs/releases/tag/v0.4.0). The approved skill-list layout, resizable Linux window, and portal folder picker are implemented on branch `skill-list-layout`, still at version 0.4.0, and await the user's test. The user runs a local build on Omarchy (Arch-based) from `~/.local`; this is not a supported platform. Self-update for such home-folder copies is implemented on the same branch and awaits the user's test.

## Next

1. The user tests self-update on Omarchy, from a 0.3.9 test copy to the published 0.4.0, and the new layout and picker on Omarchy and Windows; then they decide on merging to `main` and releasing.
2. Before that release, repeat the picker check on Ubuntu 22.04, because the portal replaced GTK there.
3. After a later signed release, the user accepts a real update on Windows and Ubuntu, including the Ubuntu password dialog.

Pending user tests:
- Grok Build harnesses and the hiding of folders without `SKILL.md`, in the desktop app.
- Windows symbolic links, volumes without a Recycle Bin, and manual restore from Explorer.
- Ubuntu 24.04, when an environment is available.

Deferred: Windows code signing, Debian, ARM, AppImage, project-local skills, remote downloads, skill editing, automatic synchronization, in-app restore, and cancelling a running operation.
