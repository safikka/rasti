#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${ROOT_DIR}"

CARGO_VERSION="$(grep -m1 '^version' Cargo.toml | sed -E 's/version\s*=\s*"([^"]+)"/\1/')"
VERSION="${1:-${CARGO_VERSION}}"
ARCH="$(uname -m)"
PKG_NAME="rasti-${VERSION}-linux-${ARCH}"
DIST_DIR="${ROOT_DIR}/dist"
STAGE_DIR="${DIST_DIR}/${PKG_NAME}"

echo "============================================================"
echo " Building Rasti Release Package: ${PKG_NAME}"
echo "============================================================"

echo "[1/5] Running unit tests..."
cargo test

echo "[2/5] Compiling optimized release binary..."
cargo build --release
strip "target/release/rasti" || true

echo "[3/5] Assembling package directory structure..."
rm -rf "${STAGE_DIR}"
mkdir -p "${STAGE_DIR}/bin" \
         "${STAGE_DIR}/conf" \
         "${STAGE_DIR}/docker" \
         "${STAGE_DIR}/scripts" \
         "${STAGE_DIR}/seeds" \
         "${STAGE_DIR}/docs" \
         "${STAGE_DIR}/backups"

cp "target/release/rasti" "${STAGE_DIR}/bin/rasti"
cp conf/*.toml "${STAGE_DIR}/conf/"
cp docker/* "${STAGE_DIR}/docker/"
cp scripts/*.sh "${STAGE_DIR}/scripts/"
cp seeds/*.json "${STAGE_DIR}/seeds/"
cp docs/*.md "${STAGE_DIR}/docs/" 2>/dev/null || true
chmod +x "${STAGE_DIR}/bin/rasti" "${STAGE_DIR}/scripts/"*.sh

echo "[4/5] Creating package & md5 checksum..."
cd "${DIST_DIR}"
tar -cvjSf "${PKG_NAME}.tar.bz2" "${PKG_NAME}"
md5sum "${PKG_NAME}.tar.bz2" > "${PKG_NAME}.tar.bz2.md5sum"

echo "[5/5] Done!"
ls -lh "${DIST_DIR}/${PKG_NAME}.tar.bz2" "${DIST_DIR}/${PKG_NAME}.tar.bz2.md5sum"
