#!/bin/sh
# The installer against a server on this machine: it installs, and it refuses what it has to refuse.
#
# usage: test.sh ARCHIVE     an archive such as aporia-x86_64-unknown-linux-gnu.tar.gz
set -eu
here=$(cd "$(dirname "$0")" && pwd)
archive=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
name=$(basename "$archive")
work=$(mktemp -d)
mkdir "$work/served" "$work/home of a person"
cp "$archive" "$work/served/"
sums() { (cd "$work/served" && { sha256sum "$name" 2>/dev/null || shasum -a 256 "$name"; } >SHA256SUMS); }
sums
# An empty port is chosen by the system, and said in the first line.
python3 -u -c '
import functools, http.server, sys
handler = functools.partial(http.server.SimpleHTTPRequestHandler, directory=sys.argv[1])
server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), handler)
print(server.server_port)
server.serve_forever()' "$work/served" >"$work/port" 2>/dev/null &
server=$!
trap 'kill $server; rm -rf "$work"' EXIT
while [ ! -s "$work/port" ]; do sleep 0.1; done

export HOME="$work/home of a person" APORIA_BASE_URL="http://127.0.0.1:$(cat "$work/port")"
unset APORIA_INSTALL_DIR APORIA_VERSION || true
program=$HOME/.local/bin/aporia
number=0
check() {
    number=$((number + 1))
    printf '%s %s\n' "$number" "$1"
}
refuses() {
    what=$1 words=$2
    shift 2
    if "$@" >"$work/out" 2>&1; then
        echo "it was installed: $what"
        exit 1
    fi
    grep -q "$words" "$work/out" || {
        echo "it did not say \"$words\":"
        cat "$work/out"
        exit 1
    }
    [ ! -e "$HOME/.local" ] || { echo "it left something behind"; exit 1; }
    check "$what is refused"
}

echo "0000000000000000000000000000000000000000000000000000000000000000  $name" >"$work/served/SHA256SUMS"
refuses "another archive than the one in the list" "is not the one that was published" sh "$here/install.sh"
echo "nothing" >"$work/served/SHA256SUMS"
refuses "an archive that is not in the list" "does not have $name" sh "$here/install.sh"
sums
# Not `NAME=value refuses …`: the shell of macOS keeps such a value after a function.
here_it_is=$APORIA_BASE_URL
APORIA_BASE_URL=http://example.com
refuses "a server without encryption" "https://" sh "$here/install.sh"
APORIA_BASE_URL=$here_it_is
mv "$work/served/$name" "$work/$name"
refuses "a file that is not there" "could not be downloaded" sh "$here/install.sh"
mv "$work/$name" "$work/served/$name"
mkdir "$work/other"
printf '#!/bin/sh\n[ "$1" = -m ] && echo riscv64 || echo Linux\n' >"$work/other/uname"
chmod +x "$work/other/uname"
refuses "a processor without an archive" "built from source" env PATH="$work/other:$PATH" sh "$here/install.sh"

# A script that was cut off anywhere does nothing.
lines=$(wc -l <"$here/install.sh")
for n in 20 60 100 $((lines - 1)); do
    head -n "$n" "$here/install.sh" | sh >/dev/null 2>&1 || true
    [ ! -e "$HOME/.local" ] || { echo "the first $n lines did something"; exit 1; }
done
check "a script that was cut off does nothing"

sh <"$here/install.sh" >"$work/out"
grep -q "not on your PATH" "$work/out"
"$program" --version
check "it is installed, also into a folder with a space"
(cd "$work" && "$program" new first && "$program" prove first.ap | grep -q "PROVEN for every input")
check "a first model is proven"
echo old >"$program"
PATH="$HOME/.local/bin:$PATH" sh "$here/install.sh" >"$work/out"
if grep -q "not on your PATH" "$work/out"; then exit 1; fi
"$program" --version >/dev/null
check "an older one is replaced"
APORIA_INSTALL_DIR="$work/elsewhere" sh "$here/install.sh" >/dev/null
"$work/elsewhere/aporia" --version >/dev/null
check "another folder can be chosen"
[ "$(ls -A "$HOME/.local/bin")" = aporia ] || { echo "more than the program was left"; exit 1; }
check "nothing else is left behind"
