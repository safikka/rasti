#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${ROOT_DIR}"

COMPOSE_FILE="${ROOT_DIR}/docker/docker-compose.yml"
MONGO_CONTAINER="${RASTI_MONGO_CONTAINER:-rasti-mongo}"

DO_CHECK_DEP=false
DO_UP=false
DO_MIGRATE_DB=false

if [[ "${EUID}" -eq 0 ]]; then
  SUDO=""
else
  if command -v sudo >/dev/null 2>&1; then
    SUDO="sudo"
  else
    echo "[ERROR] This script requires 'sudo' to install missing OS packages and load the SCTP kernel module."
    exit 1
  fi
fi

usage() {
  cat <<EOF
RASTI — Rootless Podman Auto-Provisioner & Installer (Rocky Linux 9.x)

Usage:
  ./tools/install.sh [OPTIONS]

Options:
  -c, --check-dep     Install Podman, podman-compose, lksctp-tools, load SCTP module, disable firewalld & SELinux
  -u, --up            Prepare host directories, build Podman image, and launch rootless containers
  -m, --migrate-db    Initialize 'smlc_resp_db' collections/indexes and upsert seed scenarios
  -a, --all           Run full end-to-end rootless setup (--check-dep -> --up -> --migrate-db) [Default]
  -h, --help          Show this help message
EOF
}

if [[ $# -eq 0 ]]; then
  DO_CHECK_DEP=true
  DO_UP=true
  DO_MIGRATE_DB=true
else
  while [[ $# -gt 0 ]]; do
    case "$1" in
      -c|--check-dep)  DO_CHECK_DEP=true; shift ;;
      -u|--up)         DO_UP=true; shift ;;
      -m|--migrate-db) DO_MIGRATE_DB=true; shift ;;
      -a|--all)        DO_CHECK_DEP=true; DO_UP=true; DO_MIGRATE_DB=true; shift ;;
      -h|--help)       usage; exit 0 ;;
      *)               echo "[ERROR] Unknown option: $1"; usage; exit 1 ;;
    esac
  done
fi

