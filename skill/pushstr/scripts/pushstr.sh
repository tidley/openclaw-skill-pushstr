#!/usr/bin/env bash
set -euo pipefail

# Wrapper for the bundled Pushstr Rust CLI.
# Requires: rust toolchain (cargo) available in PATH.
# Requires env: PUSHSTR_NSEC (nsec...) unless --nsec is passed through.

SKILL_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
RUST_DIR="$SKILL_DIR/assets/pushstr_rust"
BIN_PATH="$RUST_DIR/target/release/pushstr"

build_if_needed() {
  if [[ -x "$BIN_PATH" ]]; then
    return 0
  fi
  echo "[pushstr-skill] building pushstr CLI (release)…" >&2
  source "$HOME/.cargo/env" 2>/dev/null || true
  (cd "$RUST_DIR" && cargo build --release --bin pushstr)
}

build_if_needed

exec "$BIN_PATH" "$@"
