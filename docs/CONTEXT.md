# Project context

## What it is

A Tauri desktop app for Windows x64 and Ubuntu 22.04 x64 that compares, installs, updates, and uninstalls whole local skill folders across AI coding tools ("harnesses"), and edits their global rules files. Version 0.7.0 is the latest published release.

## Map

- `src/App.svelte`: all frontend state, sequence guards, and IPC; `src/components/` holds the views and `src/api.ts` the typed commands.
- `src-tauri/src/lib.rs`: Tauri command wrappers.
- `src-tauri/src/manager.rs`: discovery, whole-tree comparison, source cache, and overview.
- `src-tauri/src/operations.rs`: scan baselines, confirmation tokens, staging, and recycling.
- `src-tauri/src/rules.rs`: reading, checking, and replacing global rules files.
- `src-tauri/src/git.rs`: Git detection and pull for the skill library.
- `src-tauri/src/settings.rs`: harness registry, default paths, and saved settings.
- `src-tauri/src/updates.rs`: application updates; `scripts/prepare-release.mjs` verifies and prepares release files.
- `scripts/install-omarchy.sh`: first installation on Omarchy, published with each release; `scripts/install-omarchy.test.sh` tests it in a disposable home folder.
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
- "Update installed…" covers every visible harness with one confirmation, at the user's request. It never installs a missing skill, plans a shared destination once, and reports what it leaves out.
- "Git pull" shows only when the library is inside a Git work tree and runs only on a click. It is fast-forward only, never discards local work, and never updates a harness by itself.
- On Linux, compare and preserve file permission bits; directory modes, ownership, ACLs, and xattrs are out of scope.

Global rules ([design](specs/2026-12-30-global-rules-design.md)):
- Copying replaces the whole file, at the user's request; never merge or append. The previous version goes to the system trash first.
- The webview sends the path and revision the user saw, only for comparison; Rust takes the path from settings. An outside change always refuses the save, so a draft keeps the revision it started from.
- Never create configuration folders for a rules file. Follow a link and replace its target, because dotfile managers link these files.
- `cursor` (Grok Build desktop) has no default rules file. It ignored the CLI's `~/.grok/AGENTS.md` in a real test (version 3.32.24); its global rules live in the app, in **Customize → Rules**.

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
- Keep the top bar to one row from 480px up: "Choose folder…" is a button only while no library is set, then moves into "More".
- Keep list and details side by side at 920x620 (the Windows minimum) and at half a screen, and text contrast at WCAG AA. Linux has no minimum size, because tiling window managers ignore it and clip the content.
- On Linux, open folders through the desktop portal, not GTK in-process, at the user's request: tiling window managers tile the GTK dialog. Keep literal path entry, the only way in when no portal answers.

Updates and releases ([updates design](specs/2026-12-21-app-updates-design.md)):
- Install an update only after confirmation. Signatures are mandatory and bind the version.
- The user alone holds the private signing key; losing it ends updates for installed copies.
- On Ubuntu, install through `pkexec`, not the updater plugin's path, which can ask for the password itself.
- A Linux copy in the home folder replaces its own program from the same signed `.deb`, unpacked with `bsdtar`, and keeps the old one as `<name>.previous`. Restart through Tauri's cached startup path; `/proc/self/exe` can follow the replaced file.
- On Omarchy, install with a script into `~/.local`, not a pacman package: the app updates itself there without `apt-get`. Self-update replaces only the program, so a release that needs new system libraries, icons or menu entry must tell these users to run the script again.
- The script marks `webkit2gtk-4.1` as explicitly installed; otherwise the orphan cleanup in `omarchy update` removes it and the app cannot start.
- Only copies taken from a `.deb` can update; `--no-bundle` builds have no bundle type and refuse.
- Packages runs manually and never publishes. Publish as the latest release, not a prerelease, with every file from the `release` artifact.
- Do not claim support for Ubuntu 24.04 or other distributions; only 22.04 was validated.

## Where we are

Version 0.7.0 is [published](https://github.com/Thiagojm/ai-skill-manager-rs/releases/tag/v0.7.0); updating an installed copy to it is untested. On December 26, 2026 the user updated their installed Windows copy to 0.6.0 from inside the app; the 0.4.0 to 0.5.0 update also worked. The user also validated the compact layout and the folder picker on Windows, and the layout and the home-folder self-update on their Omarchy (Arch-based) machine, where they run a local copy from `~/.local/bin`; it is not a supported platform.

Version 0.6.0 added "Git pull" and "Update installed…". On December 26, 2026 the user reported that both work in the native Windows app, in a development build.

Version 0.6.1 adds the split-screen layout fix and the Omarchy installer. On December 29, 2026 the user approved the layout in the native app on Omarchy and updated their copy there from 0.6.0 to 0.6.1 from inside the app. The published installer command worked in a disposable home folder with `sudo` and `pacman` faked.

Version 0.7.0 adds global rules editing and copying. CI passed on Windows and Ubuntu 22.04, and the native Windows app passed a scripted run with a disposable home folder, including links and the real Recycle Bin. On December 30, 2026 the user reported that everything worked in the native Windows app with their own files. The native Linux app is untested. State and test steps are in the [plan](plans/2026-12-30-global-rules-plan.md).

## Next

1. The user tests global rules on Omarchy: saving, linked files, trash, and a tiled window.
2. The user tests the Omarchy installer with real `sudo` and `pacman`, and checks the new top bar on Windows.
3. When the user has access to Ubuntu 22.04 again (deferred on December 25, 2026), they test a real update from an older installed version to the latest release, including the password dialog, and the portal folder picker, which replaced GTK.
4. The user tests the portal folder picker on Omarchy.

Pending user tests:
- "Git pull" on a library that needs credentials, and both new features on Linux.
- Grok Build harnesses and the hiding of folders without `SKILL.md`, in the desktop app.
- Windows symbolic links, volumes without a Recycle Bin, and manual restore from Explorer.
- Ubuntu 24.04, when an environment is available.

Deferred: Windows code signing, Debian, ARM, AppImage, project-local skills, remote downloads, skill editing, automatic synchronization, in-app restore, and cancelling a running operation.
