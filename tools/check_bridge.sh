#!/usr/bin/env bash
# Build and exercise the standalone bridge with no interpreter, no station
# and no access to live network services or runtime sockets.
set -euo pipefail
cd -- "$(dirname -- "$0")/.."
case "$(pwd -P)" in /devel/*) ;; *) echo 'Use the development tree in /devel' >&2; exit 2;; esac
if [[ -x .cache/cargo/bin/cargo ]]; then
    export CARGO_HOME="$PWD/.cache/cargo" RUSTUP_HOME="$PWD/.cache/rustup"
    export PATH="$CARGO_HOME/bin:$PATH"
fi
unset ALICE_CONFIG KOLONKA_LIVE_E2E PYTHONPATH PYTHONHOME VIRTUAL_ENV
export CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR="$PWD/target" TMPDIR="$PWD/.cache/tmp"
unset PYO3_PYTHON PYO3_BUILD_EXTENSION_MODULE
mkdir -p "$TMPDIR"
case "$#" in
    0) export CARGO_TARGET_DIR="$PWD/target/bridge";;
    1) [[ "$1" = --voice ]] || exit 2;;
    *) exit 2;;
esac
cargo fmt -p kolonka-bridge --check
tree=$(cargo tree --offline --locked -p kolonka-bridge --prefix none)
if grep -Eiq '^(pyo3|cpython|python|kolonka-(interop|bridge-compat|native))' <<<"$tree"; then
    echo "Interpreter or extension dependency in the native bridge" >&2
    exit 1
fi
if (( $# )); then
    # Use the same Cargo features as the signed-off release. Avoid replacing
    # the candidate with the result of an isolated package build.
    export LIBTORCH="${LIBTORCH:-$PWD/.cache/libtorch-2.15.0}" LIBTORCH_CXX11_ABI=1
    export LD_LIBRARY_PATH="$LIBTORCH/lib"
    (cd target/release && sha256sum --check kolonka.sha256)
else
    cargo clippy -p kolonka-bridge --offline --locked --all-targets --release -- -D warnings
    cargo build -p kolonka-bridge --offline --locked --release
fi
exe=$CARGO_TARGET_DIR/release/kolonka-bridge
deps=$(ldd "$exe")
if grep -Eiq 'python|kolonka_native|not found' <<<"$deps"; then
    echo 'Unexpected bridge linkage' >&2
    exit 1
fi
if (( $# )); then
    export KOLONKA_TEST_TTS_BIN="$PWD/target/release/kolonka-tts"
    export KOLONKA_TEST_SILERO_PACKAGE="$PWD/.cache/native/ru"
    test -x "$KOLONKA_TEST_TTS_BIN" && test -r "$KOLONKA_TEST_SILERO_PACKAGE/voice.pt" || {
        echo 'Build the native TTS service and prepare the local Silero package first' >&2
        exit 1
    }
    export KOLONKA_ASR_BIN="$PWD/target/release/kolonka-asr"
    export KOLONKA_ASR_LIB="$PWD/.cache/libtorch-2.15.0/lib"
    export KOLONKA_ASR_MODELS="$PWD/.cache/native/giga"
    export KOLONKA_ORT_LIBRARY="$KOLONKA_ASR_LIB/libonnxruntime.so.1.22.0"
    export KOLONKA_BRIDGE_FIXTURES="$PWD/.cache/native/pcm"
    export OMP_NUM_THREADS=2 MKL_NUM_THREADS=2 OPENBLAS_NUM_THREADS=1 CUDA_VISIBLE_DEVICES=''
    test -x "$KOLONKA_ASR_BIN" && test -r "$KOLONKA_ORT_LIBRARY" && test -r "$KOLONKA_BRIDGE_FIXTURES/expected.json" || {
        echo 'Build the ASR worker and prepare the local models and fixtures first' >&2
        exit 1
    }
fi
unshare -mn -- bash -euc '
    mount --make-rprivate /
    mount -t tmpfs -o size=16m tmpfs /run
    ip link set lo up
    for dir in /opt/kolonka/.venv /opt/kolonka/.venv-iot; do
        if [[ -d "$dir" ]]; then mount -t tmpfs -o size=1m tmpfs "$dir"; fi
    done
    if (( $# )); then
        cargo test --locked --offline --release --workspace offline_voice -- --ignored --nocapture --test-threads=1
        (cd target/release && sha256sum --check kolonka.sha256)
    else
        cargo test --locked --offline --release -p kolonka-bridge
    fi
' -- "$@"
sha256sum "$exe"
