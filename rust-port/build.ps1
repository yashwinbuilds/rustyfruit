# Reproducible Cargo wrapper for RustPlay (portable GNU + ld.lld shim + libclang).
# Uses raw $args so PowerShell never intercepts Cargo flags like -p or -D.
$ErrorActionPreference = 'Stop'
$RepoRoot = Split-Path -Parent $PSScriptRoot
$UseLld = Join-Path $RepoRoot 'tools\use-lld'
$LlvmMingw = Get-ChildItem -Path (Join-Path $RepoRoot 'tools') -Directory -Filter 'llvm-mingw*' | Select-Object -First 1
if (-not $LlvmMingw) {
    throw "Missing portable llvm-mingw under $RepoRoot\tools"
}
$RustupHome = if ($env:RUSTUP_HOME) { $env:RUSTUP_HOME } else { Join-Path $env:USERPROFILE '.rustup' }
$SelfContained = Join-Path $RustupHome 'toolchains\stable-x86_64-pc-windows-gnu\lib\rustlib\x86_64-pc-windows-gnu\bin\self-contained'
$Gcc = Join-Path $SelfContained 'x86_64-w64-mingw32-gcc.exe'
if (-not (Test-Path $Gcc)) {
    throw "Missing rustup self-contained linker at $Gcc"
}

$env:PATH = "$($LlvmMingw.FullName)\bin;$env:PATH"
$env:CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER = $Gcc
$env:CARGO_ENCODED_RUSTFLAGS = "-C" + [char]0x1f + "link-arg=-B$UseLld"

$CargoArgs = if ($args.Count -gt 0) { $args } else { @('build', '--release', '-p', 'rustplay') }
Push-Location $PSScriptRoot
try {
    & cargo @CargoArgs
    exit $LASTEXITCODE
} finally {
    Pop-Location
}
