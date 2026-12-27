# Installs RustPlay per-user under %LOCALAPPDATA%\Programs\RustPlay with Start Menu shortcut (no admin needed).
$ErrorActionPreference = 'Stop'
$Src = $PSScriptRoot
$Dst = Join-Path $env:LOCALAPPDATA 'Programs\RustPlay'
New-Item -ItemType Directory -Force -Path $Dst | Out-Null
Get-ChildItem -Path $Src -Exclude 'Install-RustPlay.ps1' | Copy-Item -Destination $Dst -Recurse -Force

$StartMenu = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\RustPlay.lnk'
$Wsh = New-Object -ComObject WScript.Shell
$Lnk = $Wsh.CreateShortcut($StartMenu)
$Lnk.TargetPath = Join-Path $Dst 'rustplay.exe'
$Lnk.WorkingDirectory = $Dst
$Lnk.Description = 'RustPlay Media Player'
$Lnk.Save()

Write-Output "Installed RustPlay to $Dst"
Write-Output "Start Menu shortcut created at $StartMenu"