provision_dependencies() {
  echo "============================================================"
  echo " [1/3] Provisioning Host Dependencies & Rootless Podman"
  echo "============================================================"

  # 1. Install Podman, podman-compose & CLI utilities
  local missing_pkgs=()
  for pkg in curl tar gzip bzip2 jq lksctp-tools podman podman-compose; do
    if ! rpm -q "${pkg}" >/dev/null 2>&1; then
      missing_pkgs+=("${pkg}")
    fi
  done

  if [[ ${#missing_pkgs[@]} -gt 0 ]]; then
    echo "  [*] Installing missing packages: ${missing_pkgs[*]}..."
    ${SUDO} dnf install -y epel-release 2>/dev/null || true
    ${SUDO} dnf install -y "${missing_pkgs[@]}"
  else
    echo "  [OK] Base packages (podman, podman-compose, lksctp-tools, curl, jq) are installed."
  fi

  # 2. Load & persist kernel SCTP module (supports any Rocky 9.x kernel without mandatory reboot)
  if lsmod | grep -q '^sctp'; then
    echo "  [OK] Kernel module 'sctp' is loaded."
  else
    echo "  [*] Loading kernel module 'sctp'..."
    if ! ${SUDO} modprobe sctp 2>/dev/null; then
      echo "  [*] Installing kernel-modules-extra for SCTP support..."
      ${SUDO} dnf install -y "kernel-modules-extra-$(uname -r)" 2>/dev/null || ${SUDO} dnf install -y kernel-modules-extra
      echo "sctp" | ${SUDO} tee /etc/modules-load.d/sctp.conf >/dev/null

      if ! ${SUDO} modprobe sctp 2>/dev/null; then
        SCTP_KO="$(find /lib/modules -name 'sctp.ko*' 2>/dev/null | sort -V | tail -n 1)"
        if [[ -n "${SCTP_KO}" ]]; then
          echo "  [*] Loading '${SCTP_KO}' directly into running kernel $(uname -r)..."
          ${SUDO} modprobe libcrc32c 2>/dev/null || true
          ${SUDO} insmod "${SCTP_KO}" 2>/dev/null || true
        fi
      fi

      if ! lsmod | grep -q '^sctp'; then
        echo ""
        echo "  [ACTION REQUIRED] Kernel module 'sctp' could not be live-loaded into $(uname -r)."
        echo "  Please reboot the VM ('sudo reboot') and re-run './tools/install.sh'."
        exit 1
      fi
    fi
    echo "sctp" | ${SUDO} tee /etc/modules-load.d/sctp.conf >/dev/null
    echo "  [OK] Kernel module 'sctp' loaded and persisted."
  fi

  # 3. Enable user lingering so rootless Podman containers persist after logout & auto-start on boot
  if [[ "${EUID}" -ne 0 ]]; then
    ${SUDO} loginctl enable-linger "${USER}" 2>/dev/null || true
    systemctl --user enable --now podman-restart.service 2>/dev/null || true
    echo "  [OK] Rootless Podman user lingering enabled for '${USER}'."
  fi

  # 4. Disable firewalld for frictionless lab SIGTRAN/SCTP networking
  if ${SUDO} systemctl is-active --quiet firewalld 2>/dev/null || ${SUDO} systemctl is-enabled --quiet firewalld 2>/dev/null; then
    echo "  [*] Stopping and disabling firewalld..."
    ${SUDO} systemctl disable --now firewalld >/dev/null 2>&1 || true
    echo "  [OK] firewalld disabled."
  else
    echo "  [OK] firewalld is already inactive/disabled."
  fi

  # 5. Disable SELinux permanently and immediately for frictionless volume mounts
  if command -v getenforce >/dev/null 2>&1; then
    if [[ "$(getenforce)" != "Disabled" ]]; then
      echo "  [*] Disabling SELinux (permissive now, disabled permanently)..."
      ${SUDO} setenforce 0 >/dev/null 2>&1 || true
      if [[ -f /etc/selinux/config ]]; then
        ${SUDO} sed -i 's/^SELINUX=.*/SELINUX=disabled/' /etc/selinux/config
      fi
      echo "  [OK] SELinux disabled."
    else
      echo "  [OK] SELinux is already disabled."
    fi
  fi

  echo ""
}

start_mongo() {
  echo "============================================================"
  echo " [2/4] Starting MongoDB Container"
  echo "============================================================"

  mkdir -p "${ROOT_DIR}/etc/data/mongo" \
           "${ROOT_DIR}/etc/backups" \
           "${ROOT_DIR}/etc/instances/rnc-01/var/log" \
           "${ROOT_DIR}/etc/instances/bsc-01/var/log"

  podman-compose -f "${COMPOSE_FILE}" up -d rasti-mongo

  echo "  [*] Waiting for MongoDB container to become ready..."
  local ready=false
  for _ in $(seq 1 30); do
    if podman exec "${MONGO_CONTAINER}" mongosh --quiet --eval "db.runCommand({ ping: 1 })" >/dev/null 2>&1; then
      ready=true
      break
    fi
    sleep 1
  done

  if [[ "${ready}" == true ]]; then
    echo "  [OK] MongoDB is online and accepting connections."
  else
    echo "  [FAIL] Timed out waiting for MongoDB container '${MONGO_CONTAINER}'."
    exit 1
  fi
  echo ""
}

start_simulators() {
  echo "============================================================"
  echo " [4/4] Building Image & Starting RASTI Simulator Containers"
  echo "============================================================"

  if [[ ! -f "${ROOT_DIR}/bin/rasti" ]]; then
    echo "  [WARN] Pre-built binary 'bin/rasti' not found."
    if [[ -f "${ROOT_DIR}/Cargo.toml" ]] && command -v cargo >/dev/null 2>&1; then
      echo "  [*] Compiling release binary from source..."
      cargo build --release
      mkdir -p "${ROOT_DIR}/bin"
      cp "${ROOT_DIR}/target/release/rasti" "${ROOT_DIR}/bin/rasti"
      strip "${ROOT_DIR}/bin/rasti" || true
    else
      echo "  [FAIL] Missing 'bin/rasti' and Rust toolchain is not installed."
      exit 1
    fi
  fi

  podman-compose -f "${COMPOSE_FILE}" up -d --build
  echo ""
}

migrate_database() {
  echo "============================================================"
  echo " [3/3] Migrating MongoDB Schema & Seeding Scenarios"
  echo "============================================================"

  chmod +x "${ROOT_DIR}/tools/mongo-seed.sh"
  "${ROOT_DIR}/tools/mongo-seed.sh" init
  echo ""
}

if [[ "${DO_CHECK_DEP}" == true ]]; then
  provision_dependencies
fi

if [[ "${DO_UP}" == true ]]; then
  start_mongo
fi

if [[ "${DO_MIGRATE_DB}" == true ]]; then
  migrate_database
fi

if [[ "${DO_UP}" == true ]]; then
  start_simulators
fi

echo "============================================================"
echo " RASTI Rootless Podman Setup Complete!"
echo "============================================================"
podman ps -a

