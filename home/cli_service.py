"""Compatibility launcher for the Rust CLI daemon."""
import os
from pathlib import Path


if __name__ == "__main__":
    executable = Path(__file__).resolve().parents[1] / "bin" / "kolonka-cli"
    os.execv(executable, [str(executable)])
