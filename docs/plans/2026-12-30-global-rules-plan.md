# Global rules implementation plan

Implements the [approved design](../specs/2026-12-30-global-rules-design.md).

## Execution state

- Design: approved by the user on December 30, 2026.
- Plan: implementation of the single phase authorized by the user on December 30, 2026.
- Completed: all steps. Formatting, Clippy, Rust tests, type check, build, and the mocked browser passed on Windows. CI passed on Windows and Ubuntu 22.04, including the Linux-only tests.
- Native Windows app: a debug build with a separate identifier and a disposable home folder, driven by a script, passed saving, CRLF, refused outside changes, reload, a custom harness file, copying to all with one refusal, a linked file and folder, and settings after a restart. Previous versions reached the real Recycle Bin with the right text. The folder picker was not used.
- Grok Build CLI: `grok inspect` lists `AGENTS.md` from its home folder as global instructions. Grok Build desktop 3.32.24 ignored that file in both of its windows, in real chats, while following a project `AGENTS.md`; the `cursor` default was removed, as the design allowed.
- Deviations: the two dialogs are separate components, like the existing ones, and the Rules button stays visible at every width because it fits.
- User validation: accepted on Windows on December 30, 2026. Omarchy and Ubuntu 22.04 are pending.
- Release: 0.7.0 authorized by the user and published on December 30, 2026.
- Next action: collect the Omarchy test results.

## Goal and scope

Edit each harness's global rules, copy them to selected or all harnesses, and let the user inform the file. The design's non-goals stay out. Version changes, packaging, and release are not part of this plan.

This is a single phase: editing and copying use the same backend command, so splitting them would not give a separate useful milestone.

Prerequisites: the toolchain in `AGENTS.md`. No new dependency, plugin permission, or system package.

## Steps

### 1. Settings (`src-tauri/src/settings.rs`, `src/api.ts`)

- Add `rules_files: BTreeMap<Harness, PathBuf>` to `Settings`, with an empty default.
- Add `default_rules_file(harness, roots)` following the design's table. `antigravity` uses `~/.gemini`, the parent of its configuration root, and `cursor` has none.
- Add `rules_file(settings, harness)`: the informed path, else the default.
- Reject unknown keys in `validate_registry`. In `save_file`, check that new or changed paths are absolute, have an existing parent folder, and are not a directory. Leave `rules_files` out of `operational_change`.
- Tests: defaults with and without overrides, old settings loading, unknown key, each path rejection, an unchanged path whose folder disappeared, and no operational change.

### 2. Rules logic (new `src-tauri/src/rules.rs`)

- `load(settings, harnesses)` returns one entry per visible harness: ID, path, resolved path, exists, content, revision, warnings, and error. A failure affects only its entry.
- Resolve an existing file by canonicalizing it, and a missing one by canonicalizing its parent. Report a broken link as an error.
- `save(settings, harnesses, content, targets, recycle, place)` groups targets by resolved path, follows the design's write order, and returns one result per file: created, replaced, identical, or failed with a message. `recycle` and `place` are injected, as in `operations.rs`.
- Reject content above 1 MiB, unknown harnesses, and harnesses that are not visible.
- Tests, all in disposable folders: create, replace, identical with other line endings, CRLF kept, byte order mark, empty file, shared file written once, stale revision, changed path, non-UTF-8, oversized, missing parent, recycling failure, placement failure, a file appearing before placement, and one failure among several targets. On Linux: a link kept with its target replaced, a broken link, permission bits, and names differing only by case. On Windows: names differing only by case.
- Tests for each warning in the design.

### 3. Commands (`src-tauri/src/lib.rs`, `src-tauri/src/operations.rs`)

- Register `load_rules` and `save_rules`, using `spawn_blocking`, `operations::acquire()`, and the settings error check like the other commands.
- Make `recycle_to_system` `pub(crate)`, and set the running flag during `save_rules` so the window cannot close in the middle of a write.

### 4. Interface

- `src/api.ts`: types and the two commands.
- `src/components/DestinationBar.svelte`: a **Rules** button beside **Overview**, moving into the "More" menu where the bar has no room.
- New `src/components/RulesView.svelte`: path, state, warnings, labelled text field, and actions.
- New `src/components/RulesDialogs.svelte`: **Copy to…** and **Rules file…**.
- `src/App.svelte`: view state, drafts per harness, IPC, the busy flag in `controlsDisabled`, and `rules_files` cleanup in `removeHarness`. After a save, reload the rules and keep the draft of any file that failed.
- `src/app.css`: only what existing styles do not cover. The text field fills the height, and dialogs scroll.

### 5. Documents

- `README.md`: a short section on global rules.
- `docs/CONTEXT.md`: map, decisions, current state, and pending user tests.

## Verification

Run every check, starting independent ones at the same time:

1. `npm run check` and `npm run build`.
2. `cargo fmt -- --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test`, with the manifest path from `AGENTS.md`.
3. Mocked browser, in both themes, at 1180x780, 920x620, 640x620, and 480 wide: edit and save, unsaved text kept across harnesses, Reload confirmation, Copy to all with mixed results, shared row, unconfigured harness, refused save, long paths, keyboard use, and no clipped content or console errors.
4. CI on Windows and Ubuntu 22.04 after the push. Linux-only tests cannot run on the Windows machine, so they count as passed only then.

## User testing

Back up any rules file you care about first.

1. On Windows, open **Rules** for Codex, write a line, and save. Check the file.
2. Change it again and save. Check that the previous version is in the Recycle Bin.
3. Use **Copy to…** with **Select all**, and check every listed file.
4. Edit one file in another program, then save in the app. The save must be refused.
5. In a custom harness, use **Rules file…** to inform a folder, and save.
6. Done on December 30, 2026: Grok Build desktop does not read the Grok Build CLI rules.
7. Repeat steps 1 to 3 on Omarchy, including a linked file and a tiled window. Repeat on Ubuntu 22.04 when available.

The phase is complete when the automated checks pass and the user accepts the Windows and Omarchy results. Ubuntu native testing may stay pending.

## Risks

- Real rules files are at stake: automated tests never resolve real configuration roots, and every replacement is recycled first.
- Between the last check and the rename another program could create the file. The window is tiny and matches how skill updates work today.

## Decision authority

The design's behavior is settled. Component details, wording, and test names are routine choices. New dependencies, other stored data, other files written, or a changed safety rule need renewed approval.
