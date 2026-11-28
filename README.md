# GTA V Enhanced – Hydra Launcher playtime tracker

A tiny (~270 KB), invisible Windows wrapper that lets [Hydra Launcher](https://hydralauncher.gg/) track your real playtime in **Grand Theft Auto V Enhanced** (Rockstar Games Launcher version).

🇫🇷 [Version française plus bas](#-français)

## The problem

`PlayGTAV.exe` only opens the Rockstar Games Launcher, which then starts `GTA5_Enhanced.exe`. Hydra tracks the exe it launched, so it either stops counting as soon as the game actually starts or never sees the game at all.

## What the wrapper does

1. Finds `PlayGTAV.exe` (see [How the game is found](#how-the-game-is-found)) and starts it. This opens the Rockstar Games Launcher as usual: login, updates and BattlEye are all handled by Rockstar.
2. **Launcher phase:** stays open while the Rockstar launcher is running. This waits for up to 20 minutes for the game to start. If you close the launcher without playing, the wrapper exits after 30 seconds.
3. **Game phase:** stays open while `GTA5_Enhanced.exe` or `GTA5_Enhanced_BE.exe` is running.
4. Exits 18 seconds after the game closes, so Hydra ends the session.

It never touches the game files, never injects anything, and never connects to the network. It only lists process names and starts `PlayGTAV.exe`.

## Installation

1. Download `gtav_tracker.exe` from the [latest release](../../releases/latest).
2. *(Optional but recommended)* Verify the download (see [Verifying a download](#verifying-a-download)).
3. Put it anywhere, for example `C:\Tools\gtav_tracker.exe`.
4. In Hydra, open GTA V → **Settings** (gear) → **Executable** → select `gtav_tracker.exe`.
5. Click **Play**.

### How the game is found

The wrapper looks for `PlayGTAV.exe` in this order and uses the first one it finds:

1. **The launch argument.** In Hydra's launch options, put the path to the game folder or to `PlayGTAV.exe`. Use quotes if the path contains spaces.
2. **The wrapper's own folder.** This works if you put `gtav_tracker.exe` next to `PlayGTAV.exe`.
3. **The registry.** This is the install folder written by the Rockstar installer (`HKLM\SOFTWARE\WOW6432Node\Rockstar Games\GTAV Enhanced`). It covers most setups, so you usually have nothing to configure.

If none of these works, an error dialog tells you what to do.

## Troubleshooting

| Symptom | Fix |
|---|---|
| Error dialog *"PlayGTAV.exe not found"* | Pass the game folder as a launch argument in Hydra. |
| Rockstar error *"Unable to find the Rockstar Games Launcher"* | You moved or renamed the launcher folder and the registry still points to the old one. Run the [`fix_rockstar_registry.ps1`](tools/fix_rockstar_registry.ps1) script (see below). |
| Playtime not counted | Read the log at `%TEMP%\gtav_tracker.log` and [open an issue](../../issues) with it. |

### Fixing a moved Rockstar Games Launcher

Run this in PowerShell. It asks for administrator rights and saves a `.reg` backup of every key before changing it.

```powershell
# Preview the changes:
.\fix_rockstar_registry.ps1 -LauncherFolder "D:\Path\To\Rockstar Games Launcher" -WhatIf
# Apply them:
.\fix_rockstar_registry.ps1 -LauncherFolder "D:\Path\To\Rockstar Games Launcher"
```

To undo the changes, double-click the `backup_rockstar_*.reg` files.

## Verifying a download

Every release is built by GitHub Actions directly from this repository's source code, not on anyone's PC.

```powershell
# 1. Checksum: must match gtav_tracker.exe.sha256 from the release
Get-FileHash .\gtav_tracker.exe -Algorithm SHA256
# 2. Build provenance: proves the exe was built by this repo's workflow (requires GitHub CLI)
gh attestation verify .\gtav_tracker.exe --repo OWNER/REPO
```

Replace `OWNER/REPO` with this repository's name.

Windows SmartScreen may warn you because the exe is not code-signed (signing certificates cost money). Click **More info → Run anyway**, or build the exe yourself.

## Building from source

You need [Rust](https://rustup.rs/) on Windows.

```powershell
cargo test
cargo build --release   # -> target\release\gtav_tracker.exe
```

## Scope and limits

- This targets **GTA V Enhanced** on the Rockstar Games Launcher. The Steam and Epic versions also go through `PlayGTAV.exe`, so they will likely work if you pass the game folder as a launch argument, but they are untested. Legacy GTA V (`GTA5.exe`) is not supported.
- The time you spend in the Rockstar launcher before the game starts is counted as playtime.
- This is an unofficial tool. It is not affiliated with Rockstar Games, Take-Two or Hydra.

## License

[MIT](LICENSE)

---

## 🇫🇷 Français

**But :** permettre à Hydra Launcher de compter ton vrai temps de jeu sur GTA V Enhanced. Sans ce wrapper, Hydra ne suit que `PlayGTAV.exe`, qui se contente d'ouvrir le Rockstar Games Launcher.

**Installation :**
1. Télécharge `gtav_tracker.exe` depuis la [dernière release](../../releases/latest).
2. Dans Hydra, ouvre GTA V → **Paramètres** → **Exécutable**, choisis ce fichier, puis clique sur **Jouer**.

Le dossier du jeu est détecté automatiquement grâce au registre. Si la détection échoue, indique le dossier du jeu en argument de lancement dans Hydra, ou place le wrapper à côté de `PlayGTAV.exe`.

**Erreur « Impossible de trouver le Rockstar Games Launcher » :** le dossier du launcher a été déplacé ou renommé. Lance [`tools/fix_rockstar_registry.ps1`](tools/fix_rockstar_registry.ps1) avec `-LauncherFolder "<dossier contenant Launcher.exe>"`. Le script demande les droits administrateur et sauvegarde le registre avant toute modification.

**Logs :** `%TEMP%\gtav_tracker.log`
