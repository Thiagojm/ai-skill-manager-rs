# Agent instructions

Before continuing work or planning a feature, read `docs/CONTEXT.md`. If a fact there disagrees with the code, trust the code, tell the user, and correct the file. If the code violates a decision or constraint, change neither and tell the user.

Before implementation, also read the relevant design in `docs/specs/` and its plan in `docs/plans/`, if any.

## Commands

On Windows, use `npm.cmd` instead of `npm`, and run Cargo in a Visual Studio developer environment if `link.exe` is missing.

```bash
npm ci
npm run check
npm run build
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml
cargo build --manifest-path src-tauri/Cargo.toml
npm run tauri dev
```

Vite requires port 1420. Ubuntu system packages are listed in `README.md`.

## Rules

- Keep the interface and project documents in English; reports follow the user's language.
- Prefer the standard library and the smallest working change. Keep filesystem logic testable without Tauri UI.
- Automated filesystem tests use disposable paths and must never modify real harness installations.
- Report automated, mocked browser, native startup, native interaction, and recycling evidence separately.
- Stop after each planned phase for user validation and explicit authorization. New work requires a defined scope.
- Commit/push, packaging, signing, publishing, and production changes each require explicit authorization.
- Keep the versions in `package.json`, `src-tauri/tauri.conf.json`, and `src-tauri/Cargo.toml` equal; Packages checks them.
- Keep npm and Cargo lockfiles versioned, and generated output and local configuration out of Git.
- Keep `docs/CONTEXT.md` current by rewriting it, not appending history.
