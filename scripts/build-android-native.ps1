param([Parameter(Mandatory=$true)][string]$OutputDir)
$ErrorActionPreference='Stop'
$root='D:\ZZ\Pawbit\android-tools'
if (!$env:ANDROID_NDK_HOME) {
    $sdk = if ($env:ANDROID_HOME) { $env:ANDROID_HOME } else { Join-Path $root 'sdk' }
    $env:ANDROID_NDK_HOME = Join-Path $sdk 'ndk\27.2.12479018'
}
$pre=Join-Path $env:ANDROID_NDK_HOME 'toolchains\llvm\prebuilt\windows-x86_64'
$clang=Join-Path $pre 'bin\clang.exe'
if (!(Test-Path $clang)) { throw "Android NDK not found at $clang" }
if (!$env:RUSTUP_HOME -and (Test-Path "$root\rustup")) { $env:RUSTUP_HOME="$root\rustup" }
if (!$env:CARGO_HOME -and (Test-Path 'D:\ZZ\Pawbit\cargo')) { $env:CARGO_HOME='D:\ZZ\Pawbit\cargo' }
if (Test-Path 'D:\ZZ\Pawbit\tmp') { $env:TEMP='D:\ZZ\Pawbit\tmp'; $env:TMP=$env:TEMP }
$portable='D:\ZZ\Pawbit\msvc-sdk'
if (Test-Path "$portable\crt\lib\x86_64") {
    $sysroot=(& rustc --print sysroot).Trim()
    $env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER=Join-Path $sysroot 'lib\rustlib\x86_64-pc-windows-msvc\bin\rust-lld.exe'
    $env:LIB=@("$portable\crt\lib\x86_64","$portable\sdk\lib\um\x86_64","$portable\sdk\lib\ucrt\x86_64") -join ';'
}
$env:CARGO_TARGET_DIR=if ($env:PawbitAndroidTarget) { $env:PawbitAndroidTarget } elseif (Test-Path 'D:\ZZ\Pawbit') { 'D:\ZZ\Pawbit\android-target' } else { Join-Path $PSScriptRoot '..\android\native\target' }
$targets=@(@('aarch64-linux-android','arm64-v8a','aarch64-linux-android'),@('x86_64-linux-android','x86_64','x86_64-linux-android'))
foreach($t in $targets) {
    $key=$t[0].ToUpper().Replace('-','_')
    [Environment]::SetEnvironmentVariable("CARGO_TARGET_${key}_LINKER",$clang,'Process')
    [Environment]::SetEnvironmentVariable("CARGO_TARGET_${key}_RUSTFLAGS","-C link-arg=--target=$($t[2])34 -C link-arg=-Wl,-z,max-page-size=16384",'Process')
    & cargo build --manifest-path android/native/Cargo.toml --release --locked --target $t[0]
    if ($LASTEXITCODE -ne 0) { throw "Rust build failed for $($t[0])" }
    $dest=Join-Path $OutputDir $t[1]
    New-Item -ItemType Directory -Force $dest | Out-Null
    Copy-Item (Join-Path $env:CARGO_TARGET_DIR "$($t[0])\release\libpawbit_android.so") $dest -Force
}
