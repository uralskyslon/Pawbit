param([string]$OutputDir = "dist")
$ErrorActionPreference = 'Stop'
Push-Location (Split-Path $PSScriptRoot -Parent)
try {
    & cargo build --release --locked
    if ($LASTEXITCODE -ne 0) { throw 'Cargo build failed' }
    $target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { 'target' }
    $env:PAWBIT_PAYLOAD = (Resolve-Path (Join-Path $target 'release/pawbit.exe')).Path
    $env:PAWBIT_VALIDATOR = (Resolve-Path (Join-Path $target 'release/collections.exe')).Path
    New-Item -ItemType Directory -Force $OutputDir | Out-Null
    $out = Join-Path (Resolve-Path $OutputDir).Path 'Pawbit-Setup.exe'
    $linkArgs = @()
    if ($env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER) { $linkArgs = @('-C', "linker=$env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER") }
    & rustc installer/setup.rs --edition 2021 -C opt-level=s -C panic=abort -C strip=symbols -C target-feature=+crt-static @linkArgs -o $out
    if ($LASTEXITCODE -ne 0) { throw 'Setup build failed' }
    Write-Output $out
} finally {
    Remove-Item Env:PAWBIT_PAYLOAD -ErrorAction SilentlyContinue
    Remove-Item Env:PAWBIT_VALIDATOR -ErrorAction SilentlyContinue
    Pop-Location
}
