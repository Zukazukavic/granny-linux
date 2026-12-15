#!/usr/bin/env bash
#
# fetch-sse-payload.sh — obtain the SmartSteamEmu Windows binaries that the
# Linux launcher drives through Wine/Proton.
#
# The binaries are NOT vendored in this repository (they are third-party
# redistributables with their own terms).  This script materialises them into
# resources/smartsteamemu/ so that `scripts/build-appimage.sh` can bake them
# into the AppImage.
#
# Resolution order:
#   1. $SSE_PAYLOAD_DIR      – an already extracted SmartSteamEmu tree
#   2. $SSE_PAYLOAD_ARCHIVE  – a local .zip/.rar containing the tree
#   3. $SSE_PAYLOAD_URL      – a direct download URL (.zip)
#   4. GitHub API mirror     – file-by-file fetch of the 1.4.3 payload
#                              (default; works when release-asset CDNs are
#                              unreachable, e.g. behind a strict proxy)
#
# Environment:
#   SSE_REPO         owner/repo of the mirror  (default: xyzzy121/CreamAPI-GoldbergGUI-SmartSteamEmu)
#   SSE_REF          git ref of the mirror     (default: the default branch of the mirror)
#   SSE_PREFIX       path prefix inside the repo (default: SmartSteamEmu143/SmartSteamEmu)
#   SSE_PAYLOAD_OUT  target directory          (default: resources/smartsteamemu)
#   GITHUB_TOKEN     optional token for API rate limits
#
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT_DIR="${SSE_PAYLOAD_OUT:-$ROOT_DIR/resources/smartsteamemu}"

SSE_REPO="${SSE_REPO:-xyzzy121/CreamAPI-GoldbergGUI-SmartSteamEmu}"
SSE_REF="${SSE_REF:-}"
SSE_PREFIX="${SSE_PREFIX:-SmartSteamEmu143/SmartSteamEmu}"

# Files that make up a working SmartSteamEmu install.
# "<path inside SmartSteamEmu tree>" -> destination relative to OUT_DIR
PAYLOAD_FILES=(
  "SmartSteamLoader.exe|SmartSteamLoader.exe"
  "SmartSteamLoader_x64.exe|SmartSteamLoader_x64.exe"
  "SmartSteamEmu.dll|SmartSteamEmu.dll"
  "SmartSteamEmu64.dll|SmartSteamEmu64.dll"
  "SmartSteamEmu/Common/avatar.png|SmartSteamEmu/Common/avatar.png"
  "SmartSteamEmu/Common/Readme.txt|SmartSteamEmu/Common/Readme.txt"
  "SmartSteamEmu/Plugins/SSEFirewall.dll|SmartSteamEmu/Plugins/SSEFirewall.dll"
  "SmartSteamEmu/Plugins/SSEFirewall64.dll|SmartSteamEmu/Plugins/SSEFirewall64.dll"
  "SmartSteamEmu/Plugins/SSEFirewall.ini|SmartSteamEmu/Plugins/SSEFirewall.ini"
  "SmartSteamEmu/Plugins/SSEOverlay/Language.ini|SmartSteamEmu/Plugins/SSEOverlay/Language.ini"
  "SmartSteamEmu/Plugins/SSEOverlay/message.wav|SmartSteamEmu/Plugins/SSEOverlay/message.wav"
  "SmartSteamEmu/Plugins/SSEOverlay/screenshot.wav|SmartSteamEmu/Plugins/SSEOverlay/screenshot.wav"
  "SmartSteamEmu/Plugins/x64/SSEOverlay.dll|SmartSteamEmu/Plugins/x64/SSEOverlay.dll"
  "SmartSteamEmu/Plugins/x86/SSEOverlay.dll|SmartSteamEmu/Plugins/x86/SSEOverlay.dll"
)

