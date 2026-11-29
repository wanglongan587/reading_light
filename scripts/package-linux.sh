#!/usr/bin/env bash
set -euo pipefail

# Packages Glow Reading for Linux into BOTH:
#   1. A Debian/Ubuntu native installer (.deb + .sha256) via dpkg-deb
#   2. A self-contained portable tarball (.tar.gz + .sha256)
# Optional env vars:
#   GLOW_LINUX_ARCH   architecture label (defaults to x64 on x86_64, arm64 on aarch64)
#   SKIP_BUILD=1      reuse already compiled release binary

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

VERSION="$(python3 -c 'import tomllib, pathlib; print(tomllib.loads(pathlib.Path("Cargo.toml").read_text())["workspace"]["package"]["version"])')"
RAW_ARCH="$(uname -m)"
if [[ -n "${GLOW_LINUX_ARCH:-}" ]]; then
  ARCH_LABEL="$GLOW_LINUX_ARCH"
elif [[ "$RAW_ARCH" == "x86_64" ]]; then
  ARCH_LABEL="x64"
elif [[ "$RAW_ARCH" == "aarch64" || "$RAW_ARCH" == "arm64" ]]; then
  ARCH_LABEL="arm64"
else
  ARCH_LABEL="$RAW_ARCH"
fi

case "$ARCH_LABEL" in
  x64|x86_64|amd64) DEB_ARCH="amd64" ;;
  arm64|aarch64)    DEB_ARCH="arm64" ;;
  *)                DEB_ARCH="$ARCH_LABEL" ;;
esac

if [[ "${SKIP_BUILD:-0}" != "1" ]]; then
  (cd web && npm ci --no-fund && npm run build)
  cargo build --release --locked -p glow-reading
fi

BIN_PATH="${GLOW_BIN_PATH:-target/release/glow-reading}"
DIST_DIR="$ROOT_DIR/dist"
PKG_NAME="glow-reading-${VERSION}-linux-${ARCH_LABEL}"
STAGE_DIR="$DIST_DIR/$PKG_NAME"
ARCHIVE_PATH="$DIST_DIR/${PKG_NAME}.tar.gz"

rm -rf "$STAGE_DIR" "$ARCHIVE_PATH" "${ARCHIVE_PATH}.sha256"
mkdir -p "$STAGE_DIR/assets" "$STAGE_DIR/docs"

cp "$BIN_PATH" "$STAGE_DIR/glow-reading"
chmod +x "$STAGE_DIR/glow-reading"
cp README.md CHANGELOG.md LICENSE THIRD_PARTY_NOTICES.md "$STAGE_DIR/"
cp assets/SOURCES.md assets/quotes.json assets/glow-icon.png "$STAGE_DIR/assets/"
cp docs/ROADMAP.md docs/TRYOUT.md docs/VALIDATION.md "$STAGE_DIR/docs/"

cat > "$STAGE_DIR/glow-reading.desktop" <<EOF
[Desktop Entry]
Name=微光阅读 (Glow Reading)
GenericName=Local-First Healing Reader
Comment=A quiet local-first desktop reader with natural soundscapes and zero-knowledge E2EE sync
Exec=glow-reading
Icon=glow-reading
Terminal=false
Type=Application
Categories=Office;Education;Literature;
EOF

tar -C "$DIST_DIR" -czf "$ARCHIVE_PATH" "$PKG_NAME"
sha256sum "$ARCHIVE_PATH" | awk '{print toupper($1)}' > "${ARCHIVE_PATH}.sha256"
echo "Packaged tarball: $ARCHIVE_PATH"

# Build native Debian/Ubuntu .deb installer package
if command -v dpkg-deb >/dev/null 2>&1; then
  DEB_STAGE="$DIST_DIR/deb-${DEB_ARCH}"
  DEB_PATH="$DIST_DIR/glow-reading_${VERSION}_${DEB_ARCH}.deb"
  rm -rf "$DEB_STAGE" "$DEB_PATH" "${DEB_PATH}.sha256"
  mkdir -p \
    "$DEB_STAGE/DEBIAN" \
    "$DEB_STAGE/usr/bin" \
    "$DEB_STAGE/usr/share/applications" \
    "$DEB_STAGE/usr/share/icons/hicolor/256x256/apps" \
    "$DEB_STAGE/usr/share/doc/glow-reading"

  cp "$BIN_PATH" "$DEB_STAGE/usr/bin/glow-reading"
  chmod 0755 "$DEB_STAGE/usr/bin/glow-reading"
  cp assets/glow-icon.png "$DEB_STAGE/usr/share/icons/hicolor/256x256/apps/glow-reading.png"
  cp README.md CHANGELOG.md LICENSE THIRD_PARTY_NOTICES.md "$DEB_STAGE/usr/share/doc/glow-reading/"

  cat > "$DEB_STAGE/usr/share/applications/glow-reading.desktop" <<EOF
[Desktop Entry]
Name=微光阅读 (Glow Reading)
GenericName=Local-First Healing Reader
Comment=A quiet local-first desktop reader with natural soundscapes and zero-knowledge E2EE sync
Exec=/usr/bin/glow-reading %U
Icon=glow-reading
Terminal=false
Type=Application
Categories=Office;Education;Literature;
EOF

  INSTALLED_KB="$(du -sk "$DEB_STAGE/usr" | awk '{print $1}')"
  cat > "$DEB_STAGE/DEBIAN/control" <<EOF
Package: glow-reading
Version: ${VERSION}
Section: utils
Priority: optional
Architecture: ${DEB_ARCH}
Installed-Size: ${INSTALLED_KB}
Maintainer: Glow Reading Studio <https://github.com/wanglongan587/reading_light>
Depends: libwebkit2gtk-4.1-0, libgtk-3-0, libasound2t64 | libasound2, libvulkan1
Description: 微光阅读 (Glow Reading) - Local-First Healing Desktop Reader
 A quiet, local-first desktop reading sanctuary built with Rust and GPUI.
 Supports EPUB, TXT, Markdown, HTML, DOCX, and PDF reflow, natural soundscapes,
 SQLite + FTS5 memory search, and Zero-Knowledge AES-256-GCM E2EE sync.
EOF

  dpkg-deb --build --root-owner-group "$DEB_STAGE" "$DEB_PATH"
  sha256sum "$DEB_PATH" | awk '{print toupper($1)}' > "${DEB_PATH}.sha256"
  rm -rf "$DEB_STAGE"
  echo "Packaged installer: $DEB_PATH"
else
  echo "ERROR: dpkg-deb not found; cannot build Linux .deb installer." >&2
  exit 1
fi
