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
export PYTHONPATH="$PWD/target/release:$PWD${PYTHONPATH:+:$PYTHONPATH}"
if [[ -d .cache/browsers ]]; then
    export PLAYWRIGHT_BROWSERS_PATH="${PLAYWRIGHT_BROWSERS_PATH:-$PWD/.cache/browsers}"
fi
unset KOLONKA_LIVE_E2E ALICE_CONFIG
(cd target/release && sha256sum --check kolonka.sha256)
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