log()  { printf '\033[38;5;111m▸\033[0m %s\n' "$*"; }
warn() { printf '\033[38;5;214m!\033[0m %s\n' "$*" >&2; }
die()  { printf '\033[38;5;203m✗\033[0m %s\n' "$*" >&2; exit 1; }

have() { command -v "$1" >/dev/null 2>&1; }

# Sanity check: the loader and both emulator DLLs must be present, otherwise
# the built AppImage would be a pretty shell around nothing.
verify_payload() {
  local missing=0
  for required in \
    "SmartSteamLoader.exe" \
    "SmartSteamLoader_x64.exe" \
    "SmartSteamEmu.dll" \
    "SmartSteamEmu64.dll"
  do
    if [[ ! -f "$OUT_DIR/$required" ]]; then
      warn "missing payload file: $required"
      missing=1
    fi
  done
  [[ $missing -eq 0 ]] || die "SmartSteamEmu payload is incomplete in $OUT_DIR"
  log "Payload verified: loader + emulator DLLs present"
}

api_headers() {
  # Populates the global AUTH_HEADER array.
  AUTH_HEADER=()
  local token="${GITHUB_TOKEN:-${GH_TOKEN:-}}"
  if [[ -n "$token" ]]; then
    AUTH_HEADER=(-H "Authorization: Bearer ${token}")
  fi
}

# ---------------------------------------------------------------- 1. local dir
if [[ -n "${SSE_PAYLOAD_DIR:-}" ]]; then
  [[ -d "$SSE_PAYLOAD_DIR" ]] || die "SSE_PAYLOAD_DIR does not exist: $SSE_PAYLOAD_DIR"
  log "Using local payload directory: $SSE_PAYLOAD_DIR"
  rm -rf "$OUT_DIR"
  mkdir -p "$OUT_DIR"
  cp -a "$SSE_PAYLOAD_DIR/." "$OUT_DIR/"
  verify_payload
  exit 0
fi

# -------------------------------------------------------------- 2. local archive
if [[ -n "${SSE_PAYLOAD_ARCHIVE:-}" ]]; then
  [[ -f "$SSE_PAYLOAD_ARCHIVE" ]] || die "SSE_PAYLOAD_ARCHIVE not found: $SSE_PAYLOAD_ARCHIVE"
  log "Extracting local archive: $SSE_PAYLOAD_ARCHIVE"
  rm -rf "$OUT_DIR"
  mkdir -p "$OUT_DIR"
  case "$SSE_PAYLOAD_ARCHIVE" in
    *.zip) unzip -q "$SSE_PAYLOAD_ARCHIVE" -d "$OUT_DIR" ;;
    *.rar)
      if have 7z; then 7z x -y -o"$OUT_DIR" "$SSE_PAYLOAD_ARCHIVE" >/dev/null
      elif have unrar; then unrar x -y "$SSE_PAYLOAD_ARCHIVE" "$OUT_DIR" >/dev/null
      else die "Need 7z or unrar to extract .rar archives"; fi ;;
    *) die "Unsupported archive type: $SSE_PAYLOAD_ARCHIVE" ;;
  esac
  # Archives usually contain a nested SmartSteamEmu folder – normalise it.
  if [[ -d "$OUT_DIR/SmartSteamEmu" && ! -f "$OUT_DIR/SmartSteamEmu/SmartSteamLoader.exe" ]]; then
    :
  fi
  nested="$(find "$OUT_DIR" -maxdepth 3 -type d -name SmartSteamEmu | head -n1 || true)"
  if [[ -n "$nested" && ! -f "$OUT_DIR/SmartSteamLoader.exe" ]]; then
    cp -a "$nested/." "$OUT_DIR/"
  fi
  verify_payload
  exit 0
fi

