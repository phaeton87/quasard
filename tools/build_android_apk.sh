#!/bin/bash
# Базовые исходники и ключ остаются в ANDROID_TREE. Поверх копии исходников
# накладываем файлы Android из проверяемой версии репозитория.
set -euo pipefail
umask 077
REPO="${REPO:-$(cd "$(dirname "$0")/.." && pwd -P)}"
BASE="${ANDROID_TREE:-/devel/tmp/kolonka-home-Z2b6h6qm/integrated/fixed/android}"
TREE=$(mktemp -d /devel/tmp/kolonka-apk.XXXXXXXX)
SDK="${ANDROID_SDK:-/opt/android-sdk}"
BT="$SDK/build-tools/36.0.0"
PLAT="$SDK/platforms/android-34/android.jar"
OUT="$TREE/build"

VC=$(python3 -c "import json,sys; print(json.load(open(sys.argv[1]))['version_code'])" "$REPO/downloads/version.json")
VN=$(python3 -c "import json,sys; print(json.load(open(sys.argv[1]))['version_name'])" "$REPO/downloads/version.json")
echo "build: tree=$TREE version=$VN ($VC) SDK=$SDK"

# Reproducible 3.47 input. Never include the signing files in the public inventory.
base_sha=$(cd "$BASE"; find src res AndroidManifest.xml -type f -print0 | LC_ALL=C sort -z |
    xargs -0 sha256sum | sha256sum | cut -d' ' -f1)
[[ $base_sha == 3d5044f65d59147b6a6ff8590fddd76503feb0c45bf9e43cf43c4f295285694d ]] ||
    { echo "Unexpected base Android source tree" >&2; exit 4; }
[[ -z "$(cd "$BASE"; find src res AndroidManifest.xml -type l -print -quit)" ]] || exit 4
cp -R "$BASE/AndroidManifest.xml" "$BASE/src" "$BASE/res" "$TREE/"
cp "$REPO"/android/src/ru/kolonka/panel/*.java "$TREE/src/ru/kolonka/panel/"
cp "$REPO/android/res/layout/layout_chat.xml" "$TREE/res/layout/"

python3 "$REPO/tools/android_privacy.py" "$TREE"
mkdir -p "$OUT/dex" "$OUT/classes" "$OUT/gen"

"$BT/aapt2" compile --dir "$TREE/res" -o "$OUT/res.zip"
"$BT/aapt2" link -o "$OUT/unsigned.apk" -I "$PLAT" --manifest "$TREE/AndroidManifest.xml" \
    --min-sdk-version 24 --target-sdk-version 34 --version-code "$VC" --version-name "$VN" \
    --java "$OUT/gen" \
    "$OUT/res.zip"

javac --release 8 -encoding UTF-8 -Xlint:-options -classpath "$PLAT" -d "$OUT/classes" \
    "$OUT/gen/ru/kolonka/panel/R.java" "$TREE"/src/ru/kolonka/panel/*.java
"$BT/d8" --release --min-api 24 --lib "$PLAT" --output "$OUT/dex" \
    "$OUT"/classes/ru/kolonka/panel/*.class

if command -v zip >/dev/null 2>&1; then
    (cd "$OUT/dex" && zip -q "$OUT/unsigned.apk" classes.dex)
else
    jar uf "$OUT/unsigned.apk" -C "$OUT/dex" classes.dex
fi

"$BT/zipalign" -f 4 "$OUT/unsigned.apk" "$OUT/aligned.apk"
"$BT/apksigner" sign --ks "$BASE/release.keystore" --ks-pass "file:$BASE/keystore.pass" \
    --ks-key-alias kolonka --out "$TREE/kolonka-panel.apk" "$OUT/aligned.apk"
digest() {
    "$BT/apksigner" verify --print-certs "$1" | awk '/certificate SHA-256 digest:/ {print tolower($NF)}'
}
NEW_DIGEST=$(digest "$TREE/kolonka-panel.apk")
[[ "$NEW_DIGEST" =~ ^[0-9a-f]{64}$ ]] || exit 4
echo "badging: $("$BT/aapt2" dump badging "$TREE/kolonka-panel.apk" | sed -n '1p')"

# У новой версии ещё нет архива. Всегда сверяемся и с установленным выпуском.
for reference in /opt/kolonka/downloads/kolonka-panel.apk \
        /opt/kolonka/downloads/archive/kolonka-"$VN".apk "$REPO/downloads/archive/kolonka-$VN.apk"; do
    if [[ "$reference" == */archive/* && ! -f "$reference" ]]; then continue; fi
    if [[ "$NEW_DIGEST" != "$(digest "$reference")" ]]; then
        echo "SIGNER MISMATCH: $reference" >&2
        exit 4
    fi
    echo "signer continuity OK vs $reference"
done
echo "OK: $TREE/kolonka-panel.apk ($(stat -c%s "$TREE/kolonka-panel.apk") байт, версия $VN/$VC)"
