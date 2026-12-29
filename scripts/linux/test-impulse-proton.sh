#!/bin/sh
# Desktop starts, including failures before the Windows logger exists. No Steam or Wine required.
set -eu

launcher_shell=${1:-sh}
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
export fixture="$tmp" HOME="$tmp/Player's home" PATH="$tmp/bin:/usr/bin:/bin"
data="$HOME/.local/share/impulse"
proton="$HOME/.local/share/Steam/steamapps/common/Proton 11.0"
mkdir -p "$tmp/bin" "$proton" "$tmp/other drive" "$tmp/proc/123"
ln -s "$tmp/other drive" "$data"
touch "$data/Impulse.exe"
unset IMPULSE_EXE IMPULSE_PROTON STEAM_COMPAT_DATA_PATH
# Never look at real sessions, even on a developer's machine.
sed 's| /proc/| "$fixture"/proc/|g' "$(dirname "$0")/impulse-proton" > "$tmp/launcher"
cd "$tmp"
cat > "$proton/proton" <<'STUB'
#!/bin/sh
set -eu
[ "$2" != reg ] || exit 0
[ "$PWD" = "$fixture/other drive" ] && [ "$2" = "$PWD/Impulse.exe" ] || exit 99
printf '%s|%s|%s\n' "$1" "${3:-}" "${WINEDLLOVERRIDES:-}" >> "$HOME/calls"
[ -z "${launched:-}" ] || printf 'steam:1\n\n' > "$PWD/Local/Impulse/launch"
exit "$result"
STUB
cat > "$tmp/bin/notify-send" <<'STUB'
#!/bin/sh
echo "$*" >> "$HOME/notices"
STUB
cat > "$tmp/bin/xdg-open" <<'STUB'
#!/bin/sh
echo "$*" >> "$HOME/opened"
STUB
chmod +x "$tmp/bin/notify-send" "$tmp/bin/xdg-open" "$proton/proton"

launch() {
    status=0
    timeout 15 "$launcher_shell" "$tmp/launcher" attach > "$tmp/out" 2> "$tmp/err" || status=$?
}

run() {
    export result=$1
    : > "$HOME/calls"
    : > "$HOME/notices"
    rm -f "$data/launcher.log"
    launch
    if [ "$status" != "$result" ] || [ "$(cat "$HOME/calls")" != "$2" ]; then
        cat "$tmp/err" "$HOME/calls" >&2
        echo "expected $2 to exit $result, got $status" >&2
        exit 1
    fi
    [ ! -s "$tmp/out" ]
    if [ "$result" = 0 ]; then
        [ ! -f "$data/launcher.log" ]
    else
        for file in "$tmp/err" "$HOME/notices" "$data/launcher.log"; do
            grep -Fq "status $result ($3)" "$file"
        done
    fi
}

unset WINEDLLOVERRIDES
run 42 'run|--library|' library
run 0 'run|--library|'
# A game launched there starts even if Impulse ended badly after it.
export result=42 launched=1
launch
unset launched
for _ in 1 2 3 4 5; do [ -s "$HOME/opened" ] && break; sleep 1; done
[ "$status" = 0 ] && grep -Fq 'rungameid/1' "$HOME/opened" || { cat "$tmp/err" >&2; exit 1; }
(
    flock 8
    run 17 'runinprefix||' 'show library'
) 8> "$data/library.lock"

# A running Proton. Fail immediately, before the first check that the game is still there.
printf '%s\0' python3 "$proton/proton" waitforexitandrun sample.exe > "$tmp/proc/123/cmdline"
printf '%s\0' "STEAM_COMPAT_DATA_PATH=$tmp/compat" > "$tmp/proc/123/environ"
echo '123 (python3) S 0' > "$tmp/proc/123/stat"
run 53 'runinprefix||d3d11,dxgi=n,b' 'game session'
grep -Fq "Steam runtime" "$data/launcher.log"
export WINEDLLOVERRIDES='winemenubuilder.exe=d;dxgi='
run 0 'runinprefix||winemenubuilder.exe=d;dxgi=;d3d11,dxgi=n,b'

# Steam shows the game as running until nothing of its prefix does. Impulse is asked to quit once two looks found no game, and killed if deaf.
printf '#!/bin/sh\nexec /bin/sleep 0.05\n' > "$tmp/bin/sleep"
cat > "$tmp/bin/ps" <<'STUB'
#!/bin/sh
echo >> "$HOME/looks"
printf '%s\n' 'C:\windows\system32\services.exe'
[ "$(wc -l < "$HOME/looks")" -gt 3 ] || printf '%s\n' 'Z:\sample.exe'
STUB
cat > "$proton/proton" <<'STUB'
#!/bin/sh
[ "$2" != reg ] || exit 0
echo "$3 after $(wc -l < "$HOME/looks") looks" >> "$HOME/calls"
case $3 in
    '') while [ -f "$HOME/open" ]; do sleep 1; done ;;
    --quit) [ "$deaf" = yes ] || rm "$HOME/open" ;;
    /f) rm "$HOME/open" ;;
esac
STUB
chmod +x "$tmp/bin/sleep" "$tmp/bin/ps"
for deaf in no yes; do
    export deaf
    : > "$HOME/looks"
    : > "$HOME/calls"
    touch "$HOME/open"
    launch
    if [ "$status" != 0 ] || [ -f "$HOME/open" ] || ! grep -Fxq -- '--quit after 5 looks' "$HOME/calls"; then
        cat "$tmp/err" "$HOME/calls" >&2
        exit 1
    fi
done

# A disappearing process cannot supply a prefix. Never reuse one inherited from the desktop.
: > "$tmp/proc/123/environ"
: > "$HOME/calls"
export STEAM_COMPAT_DATA_PATH="$tmp/unrelated"
launch
[ "$status" = 1 ] && [ ! -s "$HOME/calls" ] && [ ! -d "$tmp/unrelated" ] || exit 1
grep -Fq "Proton prefix" "$tmp/err"
echo "impulse-proton desktop starts passed"
