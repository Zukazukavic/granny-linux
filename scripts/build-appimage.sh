#!/usr/bin/env bash
#
# build-appimage.sh – builds the SmartSteamEmu Linux AppImage.
#
# The script performs the complete release pipeline:
#
#   1. builds the Rust launcher (cargo build --release)
#   2. runs the unit tests (cargo test)
#   3. fetches the SmartSteamEmu Windows payload (loader + emulator DLLs)
#   4. packages everything into a self contained AppImage
#
# Usage:
#   scripts/build-appimage.sh [options]
#
#   --skip-install     do not run cargo fetch
#   --skip-payload     do not download the SmartSteamEmu binaries
#   --skip-tests       do not run the unit tests
#   --publish          upload the artifact (needs a GH_TOKEN)
#   --clean            remove target/ and dist/ before building
#
# Environment:
#   CARGO               cargo executable (default: cargo)
#   SSE_PAYLOAD_DIR     use an already extracted SmartSteamEmu tree
#   SSE_PAYLOAD_URL     download the payload from an URL instead
#   APPIMAGETOOL        path of an appimagetool binary (default: downloaded)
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
      exit 0
      ;;
    *)
      printf 'Unknown option: %s\n' "$arg" >&2
      exit 1
      ;;
  esac
done

log()  { printf '\033[38;5;111m▸\033[0m %s\n' "$*"; }
ok()   { printf '\033[38;5;114m✓\033[0m %s\n' "$*"; }
warn() { printf '\033[38;5;214m!\033[0m %s\n' "$*" >&2; }
die()  { printf '\033[38;5;203m✗\033[0m %s\n' "$*" >&2; exit 1; }

CARGO="${CARGO:-cargo}"
command -v "$CARGO" >/dev/null 2>&1 || die "cargo is required (https://rustup.rs)"

APP_NAME="smartsteamemu-linux"
APP_DIR="$ROOT_DIR/build/AppDir"
DIST_DIR="$ROOT_DIR/dist"
APPIMAGE_NAME="SmartSteamEmu-Linux-x86_64.AppImage"

if [[ $CLEAN -eq 1 ]]; then
  log "Cleaning build/ and dist/"
  rm -rf build dist
fi

# --------------------------------------------------------------- 1. dependencies
if [[ $SKIP_INSTALL -eq 0 ]]; then
  log "Fetching the Rust dependencies"
  "$CARGO" fetch --locked || "$CARGO" fetch
  ok "Dependencies fetched"
fi

# -------------------------------------------------------------------- 2. tests
if [[ $SKIP_TESTS -eq 0 ]]; then
  log "Running the unit tests"
  "$CARGO" test --all-targets
  ok "Tests passed"
fi

# -------------------------------------------------------------------- 3. build
log "Building the release binary"
"$CARGO" build --release
BINARY="$ROOT_DIR/target/release/$APP_NAME"
[[ -x "$BINARY" ]] || die "cargo did not produce $BINARY"
ok "Binary written to $BINARY"

# ------------------------------------------------------------------ 4. payload
if [[ $SKIP_PAYLOAD -eq 0 ]]; then
  log "Fetching the SmartSteamEmu payload"
  bash scripts/fetch-sse-payload.sh
  ok "Payload ready"
else
  warn "Skipping the payload – the AppImage will not contain the emulator"
fi

# ---------------------------------------------------------------- 5. app image
log "Assembling the AppDir"
rm -rf "$APP_DIR"
mkdir -p "$APP_DIR/usr/bin" "$APP_DIR/usr/lib" "$APP_DIR/usr/share/smartsteamemu-linux/resources"

install -m 0755 "$BINARY" "$APP_DIR/usr/bin/$APP_NAME"

if [[ -d "$ROOT_DIR/resources/smartsteamemu" ]]; then
  mkdir -p "$APP_DIR/usr/share/smartsteamemu-linux/resources/smartsteamemu"
  cp -a "$ROOT_DIR/resources/smartsteamemu/." \
        "$APP_DIR/usr/share/smartsteamemu-linux/resources/smartsteamemu/"
fi

if [[ -f "$ROOT_DIR/resources/icon.png" ]]; then
  install -m 0644 "$ROOT_DIR/resources/icon.png" "$APP_DIR/$APP_NAME.png"
  mkdir -p "$APP_DIR/usr/share/icons/hicolor/512x512/apps"
  install -m 0644 "$ROOT_DIR/resources/icon.png" \
    "$APP_DIR/usr/share/icons/hicolor/512x512/apps/$APP_NAME.png"
fi

cat > "$APP_DIR/$APP_NAME.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=SmartSteamEmu
Comment=Native Linux launcher for the SmartSteamEmu Windows binaries
Exec=$APP_NAME
Icon=$APP_NAME
Categories=Game;Utility;
Terminal=false
StartupNotify=true
DESKTOP

