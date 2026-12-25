#!/usr/bin/env bash
set -euo pipefail
out="$1"
: "${ANDROID_NDK_HOME:?Set ANDROID_NDK_HOME to NDK 27.2.12479018}"
clang="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin/clang"
for entry in 'aarch64-linux-android arm64-v8a' 'x86_64-linux-android x86_64'; do
  read -r target abi <<< "$entry"
  key="${target^^}"; key="${key//-/_}"
  export "CARGO_TARGET_${key}_LINKER=$clang"
  export "CARGO_TARGET_${key}_RUSTFLAGS=-C link-arg=--target=${target}34 -C link-arg=-Wl,-z,max-page-size=16384"
  cargo build --manifest-path android/native/Cargo.toml --release --locked --target "$target"
  mkdir -p "$out/$abi"
  cp "${CARGO_TARGET_DIR:-android/native/target}/$target/release/libpawbit_android.so" "$out/$abi/"
done
