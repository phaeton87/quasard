#!/usr/bin/env bash
# Isolated parity checks. The bridge must not see the live TorrMon socket.
set -euo pipefail
cd -- "$(dirname -- "$0")/.."
case "$(pwd -P)" in
  /devel/*) ;;
  *) echo "Use a working tree under /devel" >&2; exit 2 ;;
esac
py="${PYO3_PYTHON:-/opt/kolonka/.venv/bin/python}"
export KOLONKA_ORT_LIBRARY="$PWD/.cache/libtorch-2.15.0/lib/libonnxruntime.so.1.22.0"
export PYTHONDONTWRITEBYTECODE=1
export PYTHONPATH="$PWD/target/compat/release:$PWD${PYTHONPATH:+:$PYTHONPATH}"
if [[ -d .cache/browsers ]]; then
    export PLAYWRIGHT_BROWSERS_PATH="${PLAYWRIGHT_BROWSERS_PATH:-$PWD/.cache/browsers}"
fi
unset KOLONKA_LIVE_E2E ALICE_CONFIG
(cd target/release && sha256sum --check kolonka.sha256)
# Reference implementation for legacy test contracts. Neither the release
# workspace nor the installed bridge loads this module.
if [[ -x .cache/cargo/bin/cargo ]]; then
    export CARGO_HOME="$PWD/.cache/cargo" RUSTUP_HOME="$PWD/.cache/rustup"
    export PATH="$CARGO_HOME/bin:$PATH"
fi
export CARGO_TARGET_DIR="$PWD/target/compat" CARGO_BUILD_JOBS=2
export PYO3_BUILD_EXTENSION_MODULE=1 PYO3_PYTHON="$py"
manifest=rust/core/Cargo.toml
cargo fmt --manifest-path "$manifest" --all --check
cargo test --manifest-path "$manifest" --workspace --release --locked
cargo clippy --manifest-path "$manifest" --workspace --all-targets --release --locked -- -D warnings
cargo build --manifest-path "$manifest" --workspace --release --locked
(
    cd "$CARGO_TARGET_DIR/release"
    ln -sfn libkolonka_native.so kolonka_native.so
    sha256sum libkolonka_native.so > compat.sha256
    sha256sum --check compat.sha256
    "$py" -B -c 'import kolonka_native as k; assert k.API_VERSION == 1 and all(callable(getattr(k, name)) for name in ("run", "result_phrase", "focus_deadline"))'
)
scratch=$(mktemp -d /devel/tmp/kolonka-rust-test-XXXXXXXX)
trap 'rmdir -- "$scratch"' EXIT
export TMPDIR="$scratch" HOME="$scratch" XDG_CACHE_HOME="$scratch/cache"
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1
unshare -mn -- bash -euc '
    mount --make-rprivate /
    mount -t tmpfs -o size=16m tmpfs /run
    mount -t tmpfs -o size=384m,mode=0700 tmpfs "$TMPDIR"
    ip link set lo up
    export KOLONKA_ENGINE=rust
    (cd home && /opt/kolonka/.venv-iot/bin/python -B -m unittest test_vacuum_service)
    "$1" tools/test_transport_contract.py
    "$1" tools/test_proxy_contract.py
    "$1" -m pytest -p no:cacheprovider -q tests
    KOLONKA_ENGINE=python "$1" -m pytest -p no:cacheprovider -q tests
' -- "$py"
