# Development & Windows Build Workflow

## 1. Host & Target Environments

- **Development Host**: Linux (Arch Linux, Node `v24`, `pnpm`, Rust/Cargo).
- **Release Targets**: Windows 10/11 (`x86_64-pc-windows-msvc` `.exe` NSIS & `.msi`), macOS 11.0+ (`universal-apple-darwin` `.dmg` for Apple Silicon & Intel), and Linux desktop builds.

---

## 2. Local Linux Setup

Ensure Tauri v2 Linux system dependencies (`webkit2gtk-4.1`, `gtk3`, `librsvg`, `openssl`) are present on the host, then run:

```bash
pnpm install
pnpm run validate:i18n
pnpm run tauri:dev
```

---

## 3. Production Builds (Windows, macOS & Linux)

CI/CD in [`.github/workflows/release.yml`](../.github/workflows/release.yml) verifies Linux checks (`validate:i18n`, `validate:architecture`, `typecheck`, `test:unit`, `cargo clippy`, `cargo test`) and builds:

- **Windows** (`windows-latest`): NSIS `.exe` and WiX `.msi` installers
- **macOS** (`macos-latest`): Universal `.dmg` and `.app.tar.gz` (`aarch64-apple-darwin` + `x86_64-apple-darwin`)

Tagging a release (`git tag v1.0.0 && git push origin v1.0.0`) automatically publishes both Windows and macOS installers to GitHub Releases.

For local frontend static bundle verification (used by Tauri):

```bash
pnpm run generate
```

This outputs static assets to `.output/public` (configured as `frontendDist` in `src-tauri/tauri.conf.json`).

---

## 4. In-Place Installer Upgrades (Windows & Linux)

- **Windows NSIS (`.exe`) & MSI (`.msi`)**: `src-tauri/tauri.conf.json` configures `bundle.windows.nsis.installMode = "currentUser"` and a permanent `bundle.windows.wix.upgradeCode` (`9b4f8c2a-6e31-4d7a-9c52-1f8e7d6c5b4a`) alongside the stable `identifier` (`ir.dokkan.desktop`). When releasing a new version, bump `version` in `package.json`, `src-tauri/Cargo.toml`, and `src-tauri/tauri.conf.json` (never change `identifier` or `upgradeCode`), and the new installer will automatically upgrade the previously installed version in-place.
- **Database Preservation**: The SQLite database lives in the OS app data directory (`app_data_dir()`), outside the installation folder, and `apply_initial_schema_and_migrations` runs automatically on startup so user data is preserved across upgrades.
