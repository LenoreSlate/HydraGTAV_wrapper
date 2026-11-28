<#
.SYNOPSIS
  Repoints the Rockstar Games Launcher registry entries to the folder where Launcher.exe really is.
  Fixes "Unable to find the Rockstar Games Launcher" after the launcher folder was moved or renamed.

.EXAMPLE
  .\fix_rockstar_registry.ps1 -LauncherFolder "E:\Games\Rockstar Games Launcher"

.NOTES
  Requires administrator rights (asks for elevation). A .reg backup of every touched key is written
  next to this script before any change; double-click a backup to restore it.
#>
param(
  [Parameter(Mandatory)] [string] $LauncherFolder,
  [switch] $WhatIf
)
$ErrorActionPreference = 'Stop'
$LauncherFolder = (Resolve-Path $LauncherFolder).Path.TrimEnd('\')
if (-not (Test-Path (Join-Path $LauncherFolder 'Launcher.exe'))) {
  throw "Launcher.exe not found in '$LauncherFolder'."
}

$isAdmin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole('Administrators')
if (-not $isAdmin -and -not $WhatIf) {
  $shell = (Get-Process -Id $PID).Path
  Start-Process $shell -Verb RunAs -Wait -ArgumentList '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', "`"$PSCommandPath`"", '-LauncherFolder', "`"$LauncherFolder`""
  return
}

$mainKey = 'HKLM:\SOFTWARE\WOW6432Node\Rockstar Games\Launcher'
$oldFolder = (Get-ItemProperty $mainKey -ErrorAction Stop).InstallFolder.TrimEnd('\')
if ($oldFolder -ieq $LauncherFolder) { Write-Host 'Registry already points to this folder. Nothing to do.'; return }

$keys = @(Get-Item $mainKey)
$keys += Get-ChildItem 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall', 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall' |
  Where-Object { (Get-ItemProperty $_.PSPath).DisplayName -eq 'Rockstar Games Launcher' }
$proto = 'Registry::HKEY_CLASSES_ROOT\rockstar'
if (Test-Path $proto) { $keys += Get-Item $proto; $keys += Get-ChildItem $proto -Recurse }

# Match the old folder only as a whole path segment (followed by '\', '"' or end of string).
$pattern = [regex]::Escape($oldFolder) + '(?=\\|"|$)'
$stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
$i = 0
foreach ($k in $keys) {
  $i++
  if (-not $WhatIf) { reg export $k.Name (Join-Path $PSScriptRoot "backup_rockstar_${stamp}_$i.reg") /y | Out-Null }
  foreach ($v in $k.GetValueNames()) {
    $val = $k.GetValue($v, $null, 'DoNotExpandEnvironmentNames')
    if ($val -isnot [string] -or $val -notmatch $pattern) { continue }
    $fixed = [regex]::Replace($val, $pattern, { $LauncherFolder }, 'IgnoreCase')
    Write-Host "$($k.Name) [$v]`n  $val`n  -> $fixed"
    if (-not $WhatIf) { Set-ItemProperty -Path $k.PSPath -Name $(if ($v) { $v } else { '(default)' }) -Value $fixed }
  }
}
if (-not $WhatIf) { Read-Host 'Done. Press Enter to close' | Out-Null }
