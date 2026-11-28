# Security policy

## What this program does

- It reads one registry value: `HKLM\SOFTWARE\WOW6432Node\Rockstar Games\GTAV Enhanced\InstallFolder`.
- It lists the names of running processes.
- It starts `PlayGTAV.exe`.
- It appends to a log file at `%TEMP%\gtav_tracker.log`.

It has no network access, does not write to the registry, does not inject into processes and does not require admin rights.

The optional script `tools/fix_rockstar_registry.ps1` does write to the registry, and only to the Rockstar Games Launcher keys. It asks for administrator rights and backs every key up first.

## Official binaries

Use binaries only from this repository's **Releases** page. Each one is built by GitHub Actions and comes with a SHA-256 checksum and a signed build-provenance attestation. The README explains how to verify them.

## Reporting a vulnerability

Please use **Security → Report a vulnerability** on GitHub (private advisory). Do not open a public issue.
