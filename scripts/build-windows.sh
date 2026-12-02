#!/usr/bin/env bash
set -euo pipefail

cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."
export RUSTC=$(rustup which --toolchain stable rustc)
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc
rustup target add --toolchain stable x86_64-pc-windows-gnu
rustup run stable cargo build --workspace --bins --release \
    --target x86_64-pc-windows-gnu --target-dir target

name=$(awk -F '"' '/^\[workspace.metadata\]/{section=1; next} /^\[/{section=0} section && /^name = /{print $2; exit}' Cargo.toml)
version=$(awk -F '"' '/^\[workspace.package\]/{section=1; next} /^\[/{section=0} section && /^version = /{print $2; exit}' Cargo.toml)
: "${name:?Missing workspace name}" "${version:?Missing workspace version}"
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
release=target/x86_64-pc-windows-gnu/release
mkdir "$work/bin"
cp "$release/bin-helper.exe" "$work/"
cp "$release"/{add-path,audio-player,clipboard-image,lines,nas-path,remote-editor,remote-open,remote-run}.exe "$work/bin/"
archive="$PWD/target/${name}_v${version}_windows-x64.zip"
rm -f -- "$archive"
(cd "$work" && zip -qr "$archive" bin-helper.exe bin)
