# Uses the portable SDK prepared under D:\ZZ. Does not change machine settings.
$ErrorActionPreference = 'Stop'
$root = 'D:\ZZ\Pawbit'
$sdk = Join-Path $root 'msvc-sdk'
$sysroot = (& rustc --print sysroot).Trim()
$linker = Join-Path $sysroot 'lib\rustlib\x86_64-pc-windows-msvc\bin\rust-lld.exe'
if (!(Test-Path $linker) -or !(Test-Path (Join-Path $sdk 'crt\lib\x86_64'))) {
    throw 'Portable SDK or Rust linker was not found. Use cargo build --release with a configured MSVC environment.'
}
$env:CARGO_HOME = Join-Path $root 'cargo'
$env:CARGO_TARGET_DIR = Join-Path $root 'target'
$env:TEMP = Join-Path $root 'tmp'
$env:TMP = $env:TEMP
New-Item -ItemType Directory -Force $env:TEMP | Out-Null
$env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER = $linker
$env:LIB = @(
    (Join-Path $sdk 'crt\lib\x86_64'),
    (Join-Path $sdk 'sdk\lib\um\x86_64'),
    (Join-Path $sdk 'sdk\lib\ucrt\x86_64')
) -join ';'
Push-Location (Split-Path $PSScriptRoot -Parent)
try {
    & cargo test --locked
    if ($LASTEXITCODE -ne 0) { throw 'Tests failed.' }
    & cargo build --release --locked
    if ($LASTEXITCODE -ne 0) { throw 'Build failed.' }
} finally { Pop-Location }
