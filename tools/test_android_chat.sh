#!/bin/bash
# Run the client protocol tests on an existing Android emulator without installing an APK.
set -euo pipefail
cd "$(dirname "$0")/.."
sdk=${ANDROID_SDK:-/opt/android-sdk}
platform="$sdk/platforms/android-34/android.jar"
adb=("$sdk/platform-tools/adb" -s "${ANDROID_SERIAL:?set ANDROID_SERIAL to a running emulator}")
[[ "$ANDROID_SERIAL" =~ ^emulator-[0-9]+$ && "$("${adb[@]}" shell getprop ro.kernel.qemu)" == 1 ]]
out=$(mktemp -d /devel/tmp/kolonka-chat-test.XXXXXXXX)
jar=/data/local/tmp/$(basename "$out").jar
trap 'rm -rf -- "$out"; "${adb[@]}" shell rm -f "$jar"' EXIT
javac --release 8 -encoding UTF-8 -Xlint:-options -classpath "$platform" -d "$out" \
    android/src/ru/kolonka/panel/Api.java tests/android/ChatStreamTest.java
"$sdk/build-tools/36.0.0/d8" --release --min-api 24 --lib "$platform" \
    --output "$out/test.jar" "$out"/ru/kolonka/panel/*.class
"${adb[@]}" push "$out/test.jar" "$jar"
"${adb[@]}" shell chmod 444 "$jar"
"${adb[@]}" shell "CLASSPATH=$jar app_process /system/bin ru.kolonka.panel.ChatStreamTest"
