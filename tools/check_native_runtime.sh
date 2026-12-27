#!/usr/bin/env bash
# Read-only. Run after bridge warmup. Checks actual inodes, including the
# anonymous socket worker that has no independent service unit.
set -euo pipefail
root=/opt/kolonka
pid_of() {
    local pid
    pid=$(systemctl show --value --property=MainPID "kolonka-$1.service")
    [[ "$pid" =~ ^[1-9][0-9]*$ && -d "/proc/$pid" ]] || return 1
    printf '%s\n' "$pid"
}
check_binary() {
    local name=$1 pid=$2 exe="$root/bin/kolonka-$1"
    [[ -f "$exe" && ! -L "$exe" && "/proc/$pid/exe" -ef "$exe" ]]
    if grep -Eq 'libpython|/\.venv|kolonka_native\.so' "/proc/$pid/maps"; then
        echo "Unexpected runtime in $name" >&2
        return 1
    fi
    awk -v name="$name" -v pid="$pid" '
        /^Pss:/ {pss=$2}
        /^Pss_Anon:/ {anon=$2}
        /^Pss_File:/ {file=$2}
        /^SwapPss:/ {swap=$2}
        END {printf "%s pid=%s PSS=%d KiB anonymous=%d file=%d swap=%d\n",name,pid,pss,anon,file,swap}
    ' "/proc/$pid/smaps_rollup"
}
check_mapping() {
    local pid=$1 file=$2 inode major minor
    [[ -f "$file" && ! -L "$file" ]]
    read -r inode major minor < <(stat -c '%i %Hd %Ld' "$file")
    awk -v name="$file" -v inode="$inode" -v dev="$(printf '%02x:%02x' "$major" "$minor")" \
        '$6 == name && NF == 6 && $4 == dev && $5 == inode {found=1} END {exit !found}' "/proc/$pid/maps"
}
for name in cli proxy vacuum wake tts; do
    pid=$(pid_of "$name")
    check_binary "$name" "$pid"
    case "$name" in
        wake) check_mapping "$pid" "$root/lib/libvosk.so" ;;
        tts) for lib in libtorch_cpu.so libc10.so; do check_mapping "$pid" "$root/lib/$lib"; done ;;
    esac
done
bridge=$(pid_of bridge)
check_binary bridge "$bridge"
check_mapping "$bridge" "$root/lib/libonnxruntime.so.1.22.0"
mapfile -t children < <(pgrep -P "$bridge" -x kolonka-asr)
if [[ ${#children[@]} != 1 ]]; then
    echo "Expected one preloaded GigaAM worker under bridge" >&2
    exit 1
fi
pid=${children[0]}
check_binary asr "$pid"
for lib in libtorch_cpu.so libc10.so; do check_mapping "$pid" "$root/lib/$lib"; done
check_mapping "$pid" "$root/models/gigaam-v3_e2e_rnnt/encoder.pt"
echo 'Native executable, library and model checks passed'
