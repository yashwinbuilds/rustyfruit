# Removes per-user RustPlay installation (keeps user settings in %APPDATA%\RustPlay unless -PurgeData is passed).
param([switch]$PurgeData)
$ErrorActionPreference = 'Stop'
$Dst = Join-Path $env:LOCALAPPDATA 'Programs\RustPlay'
$StartMenu = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\RustPlay.lnk'
if (Test-Path $StartMenu) { Remove-Item -Force $StartMenu }
if (Test-Path $Dst) { Remove-Item -Recurse -Force $Dst }
if ($PurgeData) {
    $Data = Join-Path $env:APPDATA 'RustPlay'
    if (Test-Path $Data) { Remove-Item -Recurse -Force $Data }
}
Write-Output "RustPlay uninstalled."
