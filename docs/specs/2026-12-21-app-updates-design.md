# Application updates from GitHub releases

Status: On December 21, 2026 the user chose confirmation before installing, delegated the signing and Windows/Ubuntu choices, and authorized implementation, commit and push. Creating the signing key, storing secrets, running Packages and publishing a release remain separate user actions. On December 24, 2026 the user approved self-update for Linux copies in the home folder.

## Goal and boundaries

Tell the user when a newer release exists and install it only after an explicit confirmation. Silent installation, delta updates, beta channels, Windows Authenticode signing, new platforms and automatic release publication are excluded.

## Behavior

- At startup the app asks GitHub for the latest release, unless the user turned that off. A footer control checks on demand. A failed automatic check stays silent; a failed manual check shows its reason.
- When a newer version exists, a notice offers **Review update**. The dialog shows both versions, the release notes as plain text and what will happen. Nothing is downloaded before **Download and install**.
- The confirmed version is the installed version: the backend keeps the update it announced and refuses a different one.
- The download holds the same guard as skill operations, so neither can start during the other. The download progress is shown and has a ten-minute limit; the check has a fifteen-second limit.
- The `check_updates` setting defaults to true and is stored with the other settings.
- Only installed packages can update themselves. Development and unbundled builds, and builds without a public key, report why and make no request.

## Platforms

- Windows: the NSIS installer runs with a progress bar, closes the app and reopens it.
- Ubuntu: the verified `.deb` is installed by `apt-get` through `pkexec`, so only the system dialog asks for the administrator password; the app then restarts. The updater plugin's own Debian path is not used, because after a cancelled system dialog it asks for the password itself.
- Linux copy in the home folder, such as `~/.local/bin`: `apt-get` does not manage this copy, so the app replaces the program itself, without a password. This applies when the running program has the Debian bundle type and its resolved path is inside the home folder; a copy under `/usr` always uses the Ubuntu path.
  - The same verified `.deb` is unpacked with `bsdtar`, which must be installed. The new program is staged beside the current one and swapped by rename, then the app restarts from the original path.
  - The replaced program is kept beside it as `<name>.previous`. Any failure before the swap leaves the current program untouched and shows the reason.
  - Only the program is replaced, not the icon or menu entry, and dependencies are not checked. This does not make other distributions supported.

## Trust

- Use the official `tauri-plugin-updater` from narrow Rust commands. The webview gets no updater permission and no network access.
- Packages are signed with a Tauri updater key. The app embeds the public key and rejects a package whose signature or signed version does not match (`requireSignedVersion`). Older releases are never offered.
- The private key and its password belong to the user: one offline backup, plus the repository secrets `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`. Losing the key means that installed copies can no longer update themselves.
- `latest.json` is not signed. It can only point to a package that passes the checks above. Its notes are displayed as text.
- The check sends GitHub an ordinary web request, with no skill, path or settings data.

## Packaging

The manual Packages workflow keeps read-only repository access. It signs each final package, after the Ubuntu repack, and a last job verifies both signatures against the embedded public key and prepares one `release` artifact: packages with their published names, `latest.json`, `SHA256SUMS.txt` and `SOURCE_COMMIT.txt`. While no public key is configured, signing and that job are skipped. If a key is configured and a secret is missing, the workflow fails.

The release must be published as the latest one, not as a prerelease, with every file of the `release` artifact.

## Activation

1. The user creates the key pair and stores the two secrets.
2. The public key goes into `plugins.updater.pubkey` in `src-tauri/tauri.conf.json`.
3. The next release contains the updater. Version 0.3.0 has none, so this release is installed by hand; later releases can be installed from the app.

## Validation

Automated tests cover eligibility, progress, and check/download/verification against a local server with a disposable key, including tampered packages and a wrong signed version. Tests in disposable folders cover the choice of Linux path, the swap, and failures that keep the current program. The interface is checked in a mocked browser. Real installation on Windows and Ubuntu needs two signed releases and user acceptance.
