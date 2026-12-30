# ⚡ AI Skill Manager

<img src="src-tauri/icons/128x128.png" alt="AI Skill Manager icon: a folder containing four connected tiles" width="80" />

[![Platform: Windows x64](https://img.shields.io/badge/Platform-Windows%20x64-0078D6?logo=windows&logoColor=white)](https://github.com/Thiagojm/ai-skill-manager-rs)
[![Platform: Ubuntu 22.04 x64](https://img.shields.io/badge/Platform-Ubuntu%2022.04%20x64-E95420?logo=ubuntu&logoColor=white)](docs/ubuntu-native-validation.md)
[![Tauri v2](https://img.shields.io/badge/Tauri-v2-FFC131?logo=tauri&logoColor=white)](https://tauri.app/)
[![Rust](https://img.shields.io/badge/Rust-1.98+-black?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Svelte 5](https://img.shields.io/badge/Svelte-5-FF3E00?logo=svelte&logoColor=white)](https://svelte.dev/)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Latest Release](https://img.shields.io/github/v/release/Thiagojm/ai-skill-manager-rs?label=Release)](https://github.com/Thiagojm/ai-skill-manager-rs/releases)

A desktop application for Windows x64 and Ubuntu 22.04 x64 to discover, compare, install, update, and manage local AI skills across your coding assistants.

Windows and Ubuntu compilation and automated tests pass in GitHub Actions. The [native acceptance checklist](docs/ubuntu-native-validation.md) was completed by hand on Ubuntu 22.04 for an earlier version. Ubuntu 24.04 and other Linux distributions remain unvalidated.

Managing skills across multiple AI tools usually means manual folder copying, guessing which version is installed where, and risking accidental overwrites. **AI Skill Manager** solves this with a centralized, visual dashboard designed for seamless multi-agent skill maintenance.

---

## ✨ Features

- 🎯 **Multi-Agent Central Hub**: Dedicated destinations for **OpenAI Codex**, **Anthropic Claude Code**, **Google Antigravity IDE**, **OpenCode**, **Grok Build** (formerly Cursor), and **Grok Build CLI**, each with independent destination folder configuration.
- 🔍 **Deep Whole-Tree Comparison**: Compares full directory trees — including nested files, helper scripts, configuration assets, empty directories, and hidden resources.
- 🛡️ **Safe & Non-Destructive Operations**:
  - **Verified Staging**: Prepares and validates replacements before changing the installed folder. If placement fails after recycling, the app reports recovery paths.
  - **System Trash Integration**: Uninstalled or replaced folders move to the Windows Recycle Bin or Ubuntu system trash. Recycling failures abort the affected operation without a permanent-delete fallback. Restore manually; the operating system controls retention.
  - **Link Protection**: Safeguards directory junctions and symbolic links without mutating external targets.
- 🔄 **Update Everywhere**: **Update installed…** refreshes outdated skills in every visible harness with one confirmation, without installing anything new. **Git pull** fetches new versions first when the library is in a Git repository.
- ⚡ **Parallel Scanning**: Up to four inventory workers and an in-memory source snapshot reduce repeated work when switching harnesses. Use **Refresh** after changing source files externally.
- 🎨 **Modern & Accessible UI**: Clean dark and light modes with WCAG AA contrast, instant name and description search, adaptive harness navigation, status filters, batch and single-skill actions, and keyboard controls.
- 🗺️ **Cross-Harness Overview**: A read-only matrix shows every skill's status across all visible harnesses, with per-harness counts in the sidebar.
- 📝 **Global Rules**: **Rules** edits the global instructions file of the selected harness. **Copy to…** replaces the rules of selected harnesses, or all of them at once. Previous versions go to the system trash.
- 📂 **Folder Selection**: Native folder pickers or **Enter path…** with validated absolute paths. Custom harness folder paths can also be typed directly.
- 🐧 **Linux File Permissions**: Ordinary file permission bits participate in comparison; copying preserves executable scripts. Directory permissions follow creation/umask; ownership, ACLs, and extended attributes are not managed.

### Application updates

Version 0.4.0 and later can update themselves; install 0.4.0 by hand if you have an older version. The app asks GitHub for the latest release when it starts, and installs nothing until you confirm. Turn the startup check off under **Check for updates** in the footer. The check sends no skills, paths or settings.

---

## 🤖 Supported AI Agents

AI Skill Manager automatically resolves standard skill installation paths for popular coding assistants:

| Agent / Harness | Default Managed Location | Custom Override |
| :--- | :--- | :---: |
| **OpenAI Codex** | `$CODEX_HOME/skills` *(or `~/.codex/skills`)* | ✅ Yes |
| **Anthropic Claude Code** | `$CLAUDE_CONFIG_DIR/skills` *(or `~/.claude/skills`)* | ✅ Yes |
| **Google Antigravity IDE** | `~/.gemini/config/skills` | ✅ Yes |
| **OpenCode** | `~/.config/opencode/skills` *(respects `XDG_CONFIG_HOME`)* | ✅ Yes |
| **Grok Build** desktop *(formerly Cursor)* | `~/.cursor/skills` | ✅ Yes |
| **Grok Build CLI** | `$GROK_HOME/skills` *(or `~/.grok/skills`)* | ✅ Yes |

> [!NOTE]
> Custom destination paths and chosen themes are automatically saved and restored on subsequent launches.

Cursor was renamed Grok Build on November 30, 2026, but the desktop app still uses the `.cursor` folder; the CLI uses `.grok`. Both can also discover skills in other tools' folders, such as `~/.agents/skills`; each tab manages only its configured destination. See the [Grok Build skill directories](https://docs.grok.com/build/agents-window/skills). If you previously added Cursor as a custom harness, you can remove that registration without affecting its skills.

Built-in harnesses appear when their configuration folder or a saved destination exists. To manage another tool, select **Add harness**, enter a name, choose its existing skills folder, then click **Add harness**. The registration is saved locally and remains visible if that folder later becomes unavailable. Select a custom harness and use **More → Choose destination…** to repair its path or **Manage harness** to rename or remove it. Removing a registration only clears its saved name and path; it never deletes the skills folder or its contents.

---

### Global rules

| Agent / Harness | Default rules file |
| :--- | :--- |
| **OpenAI Codex** | `$CODEX_HOME/AGENTS.md` *(or `~/.codex/AGENTS.md`)* |
| **Anthropic Claude Code** | `$CLAUDE_CONFIG_DIR/CLAUDE.md` *(or `~/.claude/CLAUDE.md`)* |
| **Google Antigravity IDE** | `~/.gemini/GEMINI.md` |
| **OpenCode** | `~/.config/opencode/AGENTS.md` *(respects `XDG_CONFIG_HOME`)* |
| **Grok Build CLI** | `$GROK_HOME/AGENTS.md` *(or `~/.grok/AGENTS.md`)* |

Use **Rules file…** to choose another folder and file name. Custom harnesses need this before their rules can be edited. Copying replaces the whole file; it never merges text. If a file changed outside the app since it was read, saving is refused. A linked file keeps its link, and the file it points to is replaced. Unsaved text is discarded when the app closes.

**Grok Build** desktop has no default file: it does not read the CLI's rules. Set its global rules inside that app, in **Customize → Rules**.

---

## 🔄 Understanding Skill Statuses

When scanning your source folder against an agent's destination, each skill is classified with an actionable status:

| Status | Meaning | Available Actions |
| :--- | :--- | :--- |
| 🔵 **Missing** | Present in source, not yet installed in the agent destination. | **Install** |
| 🟢 **Identical** | Complete trees, file contents, and compared permissions match. | **Uninstall** |
| 🟡 **Different** | Exists in both locations, but contents, entry types, or Linux file permissions differ. | **Update** (Clean Replacement), **Uninstall** |
| 🟣 **Installed only** | Exists only in the agent destination (absent from source). | **Uninstall** |

---

## 🚀 Getting Started

### Option 1: Pre-built Windows Installer (Recommended)

1. Download the latest installer (`AI Skill Manager_x.x.x_x64-setup.exe`) from the [Releases](https://github.com/Thiagojm/ai-skill-manager-rs/releases) page.
2. Run the installer and follow the setup wizard.
3. Launch **AI Skill Manager**, choose your skills source folder, and start managing!

### Option 2: Ubuntu 22.04 x64 Package

Download the Ubuntu `.deb` and `SHA256SUMS.txt` from the [latest release](https://github.com/Thiagojm/ai-skill-manager-rs/releases/latest).

Run inside the download directory:

```bash
sha256sum --ignore-missing -c SHA256SUMS.txt
sudo apt install './AI.Skill.Manager_0.6.1_amd64.deb'
```

Launch **AI Skill Manager** from your application menu. APT installs the declared runtime dependencies, including `xdg-utils` and `xdg-desktop-portal`. The release includes both the Windows installer and Ubuntu package.

### Option 3: Omarchy (Arch-based) x64

Version 0.6.1 and later include an installer. Run it in a terminal:

```bash
curl -fsSL https://github.com/Thiagojm/ai-skill-manager-rs/releases/latest/download/install-omarchy.sh | bash
```

To read it first, download `install-omarchy.sh` from the [latest release](https://github.com/Thiagojm/ai-skill-manager-rs/releases/latest) and run it with `bash install-omarchy.sh`.

It checks the Ubuntu package against `SHA256SUMS.txt`, asks for your password to install `webkit2gtk-4.1` with pacman, and puts the program, menu entry and icons in `~/.local`. It marks the library as explicitly installed, so removing orphaned packages keeps it. Later versions arrive through the app's own updates, which replace only the program; run the installer again to repair the menu entry, icons or library. Omarchy is not an officially validated platform.

### Option 4: Running from Source

#### Prerequisites
- **Node.js**: `24.x` or newer (with `npm 12+`)
- **Rust**: `1.98.x` or newer (with Cargo)
- **Operating System**: Windows 10/11 x64 or Ubuntu 22.04 x64
- **Native build prerequisites**: Windows requires Visual Studio C++ Build Tools and WebView2. On Ubuntu, install the packages below before starting development.

#### Quick Start
```powershell
# Clone the repository
git clone https://github.com/Thiagojm/ai-skill-manager-rs.git
cd ai-skill-manager-rs

# Install frontend dependencies
npm.cmd ci

# Start the desktop application in development mode
npm.cmd run tauri dev
```

On Ubuntu, use `npm` instead of `npm.cmd`:

```bash
sudo apt-get update
sudo apt-get install -y libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev xdg-utils libarchive-tools
git clone https://github.com/Thiagojm/ai-skill-manager-rs.git
cd ai-skill-manager-rs
npm ci
npm run tauri dev
```

---

## 📖 Quick Tutorial

Screenshots show the current interface in a browser with demonstration data and example paths; they illustrate the workflow and do not establish native validation.

### 1. Choose your library and destination

Click **Choose folder…** (under **More** once a library is set) and select the parent folder containing your skills. Each immediate subfolder containing a `SKILL.md` is treated as one skill; folders without that file are ignored:

```text
library/
  code-review/
    SKILL.md
    references/
  documentation/
    SKILL.md
```

The app remembers the last successfully selected source. Use the same button whenever you want another library. Choose a harness, then check its destination path; **More → Choose destination…** changes that harness's saved destination. Merely opening a missing destination does not create it.

Use **More → Enter path…** for the library or destination to type an absolute path and press Enter. Paths are literal: `~` and environment variables are not expanded. On Linux the picker is the one your desktop provides through `xdg-desktop-portal`; if none opens, **Enter path…** does the same job. **More → Open folder** opens the active destination in Explorer on Windows or through `xdg-open` on Ubuntu.

![Comparison view with example skills, harness sidebar, source and destination controls, and file differences](docs/screenshots/comparison.png)

### 2. Compare and select skills

Use the harness sidebar in wide windows or the harness selector in smaller windows. Search by name or folder identity; **Ctrl+F** focuses search outside dialogs and other editors. Status buttons show full-scan counts, independent of search. **Select all** selects the visible rows. The bar below the list shows how many skills are selected and how many of those the filters hide; **Clear** clears all selections for the active harness, and **Clear hidden** clears only those outside the current filter. Hidden selections still participate in operation review.

Click a skill name to inspect paths, metadata warnings, links and **Update destination differences**. The labels describe complete replacement with the source, including removal of destination-only entries. This does not preview Uninstall. Difference paths wrap in full; **Copy** copies the literal relative path. **More → Copy path** copies the library or destination folder path, with inline success or failure feedback.

Use the checkbox beside each skill to select it for an action; clicking its name only opens details. Selection is independent per harness. Only eligible actions are enabled: **Missing → Install**, **Different → Update**, and identifiable installed skills → **Uninstall**. Invalid sources and scan errors require reviewing the details; they cannot be installed or updated.

### 3. Install missing skills

Select one or more **Missing** skills and click **Install**. Review the folders and destination, then choose **Confirm install** or **Cancel**. Installation copies the complete folder, including scripts and supporting resources, using a verified staged copy.

![Install confirmation listing the selected skills and destination](docs/screenshots/install.png)

### 4. Update different skills

Select **Different** skills and click **Update**, then review **Confirm update**. Update replaces the complete destination folder with the source. Destination-only files leave with the old folder; this is not a merge. The old folder moves to the system trash before the replacement is placed.

![Update confirmation explaining whole-folder replacement and system trash recovery](docs/screenshots/update.png)

To update every harness at once, click **Update installed…** beside the library path. The app compares all visible harnesses and shows one confirmation listing the outdated skills in each. It never installs a skill that a harness does not already have, and leaves **Installed only** skills alone.

![Update confirmation listing the outdated skills of each harness](docs/screenshots/update-installed.png)

If the library is inside a Git repository, **Git pull** appears beside it. Use it first to fetch new versions. It pulls the whole repository, only fast-forwards, and refuses when that would lose local work. It needs Git installed and uses your existing Git credentials. It does not update any harness by itself.

### 5. Uninstall installed skills

Select installed skills, including **Installed only**, and click **Uninstall**. Verify the destination and names before **Confirm uninstall**. The complete folders move to the system trash. If recycling fails, the affected operation fails without a permanent-delete fallback. Restore manually through the operating system's trash interface when available; the operating system controls retention.

![Uninstall confirmation showing the selected folder and system trash notice](docs/screenshots/uninstall.png)

### 6. Review results and refresh

Each batch shows progress and an individual result for each skill; the summary separately counts successful results, failed results and selections skipped during preparation. Command-level failures remain explicit and unreported items are never counted as successful. Isolated failures do not stop the remaining batch. Review failures and any reported recovery paths before clicking **Done** or **Close and refresh**. The app refreshes after execution. There is no cancellation once execution starts.

Links and junctions appear as warnings. When acknowledgement is required, review their targets and check the acknowledgement box to enable confirmation, or cancel. Copies materialize linked content; recycling preserves external targets.

A source containing links can remain **Different** after Install or Update even when the copied content matches: the destination contains ordinary files and folders, while the source retains links. This entry-type difference is intentional.

Scans show actual counts within source inventory, destination inventory and comparison stages; discovery is indeterminate until its count is known. Harness switches can explicitly report cached source reuse. Use **Refresh** after editing files outside the app to rebuild the source snapshot. If post-operation refresh fails, retained rows are marked outdated and mutations remain disabled until a successful refresh. The theme button in the upper-right corner switches between dark and light; the last choice is saved without restarting the comparison or clearing focus, filters or selections. External harnesses may need their own refresh or restart to pick up changes. OpenCode may also discover Claude/shared skills; each harness manages only its configured destination.

---

## 🛠️ Development & Quality Assurance

### Code Checks & Testing
Run the complete automated quality suite before submitting changes:

```powershell
# Frontend linting and type-checking
npm.cmd run check
npm.cmd run build

# Rust formatting, lints, and automated unit/integration tests
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml
cargo build --manifest-path src-tauri/Cargo.toml
```

On Ubuntu, replace `npm.cmd` with `npm`. Automatic CI runs on Windows 2022 and Ubuntu 22.04 for pull requests and pushes to `main`. The manually dispatched **Packages** workflow runs checks and generates NSIS/`.deb` artifacts with checksums; it does not publish releases.

### Manual Testing with Disposable Paths
For testing filesystem operations safely:
1. Create a temporary source directory and temporary destination folders for each harness.
2. Populate the source directory with sample skill folders containing a valid `SKILL.md`.
3. Verify folder selection, search, status filtering, and theme switching.
4. Test **Install** on a missing skill, **Update** on a modified skill (confirming obsolete files are cleaned up), and **Uninstall** (confirming items move to the system trash). Use the [Ubuntu acceptance checklist](docs/ubuntu-native-validation.md) for permissions, links, restoration, and package removal/settings retention.

---

## 📄 License

This project is licensed under the **MIT License**. See the [LICENSE](LICENSE) file for details.
