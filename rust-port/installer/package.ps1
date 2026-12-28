# Packages RustPlay release bundle into rust-port/dist/RustPlay-0.1.0-win64/ and .zip
$ErrorActionPreference = 'Stop'
$RustPort = Split-Path -Parent $PSScriptRoot
$RepoRoot = Split-Path -Parent $RustPort
$VlcWin64 = Join-Path $RepoRoot 'reference\vlc-win64'
$ExePath = Join-Path $RustPort 'target\release\rustplay.exe'
$DistRoot = Join-Path $RustPort 'dist'
$Stage = Join-Path $DistRoot 'RustPlay-0.1.0-win64'
$ZipPath = Join-Path $DistRoot 'RustPlay-0.1.0-win64.zip'

if (-not (Test-Path $ExePath)) {
    throw "Missing release binary at $ExePath — run ..\build.ps1 build --release -p rustplay first."
}

if (Test-Path $Stage) { Remove-Item -Recurse -Force $Stage }
if (Test-Path $ZipPath) { Remove-Item -Force $ZipPath }
New-Item -ItemType Directory -Force -Path $Stage | Out-Null

# Core executable + libVLC runtime
Copy-Item -Path $ExePath -Destination (Join-Path $Stage 'rustplay.exe')
Copy-Item -Path (Join-Path $RustPort 'crates\app\assets\rustplay.ico') -Destination (Join-Path $Stage 'rustplay.ico')
Copy-Item -Path (Join-Path $VlcWin64 'libvlc.dll') -Destination $Stage
Copy-Item -Path (Join-Path $VlcWin64 'libvlccore.dll') -Destination $Stage

# Full libVLC plugins set EXCEPT unused VLC GUI interface plugins (Qt / Skins2)
$DstPlugins = Join-Path $Stage 'plugins'
Copy-Item -Recurse -Path (Join-Path $VlcWin64 'plugins') -Destination $DstPlugins
Remove-Item -Force -ErrorAction SilentlyContinue (Join-Path $DstPlugins 'gui\libqt_plugin.dll')
Remove-Item -Force -ErrorAction SilentlyContinue (Join-Path $DstPlugins 'gui\libskins2_plugin.dll')
# Remove empty gui folder if nothing remains
if ((Test-Path (Join-Path $DstPlugins 'gui')) -and -not (Get-ChildItem (Join-Path $DstPlugins 'gui'))) {
    Remove-Item (Join-Path $DstPlugins 'gui')
}

# Pre-generate plugins.dat so fresh installs skip the ~6-8s cold plugin scan on first launch
$CacheGen = Join-Path $VlcWin64 'vlc-cache-gen.exe'
if (Test-Path $CacheGen) {
    $StageCacheGen = Join-Path $Stage 'vlc-cache-gen.exe'
    Copy-Item -Path $CacheGen -Destination $StageCacheGen -Force
    $OldPath = $env:PATH
    try {
        $env:PATH = "$Stage;$OldPath"
        & $StageCacheGen $DstPlugins
        if ($LASTEXITCODE -ne 0) {
            Write-Warning "vlc-cache-gen exited with code $LASTEXITCODE (continuing without pre-built plugins.dat)"
        }
    } finally {
        $env:PATH = $OldPath
        Remove-Item -Force -ErrorAction SilentlyContinue $StageCacheGen
    }
}

# Built-in Lua demux/playlist parsers + HRTF spatial audio profiles
foreach ($sub in @('lua', 'hrtfs')) {
    $src = Join-Path $VlcWin64 $sub
    if (Test-Path $src) {
        Copy-Item -Recurse -Path $src -Destination (Join-Path $Stage $sub)
    }
}

# Licenses & VideoLAN credits
Copy-Item -Path (Join-Path $RustPort 'CREDITS.md') -Destination $Stage
Copy-Item -Path (Join-Path $RustPort 'README.md') -Destination $Stage
foreach ($pair in @(
    @('COPYING.txt', 'COPYING-VLC.txt'),
    @('AUTHORS.txt', 'AUTHORS-VLC.txt'),
    @('THANKS.txt',  'THANKS-VLC.txt')
)) {
    $p = Join-Path $VlcWin64 $pair[0]
    if (Test-Path $p) {
        Copy-Item -Path $p -Destination (Join-Path $Stage $pair[1])
    }
}

# Per-user install / uninstall scripts (no admin required)
Copy-Item -Path (Join-Path $PSScriptRoot 'Install-RustPlay.ps1') -Destination $Stage
Copy-Item -Path (Join-Path $PSScriptRoot 'Uninstall-RustPlay.ps1') -Destination $Stage

# Zip archive
Compress-Archive -Path (Join-Path $Stage '*') -DestinationPath $ZipPath -CompressionLevel Optimal

$StageBytes = (Get-ChildItem -LiteralPath $Stage -Recurse -File | Measure-Object -Property Length -Sum).Sum
$ZipBytes = (Get-Item $ZipPath).Length
Write-Output "PACKAGE_STAGE=$Stage"
Write-Output "PACKAGE_STAGE_BYTES=$StageBytes"
Write-Output "PACKAGE_ZIP=$ZipPath"
Write-Output "PACKAGE_ZIP_BYTES=$ZipBytes"
