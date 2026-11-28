<div align="center">

# HydraGTAV Wrapper

**Accurate playtime tracking for GTA V Enhanced in [Hydra Launcher](https://hydralauncher.gg/).**

[![CI](https://github.com/LenoreSlate/HydraGTAV_wrapper/actions/workflows/ci.yml/badge.svg)](https://github.com/LenoreSlate/HydraGTAV_wrapper/actions/workflows/ci.yml)
[![Latest release](https://img.shields.io/github/v/release/LenoreSlate/HydraGTAV_wrapper)](https://github.com/LenoreSlate/HydraGTAV_wrapper/releases/latest)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078D6)](#requirements)
[![Rust](https://img.shields.io/badge/built%20with-Rust-DEA584)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/license-MIT-green)](LICENSE)

</div>

---

## Overview

When you launch GTA V Enhanced from Hydra, Hydra tracks `PlayGTAV.exe`. That executable only starts the **Rockstar Games Launcher**, which then starts the actual game (`GTA5_Enhanced.exe`). Hydra loses track of the session at that handoff, so the time you spend in game is not recorded.

**HydraGTAV Wrapper** is a small, invisible executable that you set as the game's executable in Hydra. It starts the game through the official Rockstar launcher and keeps running for exactly as long as your session lasts, so Hydra records the full playtime.

## Features

- **Zero configuration.** The game folder is detected automatically from the Rockstar installer's registry entry.
- **Official launch path.** Login, updates, cloud saves and BattlEye are all handled by the Rockstar Games Launcher.
- **Invisible.** There is no console window and nothing to click.
- **Resilient.** It waits up to 20 minutes for login and updates, and ignores the short gap between the launcher, BattlEye and the game.
- **Clean exit.** It stops 18 seconds after the game closes, which ends the session in Hydra.
- **Lightweight.** The exe is about 280 KB, CPU use is negligible, and the only dependency is [`sysinfo`](https://crates.io/crates/sysinfo).
- **Verifiable builds.** Releases are built by GitHub Actions and ship with a SHA-256 checksum and a signed build-provenance attestation.

## How it works

```mermaid
flowchart LR
    H[Hydra Launcher] --> W[gtav_tracker.exe]
    W -->|starts| P[PlayGTAV.exe]
    P --> R[Rockstar Games Launcher]
    R --> G[GTA5_Enhanced.exe]
    W -.->|monitors| R
    W -.->|monitors| G
```

| Phase | The wrapper stays alive while… | It exits when… |
|---|---|---|
| **Launcher** | the Rockstar Games Launcher is running (login, updates) | the launcher has been closed for 30 s, or the game has not started within 20 min |
| **Game** | `GTA5_Enhanced.exe` or `GTA5_Enhanced_BE.exe` is running | the game has been gone for 18 s |

If the game is already running when the wrapper starts, the wrapper does not launch it again and only monitors it.

## Requirements

- Windows 10 or 11 (64-bit)
- GTA V Enhanced installed through the **Rockstar Games Launcher**
- [Hydra Launcher](https://hydralauncher.gg/)

## Installation

1. Download `gtav_tracker.exe` from the [latest release](https://github.com/LenoreSlate/HydraGTAV_wrapper/releases/latest).
2. *(Recommended)* [Verify the download](#verifying-a-release).
3. Save it in a permanent location, for example `C:\Tools\gtav_tracker.exe`.
4. In Hydra, open **GTA V** → **Settings** → **Executable**, and select `gtav_tracker.exe`.
5. Click **Play**.

> [!NOTE]
> Windows SmartScreen may warn about an unrecognized app because the binary is not code-signed. Click **More info → Run anyway**, or [build it yourself](#building-from-source).

## Configuration

Most setups need no configuration. The wrapper looks for `PlayGTAV.exe` in this order and uses the first one it finds:

| Priority | Source | When to use it |
|---|---|---|
| 1 | **Launch argument** in Hydra: the game folder or the full path to `PlayGTAV.exe` | Detection fails, or you have several installs |
| 2 | **The wrapper's own folder** | You placed `gtav_tracker.exe` next to `PlayGTAV.exe` |
| 3 | **Registry**: `HKLM\SOFTWARE\WOW6432Node\Rockstar Games\GTAV Enhanced\InstallFolder` | Default; written by the Rockstar installer |

Example launch argument:

```text
"D:\Games\Grand Theft Auto V Enhanced"
```

If no `PlayGTAV.exe` is found, an error dialog explains what to do.

## Troubleshooting

| Symptom | Cause | Fix |
|---|---|---|
| Dialog: *PlayGTAV.exe not found* | The game folder could not be detected | Pass the game folder as a launch argument (see [Configuration](#configuration)) |
| Rockstar error: *Unable to find the Rockstar Games Launcher* | The launcher folder was moved or renamed, and the registry still points to the old location | Run [`fix_rockstar_registry.ps1`](#repairing-a-moved-rockstar-games-launcher) |
| Playtime is not recorded | — | Check `%TEMP%\gtav_tracker.log` and [open an issue](https://github.com/LenoreSlate/HydraGTAV_wrapper/issues) with its contents |

### Repairing a moved Rockstar Games Launcher

[`tools/fix_rockstar_registry.ps1`](tools/fix_rockstar_registry.ps1) updates the Rockstar Games Launcher registry entries (install folder, uninstall entry and `rockstar://` protocol) so that they point to the folder that actually contains `Launcher.exe`.

```powershell
# Preview the changes without modifying anything
.\fix_rockstar_registry.ps1 -LauncherFolder "D:\Games\Rockstar Games Launcher" -WhatIf

# Apply the changes (asks for administrator rights)
.\fix_rockstar_registry.ps1 -LauncherFolder "D:\Games\Rockstar Games Launcher"
```

Before it changes anything, the script exports a `backup_rockstar_*.reg` file for every key it touches. To restore a key, double-click its backup.

## Verifying a release

Every release binary is built from this repository's source code by the [release workflow](.github/workflows/release.yml).

```powershell
# 1. Compare with gtav_tracker.exe.sha256 from the release page
Get-FileHash .\gtav_tracker.exe -Algorithm SHA256

# 2. Verify the signed build provenance (requires GitHub CLI)
gh attestation verify .\gtav_tracker.exe --repo LenoreSlate/HydraGTAV_wrapper
```

## Building from source

You need the [Rust toolchain](https://rustup.rs/) (1.95 or later) on Windows.

```powershell
git clone https://github.com/LenoreSlate/HydraGTAV_wrapper.git
cd HydraGTAV_wrapper
cargo test
cargo build --release
```

The binary is written to `target\release\gtav_tracker.exe`.

## Limitations

- **Launcher time is counted.** Time spent in the Rockstar Games Launcher before the game starts counts as playtime.
- **Steam and Epic editions are untested.** They also start through `PlayGTAV.exe`, so they will likely work if you pass the game folder as a launch argument.
- **GTA V Legacy is not supported.** Legacy (`GTA5.exe`) is a different executable.
- **Another `Launcher.exe` can delay exit.** If an unrelated program named `Launcher.exe` is running and you close the Rockstar launcher without playing, the wrapper may keep running for up to 20 minutes before it gives up.

## Security

The wrapper reads a single registry value, lists process names, starts `PlayGTAV.exe` and writes a log file to `%TEMP%`. It makes no network connections, does not modify the game, and does not need administrator rights. See [SECURITY.md](SECURITY.md) for details and for how to report a vulnerability privately.

## Contributing

Issues and pull requests are welcome. Before you submit, please run:

```powershell
cargo fmt
cargo clippy -- -D warnings
cargo test
```

## License

Released under the [MIT License](LICENSE).

## Disclaimer

This is an unofficial, community project. It is not affiliated with or endorsed by Rockstar Games, Take-Two Interactive or Hydra Launcher. *Grand Theft Auto* is a trademark of Take-Two Interactive Software, Inc.
