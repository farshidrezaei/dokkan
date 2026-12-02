# Development & Windows Build Workflow

## 1. Host & Target Environments

- **Development Host**: Linux (Arch Linux, Node `v24`, `pnpm`, Rust/Cargo).
- **Primary Target**: Windows 10/11 desktop (`x86_64-pc-windows-msvc` installer `.exe` / `.msi`), plus Linux desktop builds.

---

## 2. Local Linux Setup

Ensure Tauri v2 Linux system dependencies (`webkit2gtk-4.1`, `gtk3`, `librsvg`, `openssl`) are present on the host, then run:

```bash
pnpm install
pnpm run validate:i18n
pnpm run tauri:dev
```

---

## 3. Production Build for Windows

Because Windows WebView2 and MSVC/NSIS toolchains run natively on Windows runners, production Windows installers (`.exe` NSIS & `.msi`) are built cleanly via GitHub Actions (`.github/workflows/release.yml`) on `windows-latest` alongside Linux CI checks on `ubuntu-latest`.

For local frontend static bundle verification (used by Tauri):

```bash
pnpm run generate
```

This outputs static assets to `.output/public` (configured as `frontendDist` in `src-tauri/tauri.conf.json`).
