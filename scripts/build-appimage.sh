#!/usr/bin/env bash
#
# build-appimage.sh – builds the SmartSteamEmu Linux AppImage.
#
# The script performs the complete release pipeline:
#
#   1. installs the dependencies (npm ci / npm install)
#   2. fetches the SmartSteamEmu Windows payload (loader + emulator DLLs)
#   3. type checks and builds the Electron bundles (main, preload, renderer)
#   4. packages everything into a self contained AppImage
#
# Usage:
#   scripts/build-appimage.sh [options]
#
#   --skip-install     do not run npm install
#   --skip-payload     do not download the SmartSteamEmu binaries
#   --skip-tests       do not run the unit tests
#   --publish          upload the artifact (needs a GH_TOKEN)
#   --clean            remove dist/ and out/ before building
#
# Environment:
#   ELECTRON_MIRROR                 mirror for the Electron binaries
#   ELECTRON_BUILDER_BINARIES_MIRROR mirror for the packaging tools (appimage, fpm)
#   ELECTRON_DIST                   folder that contains electron-v<version>-linux-x64.zip
#   SSE_PAYLOAD_DIR                 use an already extracted SmartSteamEmu tree
#   SSE_PAYLOAD_URL                 download the payload from an URL instead
#
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

SKIP_INSTALL=0
SKIP_PAYLOAD=0
SKIP_TESTS=0
PUBLISH=0
CLEAN=0

for arg in "$@"; do
  case "$arg" in
    --skip-install) SKIP_INSTALL=1 ;;
    --skip-payload) SKIP_PAYLOAD=1 ;;
    --skip-tests)   SKIP_TESTS=1 ;;
    --publish)      PUBLISH=1 ;;
    --clean)        CLEAN=1 ;;
    -h|--help)
      sed -n '2,25p' "$0"
      exit 0 ;;
    *)
      printf 'Unknown option: %s\n' "$arg" >&2
      exit 1 ;;
  esac
done

log()  { printf '\033[38;5;111m▸\033[0m %s\n' "$*"; }
ok()   { printf '\033[38;5;114m✓\033[0m %s\n' "$*"; }
warn() { printf '\033[38;5;214m!\033[0m %s\n' "$*" >&2; }
die()  { printf '\033[38;5;203m✗\033[0m %s\n' "$*" >&2; exit 1; }

command -v node >/dev/null 2>&1 || die "node is required"
command -v npm  >/dev/null 2>&1 || die "npm is required"

NODE_MAJOR="$(node -p 'process.versions.node.split(".")[0]')"
if (( NODE_MAJOR < 18 )); then
  die "Node.js 18 or newer is required (found $(node -v))"
fi

if [[ $CLEAN -eq 1 ]]; then
  log "Cleaning out/ and dist/"
  rm -rf out dist
fi

# --------------------------------------------------------------- 1. dependencies
if [[ $SKIP_INSTALL -eq 0 ]]; then
  log "Installing dependencies"
  if [[ -f package-lock.json ]]; then
    npm ci --no-audit --no-fund
  else
    npm install --no-audit --no-fund
  fi
  ok "Dependencies installed"
fi

# ------------------------------------------------------------------ 2. payload
if [[ $SKIP_PAYLOAD -eq 0 ]]; then
  log "Fetching the SmartSteamEmu payload"
  bash scripts/fetch-sse-payload.sh
  ok "Payload ready"
else
  warn "Skipping the payload – the AppImage will not contain the emulator"
fi

# -------------------------------------------------------------------- 3. build
log "Type checking"
npm run typecheck

if [[ $SKIP_TESTS -eq 0 ]]; then
  log "Running the unit tests"
  npx vitest run
fi

log "Building the Electron bundles"
npm run build
ok "Bundles written to out/"

# ----------------------------------------------------------------- 4. package
log "Packaging the AppImage"
BUILDER_ARGS=(--linux AppImage)
if [[ -n "${ELECTRON_DIST:-}" ]]; then
  # Use a local Electron distribution instead of downloading it.
  BUILDER_ARGS+=("-c.electronDist=$ELECTRON_DIST")
fi
if [[ $PUBLISH -eq 1 ]]; then
  if [[ -z "${GH_TOKEN:-${GITHUB_TOKEN:-}}" ]]; then
    die "--publish needs a GH_TOKEN (or GITHUB_TOKEN) in the environment"
  fi
  BUILDER_ARGS+=(--publish always "-c.publish.provider=github")
else
  # Never let electron-builder publish on its own (it would react to a git tag).
  BUILDER_ARGS+=(--publish never)
fi

# electron-builder downloads the Electron runtime and its packaging tools from
# the GitHub release CDN, which is occasionally flaky – retry a few times
# before giving up.
attempt=1
max_attempts=3
while true; do
  if npx electron-builder "${BUILDER_ARGS[@]}"; then
    break
  fi
  if (( attempt >= max_attempts )); then
    die "electron-builder failed after $attempt attempts"
  fi
  warn "electron-builder failed (attempt $attempt/$max_attempts) – retrying in 15s"
  attempt=$((attempt + 1))
  sleep 15
done

APPIMAGE="$(find dist -maxdepth 1 -name '*.AppImage' -print -quit)"
if [[ -z "$APPIMAGE" ]]; then
  die "electron-builder did not produce an AppImage"
fi

chmod +x "$APPIMAGE"

ok "AppImage built: $APPIMAGE"
printf '\n  Size: %s\n' "$(du -h "$APPIMAGE" | cut -f1)"
printf '  Test it with:  %s --appimage-extract-and-run\n\n' "./$(basename "$APPIMAGE")"
