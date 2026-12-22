#!/usr/bin/env bash
set -euo pipefail

UTIL_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "${UTIL_DIR}/.." && pwd)"
cd "${ROOT_DIR}"

CARGO_VERSION="$(grep -m1 '^version' Cargo.toml | sed -E 's/version\s*=\s*"([^"]+)"/\1/')"
VERSION="${1:-${CARGO_VERSION}}"
PKG_NAME="rasti-${VERSION}"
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
         "${STAGE_DIR}/db" \
         "${STAGE_DIR}/docker" \
         "${STAGE_DIR}/docs" \
         "${STAGE_DIR}/tools" \
         "${STAGE_DIR}/etc/backups" \
         "${STAGE_DIR}/etc/data/mongo" \
         "${STAGE_DIR}/etc/instances/rnc-01/var/log" \
         "${STAGE_DIR}/etc/instances/bsc-01/var/log"

cp "target/release/rasti" "${STAGE_DIR}/bin/rasti"
cp "${UTIL_DIR}/conf/"*.toml "${STAGE_DIR}/conf/"
cp "${UTIL_DIR}/db/"*.json "${STAGE_DIR}/db/"
cp "${UTIL_DIR}/docker/"* "${STAGE_DIR}/docker/"
cp "${UTIL_DIR}/tools/"*.sh "${STAGE_DIR}/tools/"
cp "${ROOT_DIR}/docs/"*.md "${STAGE_DIR}/docs/" 2>/dev/null || true
chmod +x "${STAGE_DIR}/bin/rasti" "${STAGE_DIR}/tools/"*.sh

echo "[4/5] Creating package & md5 checksum..."
cd "${DIST_DIR}"
tar -cvjSf "${PKG_NAME}.tar.bz2" "${PKG_NAME}"
md5sum "${PKG_NAME}.tar.bz2" > "${PKG_NAME}.tar.bz2.md5sum"

echo "[5/5] Done!"
ls -lh "${DIST_DIR}/${PKG_NAME}.tar.bz2" "${DIST_DIR}/${PKG_NAME}.tar.bz2.md5sum"
