#!/bin/sh
# Install the program `aporia` for the person who runs this, without administrator rights.
#
#   curl --proto '=https' --tlsv1.2 -LsSf https://github.com/bhogesararam23/aporia-engine/releases/latest/download/install.sh | sh
#
# It downloads the archive for this machine and the list of checksums, and installs nothing if the two do not fit
# together. It writes one file, ~/.local/bin/aporia, and changes no settings.
#
#   APORIA_VERSION      a version such as 0.1.0, and not the newest one
#   APORIA_INSTALL_DIR  another folder
set -eu

REPOSITORY=https://github.com/bhogesararam23/aporia-engine
FROM_SOURCE="It can be built from source: $REPOSITORY/blob/main/documentation/getting-started.md"

say() { printf '%s\n' "$*"; }
fail() {
    printf 'aporia was not installed: %s\n' "$*" >&2
    exit 1
}
has() { command -v "$1" >/dev/null 2>&1; }

target() {
    system=$(uname -s)
    machine=$(uname -m)
    case "$machine" in
        x86_64 | amd64) machine=x86_64 ;;
        arm64 | aarch64) machine=aarch64 ;;
        *) fail "there is no archive for a $machine processor. $FROM_SOURCE" ;;
    esac
    case "$system" in
        Linux)
            # The archives need the C library of GNU, and Alpine has another one.
            if (ldd --version 2>&1 || true) | grep -qi musl; then
                fail "the archives need glibc, and this system has musl. $FROM_SOURCE"
            fi
            say "$machine-unknown-linux-gnu"
            ;;
        Darwin)
            # A shell under Rosetta says x86_64 on a machine that is none.
            if [ "$machine" = x86_64 ] && [ "$(sysctl -n sysctl.proc_translated 2>/dev/null || true)" = 1 ]; then
                machine=aarch64
            fi
            [ "$machine" = aarch64 ] || fail "there is no archive for a Mac with an Intel processor. $FROM_SOURCE"
            say aarch64-apple-darwin
            ;;
        *) fail "there is no archive for $system. On Windows use install.ps1. $FROM_SOURCE" ;;
    esac
}

download() {
    if has curl; then
        curl --proto "$PROTOCOL" --tlsv1.2 -LsSf --retry 3 -o "$2" "$1"
    elif has wget; then
        wget -q -O "$2" "$1"
    else
        fail "neither curl nor wget is there"
    fi || fail "$1 could not be downloaded"
}

checksum() {
    if has sha256sum; then
        sha256sum "$1"
    elif has shasum; then
        shasum -a 256 "$1"
    else
        fail "there is no sha256sum and no shasum, so the download cannot be checked"
    fi | cut -d ' ' -f 1
}

main() {
    PROTOCOL="=https"
    if [ -n "${APORIA_BASE_URL:-}" ]; then
        # For the tests: another place that has the same files. Without encryption only on this machine.
        base=$APORIA_BASE_URL
        case "$base" in
            https://*) ;;
            http://127.0.0.1:*) PROTOCOL="=http" ;;
            *) fail "APORIA_BASE_URL has to begin with https://" ;;
        esac
    elif [ -n "${APORIA_VERSION:-}" ]; then
        base=$REPOSITORY/releases/download/v${APORIA_VERSION#v}
    else
        base=$REPOSITORY/releases/latest/download
    fi
    folder=${APORIA_INSTALL_DIR:-${HOME:?}/.local/bin}
    target=$(target)
    name=aporia-$target

    work=$(mktemp -d)
    trap 'rm -rf "$work"' EXIT
    trap 'exit 1' HUP INT TERM
    say "Downloading $base/$name.tar.gz"
    download "$base/$name.tar.gz" "$work/$name.tar.gz"
    download "$base/SHA256SUMS" "$work/SHA256SUMS"
    wanted=$(awk -v file="$name.tar.gz" '$2 == file || $2 == "*" file { print $1 }' "$work/SHA256SUMS")
    [ "${#wanted}" = 64 ] || fail "the list of checksums does not have $name.tar.gz"
    found=$(checksum "$work/$name.tar.gz")
    [ "$found" = "$wanted" ] || fail "the archive is not the one that was published: its SHA-256 is $found and not $wanted"

    tar -xzf "$work/$name.tar.gz" -C "$work" "$name/aporia"
    # Before it takes the place of one that works.
    version=$("$work/$name/aporia" --version 2>&1) || fail "the program does not run here: $version. $FROM_SOURCE"
    mkdir -p "$folder"
    # In two steps in the same folder, so that there is never half a program.
    cp "$work/$name/aporia" "$folder/.aporia.new"
    chmod 755 "$folder/.aporia.new"
    mv -f "$folder/.aporia.new" "$folder/aporia"

    say "Installed: $folder/aporia ($version)"
    case ":${PATH:-}:" in
        *":$folder:"*) start=aporia ;;
        *)
            start=$folder/aporia
            say
            say "The folder is not on your PATH. This puts it there for every new terminal:"
            say
            case "${SHELL:-}" in
                */zsh) profile=.zshrc ;;
                */bash) profile=.bashrc ;;
                *) profile=.profile ;;
            esac
            say "  echo 'export PATH=\"$folder:\$PATH\"' >> ~/$profile"
            ;;
    esac
    say
    say "Next:"
    say "  $start new first        writes a first model, first.ap"
    say "  $start prove first.ap   is it true for every input?"
}

# The last line, so that a script that was cut off does nothing.
main "$@"
