#!/usr/bin/env bash
# Offline parity plus a localhost-only cancellation and HTTP contract test.
set -euo pipefail
cd "$(dirname "$0")/.."
[[ "$(pwd -P)" == /devel/* ]] || exit 2
export LIBTORCH="${LIBTORCH:-$PWD/.cache/libtorch-2.15.0}"
export LD_LIBRARY_PATH="$LIBTORCH/lib"
export VOSK_LIBRARY="$LIBTORCH/lib/libvosk.so"
export SILERO_PACKAGE="${SILERO_PACKAGE:-$PWD/.cache/native/ru}"
export GIGA_PACKAGE="${GIGA_PACKAGE:-$PWD/.cache/native/giga}"
export SYNTHETIC="${SYNTHETIC:-$PWD/.cache/native}"
export SILERO_CPU_SIMPLE_JIT=1 VOSK_TRIM_IDLE=1 OPENBLAS_NUM_THREADS=1
for mode in wake torch; do bash tools/check_voice_assets.sh "$mode" "$LIBTORCH/lib"; done
bash tools/check_voice_assets.sh tts "$SILERO_PACKAGE"
bash tools/check_voice_assets.sh asr "$GIGA_PACKAGE"
for bin in target/release/kolonka-{wake,tts,asr,vad}; do
    dependencies=$(ldd "$bin")
    if grep -Ei 'not found|python|kolonka_native|/\.venv' <<<"$dependencies"; then exit 1; fi
done
scratch=$(mktemp -d /devel/tmp/kolonka-voice-test-XXXXXXXX)
trap 'rmdir "$scratch"' EXIT
export TMPDIR="$scratch"
unshare -mn -- bash -euo pipefail <<'ISOLATED'
mount --make-rprivate /
mount -t tmpfs -o size=16m tmpfs /run
mount -t tmpfs -o size=32m tmpfs "$TMPDIR"
for dir in /opt/kolonka/.venv /opt/kolonka/.venv-iot; do
    if [[ -d "$dir" ]]; then mount -t tmpfs -o size=1m tmpfs "$dir"; fi
done
ip link set lo up
bin="$PWD/target/release"
cleanup() {
    for pid in $(jobs -pr); do kill "$pid" 2>/dev/null || true; done
    wait || true
}
trap cleanup EXIT
export SILERO_PORT=18778 SILERO_SPEAKER=kseniya
"$bin/kolonka-tts" &
tts=$!
url=http://127.0.0.1:18778
for retry in {1..120}; do
    kill -0 "$tts"
    if curl --noproxy '*' -fs "$url/health" >"$TMPDIR/health"; then break; fi
    sleep 0.25
done
jq -e '.status=="ok" and .speaker=="kseniya"' "$TMPDIR/health" >/dev/null
for voice in aidar baya kseniya eugene xenia unknown; do
    curl --noproxy '*' -fsS --max-time 10 -D "$TMPDIR/headers" --json "{\"input\":\"Добрый день.\",\"voice\":\"$voice\"}" \
        "$url/v1/audio/speech" >"$TMPDIR/output.wav"
    grep -iq '^content-type: audio/wav' "$TMPDIR/headers"
    test "$(head -c4 "$TMPDIR/output.wav")" = RIFF
    test "$(wc -c <"$TMPDIR/output.wav")" -gt 44
done
test "$(curl --noproxy '*' -s -o /dev/null -w '%{http_code}' --json '{"input":""}' "$url/v1/audio/speech")" = 422
kill "$tts"; wait "$tts" || true
echo 'Silero HTTP OK'
export BRIDGE_URL=http://127.0.0.1:19080 DEVICE_ID=mock WAKE_SENDER_PREFIX=127. WAKE_PORT=15999
"$bin/kolonka-wake" 2>"$TMPDIR/listener" &
wake=$!
for retry in {1..120}; do
    kill -0 "$wake"
    if ss -Hlun 'sport = :15999' | grep -q 15999; then break; fi
    sleep 0.25
done
ss -Hlun 'sport = :15999' | grep -q 15999
# Do not write the HTTP response at accept time. A client can discard a
# premature reply if it arrives before the request has been written.
coproc MOCK { exec timeout 45 nc -l 127.0.0.1 19080; }
mock=$MOCK_PID
for retry in {1..100}; do
    kill -0 "$mock"
    if ss -Hlnt 'sport = :19080' | grep -q 19080; then break; fi
    sleep 0.1
done
ss -Hlnt 'sport = :19080' | grep -q 19080
# Pre-recorded "Заткнись." sent to the private namespace, without a trailing
# silence packet. The stopped microphone tap must be finalized exactly once.
split -b 1024 "$SYNTHETIC/fixtures/7.raw" "$TMPDIR/chunk-"
exec 3>/dev/udp/127.0.0.1/15999
for block in "$TMPDIR"/chunk-*; do cat "$block" >&3; done
exec 3>&-
IFS= read -r -t 35 request <&"${MOCK[0]}"
[[ "$request" == $'POST /_cancel/mock HTTP/1.1\r' ]]
while IFS= read -r -t 5 header <&"${MOCK[0]}"; do
    if [[ "$header" == $'\r' ]]; then break; fi
done
IFS= read -r -t 5 -N 2 body <&"${MOCK[0]}"
[[ "$body" == '{}' ]]
printf 'HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 15\r\nConnection: close\r\n\r\n{"status":"ok"}' >&"${MOCK[1]}"
wait "$mock"
for retry in {1..50}; do
    if grep -q '^Диалог прерван$' "$TMPDIR/listener"; then break; fi
    sleep 0.1
done
cat "$TMPDIR/listener"
test "$(grep -c '^Диалог прерван$' "$TMPDIR/listener")" = 1
! grep -q '^Не удалось' "$TMPDIR/listener" || exit 1
kill "$wake"; wait "$wake" || true
echo 'Vosk UDP and mock bridge OK'
"$bin/kolonka-tts" --benchmark | tee "$TMPDIR/tts"
grep -q 'count=50 .*wav_sha256=78dfb52d8ebd52eec1b12ac4e2e950f10c0d411437c25440a5b95947dad8fbc5' "$TMPDIR/tts"
"$bin/kolonka-vad" "$LIBTORCH/lib/libonnxruntime.so.1.22.0" alice_server/assets/silero_vad.onnx "$SYNTHETIC/pcm"
"$bin/kolonka-asr" "$GIGA_PACKAGE" "$SYNTHETIC/pcm"
# Private worker protocol, several consecutive requests including a reset
# between utterances. Shell variables never hold binary PCM or lengths.
le32() {
    printf '%b' "$(printf '\\%03o' "$(($1 & 255))" "$(($1 >> 8 & 255))" "$(($1 >> 16 & 255))" "$(($1 >> 24 & 255))")"
}
frame() {
    le32 "$(stat -c %s "$1")"
    cat "$1"
}
printf 'GigaAM v3_e2e_rnnt ready' >"$TMPDIR/ready"
frame "$TMPDIR/ready" >"$TMPDIR/expected"
le32 0 >"$TMPDIR/requests"
for i in 0 12 0; do
    jq -jr --argjson i "$i" '.[$i].text' "$SYNTHETIC/pcm/expected.json" >"$TMPDIR/text"
    frame "$TMPDIR/text" >>"$TMPDIR/expected"
    frame "$SYNTHETIC/pcm/$i.f32" >>"$TMPDIR/requests"
done
timeout 120 "$bin/kolonka-asr" --serve "$GIGA_PACKAGE" <"$TMPDIR/requests" >"$TMPDIR/replies"
cmp "$TMPDIR/expected" "$TMPDIR/replies"
echo 'GigaAM worker protocol OK'
"$bin/kolonka-wake" --replay "$SYNTHETIC/fixtures" | tee "$TMPDIR/vosk"
grep -q 'results=105 .*transcript_sha256=35ef946fee3bf38c4806db27310f9176a01754a9fa321bc5467baf3a9cfab67d' "$TMPDIR/vosk"
ISOLATED
