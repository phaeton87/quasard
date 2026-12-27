#!/usr/bin/env bash
# Run in the development tree. Never build or install from the live directory.
set -euo pipefail
cd -- "$(dirname -- "$0")/.."
case "$(pwd -P)" in
  /devel/*) ;;
  *) echo "Use a working tree under /devel" >&2; exit 2 ;;
esac
export PYO3_PYTHON="${PYO3_PYTHON:-/opt/kolonka/.venv/bin/python}"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
export CARGO_TARGET_DIR="$PWD/target"
if [[ -x .cache/cargo/bin/cargo ]]; then
    export CARGO_HOME="$PWD/.cache/cargo" RUSTUP_HOME="$PWD/.cache/rustup"
    export PATH="$CARGO_HOME/bin:$PATH"
fi
mkdir -p .cache/tmp
export TMPDIR="$PWD/.cache/tmp"
# Keep one ABI3 build across lint, tests and the deployed extension.
export PYO3_BUILD_EXTENSION_MODULE=1
cargo fmt --all --check
cargo test --workspace --release --locked
cargo clippy --workspace --all-targets --release --locked -- -D warnings
cargo build --workspace --release --locked
cd target/release
ln -sfn libkolonka_native.so kolonka_native.so
"$PYO3_PYTHON" -B -c 'import kolonka_native as k; assert k.API_VERSION == 1 and all(callable(getattr(k, name)) for name in ("run", "result_phrase", "focus_deadline"))'
sha256sum libkolonka_native.so kolonka-proxy kolonka-cli > kolonka.sha256
sha256sum --check kolonka.sha256
