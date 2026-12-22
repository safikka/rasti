#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${ROOT_DIR}"

COMPOSE_FILE="${ROOT_DIR}/docker/docker-compose.yml"

REMOVE_IMAGE=false
PURGE_DATA=false
AUTO_YES=false

usage() {
  cat <<EOF
RASTI — Rootless Podman Teardown & Cleanup Script

Usage:
  ./tools/uninstall.sh [OPTIONS]

Options:
  -i, --with-image    Also remove local RASTI Podman image(s)
  -p, --purge-data    Full reset: delete MongoDB data volume (etc/data/mongo) and instance logs
  -y, --yes           Skip interactive confirmation prompt when using --purge-data
  -h, --help          Show this help message
EOF
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    -i|--with-image) REMOVE_IMAGE=true; shift ;;
    -p|--purge-data) PURGE_DATA=true; shift ;;
    -y|--yes)        AUTO_YES=true; shift ;;
    -h|--help)       usage; exit 0 ;;
    *)               echo "[ERROR] Unknown option: $1"; usage; exit 1 ;;
  esac
done

echo "============================================================"
echo " RASTI — Stopping & Removing Rootless Containers"
echo "============================================================"

if [[ "${PURGE_DATA}" == true && "${AUTO_YES}" == false ]]; then
  read -r -p "[WARN] This will permanently delete 'etc/data/mongo' and 'etc/instances/*/var/log'. Continue? [y/N] " reply
  if [[ ! "${reply}" =~ ^[Yy]$ ]]; then
    echo "Aborted."
    exit 0
  fi
fi

if [[ -f "${COMPOSE_FILE}" ]] && command -v podman-compose >/dev/null 2>&1; then
  echo "[*] Stopping and removing containers..."
  podman-compose -f "${COMPOSE_FILE}" down
else
  podman rm -f rasti-rnc-01 rasti-bsc-01 rasti-mongo 2>/dev/null || true
fi

if [[ "${REMOVE_IMAGE}" == true ]]; then
  echo "[*] Removing local RASTI Podman image(s)..."
  podman images --format '{{.Repository}}:{{.Tag}}' | grep '/rasti:' | xargs -r podman rmi -f || true
fi

if [[ "${PURGE_DATA}" == true ]]; then
  echo "[*] Purging persistent MongoDB data and instance logs..."
  podman unshare rm -rf "${ROOT_DIR}/etc/data/mongo" "${ROOT_DIR}/etc/instances"/*/var/log/* 2>/dev/null || \
    rm -rf "${ROOT_DIR}/etc/data/mongo" "${ROOT_DIR}/etc/instances"/*/var/log/*
  echo "[OK] Persistent data and logs purged (etc/backups/ preserved)."
fi

echo "============================================================"
echo " RASTI Teardown Complete!"
echo "============================================================"
