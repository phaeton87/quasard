#!/usr/bin/env bash
# Run in the development tree. Never build or install from the live directory.
set -euo pipefail
cd -- "$(dirname -- "$0")/.."
case "$(pwd -P)" in
  /devel/*) ;;
  *) echo "Use a working tree under /devel" >&2; exit 2 ;;
esac
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
export CARGO_TARGET_DIR="$PWD/target"
export LIBTORCH="${LIBTORCH:-$PWD/.cache/libtorch-2.15.0}"
export LD_LIBRARY_PATH="$LIBTORCH/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
export LIBTORCH_CXX11_ABI=1
if [[ -x .cache/cargo/bin/cargo ]]; then
    export CARGO_HOME="$PWD/.cache/cargo" RUSTUP_HOME="$PWD/.cache/rustup"
    export PATH="$CARGO_HOME/bin:$PATH"
fi
mkdir -p .cache/tmp
export TMPDIR="$PWD/.cache/tmp"
cargo fmt --all --check
# This includes tests, build dependencies and every member of the deployable workspace.
tree=$(cargo tree --workspace --locked --prefix none)
if grep -Ei '^(pyo3|cpython|python|kolonka-(interop|bridge-compat|native))' <<<"$tree"; then
    echo "Python dependency in standalone Rust code" >&2
    exit 1
fi
cargo test --workspace --release --locked
cargo clippy --workspace --all-targets --release --locked -- -D warnings
cargo build --workspace --release --locked
cd target/release
sha256sum kolonka-bridge kolonka-proxy kolonka-cli kolonka-wake kolonka-tts kolonka-asr kolonka-vad kolonka-vacuum kolonka-liveness > kolonka.sha256
sha256sum --check kolonka.sha256
