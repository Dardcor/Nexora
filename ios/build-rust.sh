#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"

case "${1:-simulator}" in
  simulator)
    platform=iphonesimulator
    case "$(uname -m)" in
      arm64) target=aarch64-apple-ios-sim ;;
      x86_64) target=x86_64-apple-ios ;;
      *) echo "Unsupported simulator architecture" >&2; exit 1 ;;
    esac
    ;;
  device)
    platform=iphoneos
    target=aarch64-apple-ios
    ;;
  *) echo "Usage: bash build-rust.sh [simulator|device]" >&2; exit 1 ;;
esac

rustup target add "$target"
export IPHONEOS_DEPLOYMENT_TARGET=17.0
export CARGO_TARGET_DIR="$PWD/native/target"
cargo build --locked --release --manifest-path native/Cargo.toml --target "$target"
mkdir -p "$CARGO_TARGET_DIR/$platform"
cp "$CARGO_TARGET_DIR/$target/release/libnexora_ios.a" "$CARGO_TARGET_DIR/$platform/"
