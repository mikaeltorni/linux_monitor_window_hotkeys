#!/usr/bin/env bash
# build_gsettings_strv.sh — Build the gsettings-strv Rust binary for installers and CI.
#
# Preference order:
#   1. Local cargo/rustc (PATH or ~/.cargo/bin) — always run incremental
#      `cargo build --release --locked` then install into dist/gsettings-strv.
#   2. Existing fresh dist/gsettings-strv only when cargo is unavailable and sources
#      are not newer than the binary (offline / no-toolchain fallback).
#   3. Docker/Podman rust:1.99.1-bookworm image when cargo is missing.
#   4. Fresh target/release output only when no engine is available.
#
# Usage:
#   bash scripts/build_gsettings_strv.sh           # build into dist/gsettings-strv
#   bash scripts/build_gsettings_strv.sh --print   # print path to binary (build if needed)

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
DIST_DIR="$REPO_ROOT/dist"
DIST_BIN="$DIST_DIR/gsettings-strv"
TARGET_BIN="$REPO_ROOT/target/release/gsettings-strv"
PRINT_ONLY=0
RUST_IMAGE="${MWH_RUST_IMAGE:-rust:1.99.1-bookworm}"

log() { printf '[build_gsettings_strv] %s\n' "$*" >&2; }

# shellcheck source=../.installer-support/rust_build_helpers.sh
source "$REPO_ROOT/.installer-support/rust_build_helpers.sh"

usage() {
  cat >&2 <<'EOF'
Usage: bash scripts/build_gsettings_strv.sh [--print]

Build the gsettings-strv release binary into dist/gsettings-strv.
With --print, also write the absolute binary path to stdout.
EOF
}

while [ $# -gt 0 ]; do
  case "$1" in
    --print) PRINT_ONLY=1; shift ;;
    -h|--help) usage; exit 0 ;;
    *) log "Unknown argument: $1"; usage; exit 1 ;;
  esac
done

# Replace the installed executable only after a complete copy.
# Parameters: $1 - release executable.
# Returns: zero after publication or nonzero on failure.
publish_binary() (
  printf 'publish_binary: source=%s\n' "$1" >&2
  mkdir -p "$DIST_DIR"
  local staged
  staged="$(mktemp "$DIST_DIR/.gsettings-strv.XXXXXXXX")"
  trap 'rm -f -- "$staged"' EXIT
  install -m 0755 "$1" "$staged"
  mv -fT -- "$staged" "$DIST_BIN"
  printf 'publish_binary: return=0\n' >&2
)

# Build and install the helper with local Cargo.
# Parameters: none.
# Returns: zero on success or nonzero on failure.
build_with_cargo() {
  printf "build_with_cargo: parameters=none\n" >&2
  log "Building with local cargo…"
  (
    cd "$REPO_ROOT"
    cargo build --release --locked --bin gsettings-strv >&2
    publish_binary "${CARGO_TARGET_DIR:-target}/release/gsettings-strv"
  )
  local status=$?
  printf "build_with_cargo: return=%s\n" "$status" >&2
  return "$status"
}

# Build and install the helper using a container engine.
# Parameters: $1 - selected container engine.
# Returns: zero after a successful build and installation or nonzero on failure.
build_with_container() {
  printf 'build_with_container: engine=%s\n' "$1" >&2
  local engine="$1"
  log "Building with $engine ($RUST_IMAGE)…"
  mkdir -p "$DIST_DIR" "$REPO_ROOT/target"
  "$engine" run --rm \
    --user "$(id -u):$(id -g)" \
    -e CARGO_HOME=/src/.cargo-container \
    -e CARGO_TARGET_DIR=/src/target \
    -v "$REPO_ROOT:/src:rw" \
    -w /src \
    "$RUST_IMAGE" \
    cargo build --release --locked --bin gsettings-strv >&2
  publish_binary "$TARGET_BIN"
  local status=$?
  printf "build_with_container: return=%s\n" "$status" >&2
  return "$status"
}

# Select the build method and report the installed helper.
# Parameters: none.
# Returns: zero on success or nonzero on failure.
main() {
  printf "main: parameters=none\n" >&2
  local engine newer
  if ensure_cargo_on_path; then
    build_with_cargo
  elif dist_is_fresh; then
    log "Using existing $DIST_BIN (cargo unavailable; sources not newer)"
  elif engine="$(container_engine)"; then
    build_with_container "$engine"
  elif have_binary "$TARGET_BIN"; then
    if ! newer="$(find "$REPO_ROOT/src" "$REPO_ROOT/Cargo.toml" "$REPO_ROOT/Cargo.lock" \
         -type f -newer "$TARGET_BIN" -print -quit)" || [[ -n "$newer" ]]; then
      log "Cannot verify a fresh $TARGET_BIN (install cargo or docker/podman)."
      exit 1
    fi
    log "WARNING: promoting existing $TARGET_BIN without rebuild (no cargo/container)"
    publish_binary "$TARGET_BIN"
  else
    log "Cannot build gsettings-strv: install cargo (rustup or apt install cargo) or docker/podman."
    exit 1
  fi

  if ! have_binary "$DIST_BIN"; then
    log "Build finished but $DIST_BIN is missing or not executable."
    exit 1
  fi

  reclaim_build_artifacts_for_invoker || exit 1

  if [ "$PRINT_ONLY" -eq 1 ]; then
    printf '%s\n' "$DIST_BIN"
  else
    log "Ready: $DIST_BIN"
  fi
  local status=$?
  printf "main: return=%s\n" "$status" >&2
  return "$status"
}

main "$@"