cat > "$APP_DIR/AppRun" <<APPRUN
#!/bin/sh
# The entry point of the AppImage.
HERE="\$(dirname "\$(readlink -f "\${0}")")"
export APPDIR="\$HERE"
# The bundled libraries are found through the library path – the libraries
# that are loaded at runtime with `dlopen` are not covered by the rpath of
# the binary.
export LD_LIBRARY_PATH="\$HERE/usr/lib\${LD_LIBRARY_PATH:+:\$LD_LIBRARY_PATH}"
exec "\$HERE/usr/bin/$APP_NAME" "\$@"
APPRUN
chmod +x "$APP_DIR/AppRun"

# Bundle the shared libraries of the launcher so that the image runs on a
# minimal system.
log "Collecting the shared libraries"

copy_lib() {
  local lib="$1" name
  [[ -f "$lib" ]] || return 0
  name="$(basename "$lib")"
  [[ -e "$APP_DIR/usr/lib/$name" ]] && return 0
  cp -L "$lib" "$APP_DIR/usr/lib/$name" 2>/dev/null || true
}

if command -v ldd >/dev/null 2>&1; then
  while IFS= read -r lib; do
    # The C library and the graphics drivers of the host are never bundled:
    # a copy of glibc next to the binary breaks the loader of every other
    # distribution, and a bundled libGL does not match the drivers of the
    # host.
    case "$(basename "$lib")" in
      libc.so.*|libm.so.*|libdl.so.*|libpthread.so.*|librt.so.*|libutil.so.*|\
      libresolv.so.*|libcrypt.so.*|libanl.so.*|libnsl.so.*|ld-linux*|\
      libgcc_s.so.*|libGL.so.*|libGLX.so.*|libGLdispatch.so.*|libEGL.so.*|\
      libOpenGL.so.*|libvulkan.so.*)
        continue
        ;;
    esac
    copy_lib "$lib"
  done < <(ldd "$APP_DIR/usr/bin/$APP_NAME" 2>/dev/null | awk '{print $3}' | grep '^/' | sort -u)
fi

# The windowing system of the interface loads these libraries at runtime with
# `dlopen` – they never show up in the output of `ldd` and would be missing
# on a system that does not have them installed.  Without them the launcher
# panics before the first window is opened.
#
# The list is the one of the windowing system of Slint (winit):
#   X11      libX11, libX11-xcb, libxcb, libXcursor, libXi, libxkbcommon,
#            libxkbcommon-x11
#   Wayland  libwayland-client, libwayland-egl, libxkbcommon
for name in \
  libX11.so.6 libX11-xcb.so.1 libxcb.so.1 libXcursor.so.1 libXi.so.6 \
  libxkbcommon.so.0 libxkbcommon-x11.so.0 \
  libwayland-client.so.0 libwayland-egl.so.1 \
  libudev.so.1 libdbus-1.so.3
do
  found="$(ldconfig -p 2>/dev/null | awk -v n="$name" '$1 == n { print $NF; exit }')"
  if [[ -z "$found" ]]; then
    found="$(find /usr/lib /lib -name "$name" -type f 2>/dev/null | head -n 1)"
  fi
  [[ -n "$found" ]] && copy_lib "$found"
done

if command -v patchelf >/dev/null 2>&1; then
  patchelf --set-rpath '$ORIGIN/../lib' "$APP_DIR/usr/bin/$APP_NAME" || true
else
  warn "patchelf is not installed – the shared libraries are not relinked"
fi

APPIMAGETOOL="${APPIMAGETOOL:-$ROOT_DIR/build/appimagetool}"
if [[ ! -x "$APPIMAGETOOL" ]]; then
  log "Downloading appimagetool"
  mkdir -p "$ROOT_DIR/build"
  curl -fL --retry 3 --progress-bar \
    "https://github.com/AppImage/AppImageKit/releases/download/continuous/appimagetool-x86_64.AppImage" \
    -o "$APPIMAGETOOL"
  chmod +x "$APPIMAGETOOL"
fi

mkdir -p "$DIST_DIR"
log "Building the AppImage"
# appimagetool is an AppImage itself – without FUSE it has to extract itself.
APPIMAGE_EXTRACT_AND_RUN=1 "$APPIMAGETOOL" --no-appstream "$APP_DIR" "$DIST_DIR/$APPIMAGE_NAME"

APPIMAGE="$DIST_DIR/$APPIMAGE_NAME"
[[ -f "$APPIMAGE" ]] || die "appimagetool did not produce an AppImage"
chmod +x "$APPIMAGE"

# --------------------------------------------------------------- 6. publishing
if [[ $PUBLISH -eq 1 ]]; then
  if [[ -z "${GH_TOKEN:-${GITHUB_TOKEN:-}}" ]]; then
    die "--publish needs a GH_TOKEN (or GITHUB_TOKEN) in the environment"
  fi
  log "Uploading the artifact"
  gh release upload "${TAG:-}" "$APPIMAGE" --clobber || true
fi

ok "AppImage built: $APPIMAGE"
printf '\n  Size: %s\n' "$(du -h "$APPIMAGE" | cut -f1)"
printf '  Test it with:  %s --appimage-extract-and-run\n\n' "./$(basename "$APPIMAGE")"