# ------------------------------------------------------------------ 3. direct url
if [[ -n "${SSE_PAYLOAD_URL:-}" ]]; then
  log "Downloading payload: $SSE_PAYLOAD_URL"
  tmp="$(mktemp -d)"
  trap 'rm -rf "$tmp"' EXIT
  curl -fL --retry 3 --progress-bar "$SSE_PAYLOAD_URL" -o "$tmp/payload.zip"
  unzip -q "$tmp/payload.zip" -d "$tmp/x"
  rm -rf "$OUT_DIR"
  mkdir -p "$OUT_DIR"
  nested="$(find "$tmp/x" -maxdepth 3 -type d -name SmartSteamEmu | head -n1 || true)"
  if [[ -n "$nested" ]]; then cp -a "$nested/." "$OUT_DIR/"; else cp -a "$tmp/x/." "$OUT_DIR/"; fi
  verify_payload
  exit 0
fi

# ------------------------------------------------------------- 4. github mirror
log "Fetching SmartSteamEmu payload from $SSE_REPO via the GitHub API"
mkdir -p "$OUT_DIR"

api_headers

if [[ -z "$SSE_REF" ]]; then
  SSE_REF="$(curl -fsSL -H "Accept: application/vnd.github+json" "${AUTH_HEADER[@]}" \
    "https://api.github.com/repos/${SSE_REPO}" \
    | awk -F'"' '/"default_branch"/{print $4; exit}')"
  [[ -n "$SSE_REF" ]] || SSE_REF="main"
  log "Using default branch: $SSE_REF"
fi

api="https://api.github.com/repos/${SSE_REPO}/git/trees/${SSE_REF}?recursive=1"
tree_json="$(mktemp)"
trap 'rm -f "$tree_json"' EXIT

curl -fsSL -H "Accept: application/vnd.github+json" "${AUTH_HEADER[@]}" \
  "$api" -o "$tree_json" || die "Unable to reach the GitHub API for $SSE_REPO"

# Map "<repo path>" -> blob sha for every file we care about.
# The tree of the mirror is parsed with awk so that the build does not need a
# JavaScript runtime.
mapfile -t mirror_entries < <(awk -v prefix="$SSE_PREFIX" '
  /"path":/ {
    line = $0
    sub(/^.*"path": *"/, "", line)
    sub(/".*$/, "", line)
    path = line
    next
  }
  /"sha":/ {
    line = $0
    sub(/^.*"sha": *"/, "", line)
    sub(/".*$/, "", line)
    if (path == "") next
    if (index(path, prefix "/") == 1) {
      print substr(path, length(prefix) + 2) "\t" line
    }
  }
' "$tree_json")

wanted_shas=()
for entry in "${mirror_entries[@]}"; do
  rel="${entry%%$'\t'*}"
  sha="${entry#*$'\t'}"
  for mapping in "${PAYLOAD_FILES[@]}"; do
    src="${mapping%%|*}"
    dest="${mapping##*|}"
    if [[ "$rel" == "$src" ]]; then
      wanted_shas+=("${sha}"$'\t'"${dest}")
      break
    fi
  done
done

if [[ ${#wanted_shas[@]} -eq 0 ]]; then
  die "Mirror $SSE_REPO@$SSE_REF does not contain $SSE_PREFIX (set SSE_PAYLOAD_DIR / SSE_PAYLOAD_ARCHIVE / SSE_PAYLOAD_URL to override)"
fi

for entry in "${wanted_shas[@]}"; do
  sha="${entry%%$'\t'*}"
  dest="${entry#*$'\t'}"
  mkdir -p "$OUT_DIR/$(dirname "$dest")"
  blob_api="https://api.github.com/repos/${SSE_REPO}/git/blobs/${sha}"
  if ! curl -fsSL -H "Accept: application/vnd.github.raw" "${AUTH_HEADER[@]}" \
      "$blob_api" -o "$OUT_DIR/$dest"; then
    die "Failed to download blob $sha for $dest"
  fi
  printf '  \033[38;5;111m✓\033[0m %s (%s)\n' "$dest" "$(du -h "$OUT_DIR/$dest" | cut -f1)"
done

verify_payload
log "Payload ready in $OUT_DIR"
