#!/usr/bin/env bash
# Verify local builds promote the executable from Cargo's configured directory.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
fixture="$(mktemp -d)"
trap 'rm -rf -- "$fixture"' EXIT
mkdir -p "$fixture/repo/scripts" "$fixture/bin"
cp "$root/scripts/build_gsettings_strv.sh" "$fixture/repo/scripts/"
mkdir -p "$fixture/repo/.installer-support"
cp "$root/.installer-support/rust_build_helpers.sh" "$fixture/repo/.installer-support/"
cat > "$fixture/bin/cargo" <<'CARGO'
#!/usr/bin/env bash
set -euo pipefail
target="${CARGO_TARGET_DIR:-target}"
mkdir -p "$target/release"
printf '#!/bin/sh\nexit 0\n' > "$target/release/gsettings-strv"
chmod +x "$target/release/gsettings-strv"
CARGO
chmod +x "$fixture/bin/cargo"

for target in "$fixture/external target" 'relative target' target; do
  rm -f -- "$fixture/repo/dist/gsettings-strv"
  result="$(HOME="$fixture" PATH="$fixture/bin:$PATH" CARGO_TARGET_DIR="$target" \
    bash "$fixture/repo/scripts/build_gsettings_strv.sh" --print)"
  test "$result" = "$fixture/repo/dist/gsettings-strv"
  test -x "$result"
done
printf '%s\n' 'PASS: monitor window hotkeys build promotes the binary from Cargo target directories'

# Limit tool discovery to the fixture, even on hosts with Cargo and Docker.
rm "$fixture/bin/cargo"
for tool in bash dirname find head grep id mkdir install mktemp mv rm chmod; do
  ln -s "$(command -v "$tool")" "$fixture/bin/$tool"
done
repo="$fixture/repo"
mkdir -p "$repo/src"
touch "$repo/Cargo.toml" "$repo/Cargo.lock" "$repo/src/main.rs"
dist="$repo/dist/gsettings-strv"
binary="$repo/target/release/gsettings-strv"
for scenario in failed-stale failed-fresh install-error success offline-stale offline-fresh; do
  printf 'Checking %s\n' "$scenario"
  printf 'original\n' > "$dist"
  printf 'cached\n' > "$binary"
  chmod +x "$dist" "$binary"
  touch -t 200001010000 "$dist"
  case "$scenario" in
    *-stale) touch -t 200001010000 "$binary" ;;
  esac
  rm -f "$fixture/bin/docker" "$fixture/bin/install"
  ln -s "$(command -v install)" "$fixture/bin/install"
  if [[ "$scenario" != offline-* ]]; then
    cat > "$fixture/bin/docker" <<'DOCKER'
#!/bin/bash
echo "container progress"
[[ "$SCENARIO" != failed-* ]] || exit 23
printf 'built\n' > "$BINARY"
DOCKER
    chmod +x "$fixture/bin/docker"
  fi
  if [[ "$scenario" == install-error ]]; then
    rm "$fixture/bin/install"
    cat > "$fixture/bin/install" <<'INSTALL'
#!/bin/bash
printf 'partial\n' > "${!#}"
exit 24
INSTALL
    chmod +x "$fixture/bin/install"
  fi
  status=0
  result="$(HOME="$fixture" PATH="$fixture/bin" BINARY="$binary" SCENARIO="$scenario" \
    bash "$repo/scripts/build_gsettings_strv.sh" --print)" || status=$?
  case "$scenario" in
    success|offline-fresh)
      [[ "$status" == 0 && "$result" == "$dist" && -x "$dist" ]]
      expected=built
      [[ "$scenario" != offline-fresh ]] || expected=cached
      [[ "$(<"$dist")" == "$expected" ]] ;;
    *)
      [[ "$status" != 0 && -z "$result" && "$(<"$dist")" == original ]] ;;
  esac
done
