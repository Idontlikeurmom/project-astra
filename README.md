<p align="center">
  <img src="packaging/icons/discord-phoenix.png" width="128" height="128" alt="Project Astra icon">
</p>

<h1 align="center">Project Astra</h1>

<p align="center">
  A native Discord desktop client written in Rust and rendered on the GPU with <a href="https://gpui.rs">GPUI</a>.<br>
  No Electron, no Chromium, no JavaScript runtime.
</p>

<p align="center">
  <img src="https://img.shields.io/badge/status-beta-orange" alt="Status: beta">
  <img src="https://img.shields.io/badge/license-Apache--2.0%20OR%20MIT-blue" alt="License: Apache-2.0 OR MIT">
  <img src="https://img.shields.io/badge/platform-Windows%20%7C%20Linux%20%7C%20macOS-4c7bd9" alt="Platforms">
</p>

> [!WARNING]
> **Project Astra is not affiliated with, endorsed by, or sponsored by Discord Inc.**
> "Discord" and the Discord logo are trademarks of Discord Inc. This is an independent, unofficial project.
> Third-party clients are not permitted by Discord's Terms of Service, and using one can lead to your
> account being limited or terminated. Use this software at your own risk.

## Progress

Project Astra is in active beta. Progress is tracked against real Discord client behavior (not just "code exists").

- Source of truth: [`docs/PROGRESS.md`](docs/PROGRESS.md)
- Parity notes/checklists: [`docs/parity/`](docs/parity) and [`docs/TODO_1TO1.md`](docs/TODO_1TO1.md)

<!-- real-progress snapshot from docs/PROGRESS.md (2026-12-08): 79.9% (71.5-89.3), 122 features: 59 verified, 59 present/unverified, 1 broken, 3 missing -->

| Measure | Value |
|---|---|
| Weighted real score | **79.9%** (range 71.5%–89.3%) |
| Feature coverage | 119 / 122 features present in code (1 broken, 3 missing) |
| Verified for real | 59 / 122 features |
| Critical flows | 23 / 26 proven, 2 broken, 1 not yet proven |

<p align="center">
  <a href="docs/PROGRESS.md">
    <picture>
      <source media="(prefers-color-scheme: light)" srcset="docs/progress/treemap-light.svg">
      <img src="docs/progress/treemap.svg" alt="Project Astra progress map" width="900">
    </picture>
  </a>
</p>

Dark green = verified in the real client. Pale green = coded but not verified. Orange = partial. Red = broken. Grey = missing.

## What is in the app

These areas exist in the current codebase (some verified, some still partial/unverified):

- Login (email/password, 2FA/QR/token flows), gateway session, reconnect/resume
- Servers/channels/folders, DMs/group DMs, navigation, quick switcher
- Messages, markdown/embeds/attachments/replies/reactions/pins/search
- Composer, uploads, voice messages, polls, scheduled messages
- Threads/forums, member list, profiles, roles/permissions UI surfaces
- Voice/video/screen share (real transport; some flows still under verification)
- Settings, notifications, themes/zoom/languages, desktop integration

Known gaps / still being finished (see `docs/PROGRESS.md` for the exact status):
- Voice channel switching and long-session stability still need real verification/fixes
- Some presence/voice/media behaviors are coded but not fully verified on real accounts
- A few features remain missing or partial (for example full activities runtime, some parity polish/items)

## Build (Windows)

Requirements:
- Rust stable toolchain (`rustup`)
- Visual Studio C++ build tools (MSVC)
- NASM (for BoringSSL build)
- `libclang` available for bindgen (`LIBCLANG_PATH`)

```powershell
$env:Path = "C:\Program Files\NASM;$env:Path"
$env:LIBCLANG_PATH = "C:\Program Files\LLVM\bin"   # adjust for your machine

cargo build --release -p phoenix-app --bin project-astra
```

The built executable will be at:

```text
target\release\project-astra.exe
```

## Run (dev)

```powershell
cargo run -p phoenix-app --bin project-astra
```

## License

Licensed under either of [Apache License 2.0](LICENSE-APACHE) or [MIT License](LICENSE-MIT), at your option.
