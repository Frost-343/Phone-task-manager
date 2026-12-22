# Contributing to Phone Task Manager

Thank you for your interest in contributing to **Phone Task Manager**! Every bug report, translation tweak, documentation fix, and pull request is welcome.

## Reporting Bugs & Requesting Features

- Use the [Bug Report](.github/ISSUE_TEMPLATE/bug_report.yml) template for crashes, connection problems, or unexpected behavior.
- Use the [Feature Request](.github/ISSUE_TEMPLATE/feature_request.yml) template to suggest improvements.
- Please include your **Windows version**, **Android version**, **phone brand/model**, and **connection mode** when reporting device-specific issues.

## Development Setup

### 1. Desktop App (Windows · Rust)

- Install Rust (`stable-x86_64-pc-windows-gnu`) and MSYS2/MinGW (`windres`).
- Run checks and tests from `version_nativa_rust/`:

```bash
cargo fmt -- --check
cargo check --tests
cargo test
```

- Build the Windows release binary with:

```bat
cd version_nativa_rust
compilar_rust.bat
```

### 2. Android Companion App (`android-companion`)

- Requirements: JDK 11+, Android SDK (`build-tools 35.0.0`, `platforms/android-34`), Cargo/Rust, and optionally the Android NDK if modifying `android-companion/rust/`.
- Build and sign with:

```powershell
cd android-companion
.\build_apk.ps1
```

## Important Repository Rules

1. **Do not move or delete** `version_nativa_csharp/app.ico` or `version_nativa_csharp/runtime_tools.zip` — `version_nativa_rust` embeds them at compile time.
2. **Keep UI strings bilingual (English & Spanish)** in `version_nativa_rust/src/i18n.rs`.
3. **Never commit** compiled binaries (`.exe`, `.apk`), signing keys/keystores, personal paths, or secrets.
4. Keep pull requests focused, formatted with `cargo fmt`, and free of compiler warnings.

## License

By contributing, you agree that your contributions will be licensed under the [Apache License 2.0](LICENSE).
