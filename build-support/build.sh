#!/usr/bin/env bash
set -euo pipefail

die() {
    printf '%s\n' "$*" >&2
    exit 1
}

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)
cd "$root"

verify_linux_binary() {
    local description
    description=$(LC_ALL=C file -b "$1")
    case "$2:$description" in
        linux-amd64:ELF\ 64-bit\ LSB*x86-64*|linux-arm64:ELF\ 64-bit\ LSB*ARM\ aarch64*) ;;
        *) die "unexpected binary architecture for $2: $description" ;;
    esac
    case "$description" in
        *'statically linked'*|*'static-pie linked'*) ;;
        *) die "expected a statically linked Linux binary: $description" ;;
    esac
}

if [[ ${1-} == package ]]; then
    [[ $# == 4 ]] || die 'usage: build.sh package <binary-path> <native|linux-amd64|linux-arm64> <archive-path>'
    case "$3" in
        native) ;;
        linux-amd64|linux-arm64) verify_linux_binary "$2" "$3" ;;
        *) die "unknown package target: $3" ;;
    esac

    stage=$(mktemp -d "$4.XXXXXX")
    trap 'rm -rf -- "$stage"' EXIT
    archive="$stage/package.tar.gz"
    mkdir "$stage/deploy"
    cp -pR deploy/. "$stage/deploy/"
    rm -f "$stage/deploy/tools/bin/app"
    install -m 755 "$2" "$stage/deploy/tools/bin/app"
    tar -czf "$archive" -C "$stage/deploy" .
    mv -f -- "$archive" "$4"
    exit
fi

[[ $# -ge 2 ]] || die 'usage: build.sh <binary> <debug|release|linux-amd64|linux-arm64> [cargo-args...]'
binary=$1
mode=$2
shift 2

export RUSTUP_TOOLCHAIN="${RUSTUP_TOOLCHAIN:-stable}"
if ! rust_version=$(rustup run "$RUSTUP_TOOLCHAIN" rustc --version | cut -d ' ' -f 2); then
    die "install Rust with: rustup toolchain install $RUSTUP_TOOLCHAIN --profile minimal"
fi

unset SOURCE_DATE_EPOCH
export APP_VERSION="${APP_VERSION-dev}"
export APP_BUILD_TIMESTAMP="${APP_BUILD_TIMESTAMP:-$(date -u +%Y-%m-%dT%H:%M:%SZ)}"

artifact=$binary
case "$mode" in
    debug|release)
        cargo build --locked --bin "$binary" --profile "${mode/debug/dev}" "$@"
        source_binary="${CARGO_TARGET_DIR:-target}/$mode/$binary"
        ;;
    linux-amd64|linux-arm64)
        case "$mode" in
            linux-amd64) target=x86_64-unknown-linux-musl ;;
            linux-arm64) target=aarch64-unknown-linux-musl ;;
        esac
        if ! zigbuild_version=$(cargo-zigbuild --version 2>/dev/null | cut -d ' ' -f 2); then
            die "install cargo-zigbuild with: cargo install cargo-zigbuild --locked"
        fi
        zig=$(command -v "${CARGO_ZIGBUILD_ZIG_PATH:-zig}") || die "install the latest stable Zig and add it to PATH"
        [[ $zig == /* ]] || zig="$root/$zig"
        zig_version=$("$zig" version)
        # Use the same Zig executable for cache selection and compilation.
        export CARGO_ZIGBUILD_ZIG_COMMAND="$zig"
        unset CARGO_ZIGBUILD_ZIG_COMMAND_ARGS
        export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$root/target/zigbuild/$rust_version-$zigbuild_version-$zig_version}"
        cargo zigbuild --locked --bin "$binary" --release --target "$target" "$@"
        source_binary="$CARGO_TARGET_DIR/$target/release/$binary"
        verify_linux_binary "$source_binary" "$mode"
        artifact="$binary-$mode"
        ;;
    *) die "unknown build target: $mode" ;;
esac

if [[ ! -x "$artifact" ]] || ! cmp -s "$source_binary" "$artifact"; then
    temporary=$(mktemp "$artifact.XXXXXX")
    trap 'rm -f -- "$temporary"' EXIT
    install -m 755 "$source_binary" "$temporary"
    mv -f -- "$temporary" "$artifact"
fi
