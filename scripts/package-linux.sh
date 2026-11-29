#!/usr/bin/env bash
set -euo pipefail

# Packages Glow Reading into a self-contained Linux x64/arm64 .tar.gz archive + SHA-256 checksum.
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

if [[ "${SKIP_BUILD:-0}" != "1" ]]; then
  (cd web && npm ci --no-fund && npm run build)
  cargo build --release --locked -p glow-reading
fi

DIST_DIR="$ROOT_DIR/dist"
PKG_NAME="glow-reading-${VERSION}-linux-${ARCH_LABEL}"
STAGE_DIR="$DIST_DIR/$PKG_NAME"
ARCHIVE_PATH="$DIST_DIR/${PKG_NAME}.tar.gz"

rm -rf "$STAGE_DIR" "$ARCHIVE_PATH" "${ARCHIVE_PATH}.sha256"
mkdir -p "$STAGE_DIR/assets" "$STAGE_DIR/docs"

cp target/release/glow-reading "$STAGE_DIR/glow-reading"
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
Icon=glow-icon
Terminal=false
Type=Application
Categories=Office;Education;Literature;
EOF

tar -C "$DIST_DIR" -czf "$ARCHIVE_PATH" "$PKG_NAME"
sha256sum "$ARCHIVE_PATH" | awk '{print toupper($1)}' > "${ARCHIVE_PATH}.sha256"
echo "Packaged: $ARCHIVE_PATH"
