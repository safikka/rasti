#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
RNC_COUNT="${1:-10}"
BSC_COUNT="${2:-10}"
OUT_COMPOSE="${ROOT_DIR}/docker/docker-compose.scaled.yml"

cat > "${OUT_COMPOSE}" <<'EOF'
services:
  rasti-mongo:
    image: mongo:7.0
    container_name: rasti-mongo
    restart: unless-stopped
    network_mode: host
    volumes:
      - ../data/mongo:/data/db
      - ../seeds:/seeds:ro
      - ../backups:/backups
    command: ["mongod", "--bind_ip", "127.0.0.1", "--port", "27017"]
EOF

for i in $(seq -f "%02g" 1 "${RNC_COUNT}"); do
  idx=$((10#$i))
  mkdir -p "${ROOT_DIR}/instances/rnc-${i}/var/log"
  http_port=$((4000 + idx))
  sctp_port=$((29050 + idx))
  opc=$((1000 + idx))

  cat >> "${OUT_COMPOSE}" <<EOF

  rnc-${i}:
    image: rasti:\${RASTI_VERSION:-0.1.0}
    container_name: rasti-rnc-${i}
    restart: unless-stopped
    network_mode: host
    cap_add:
      - NET_ADMIN
      - NET_RAW
    depends_on:
      - rasti-mongo
    environment:
      RASTI_NODE_NAME: "RNC-SIM-${i}"
      RASTI_OPC: "${opc}"
      RASTI_HTTP_URI: "0.0.0.0:${http_port}"
      RASTI_MONGO_URI: "mongodb://127.0.0.1:27017"
      RASTI_LINK_1_LOCAL_PORT: "${sctp_port}"
      RUST_LOG: "info,rasti=debug"
    volumes:
      - ../conf/rasti.rnc.toml:/opt/rasti/conf/rasti.toml:ro
      - ../instances/rnc-${i}/var/log:/opt/rasti/var/log
EOF
done

for i in $(seq -f "%02g" 1 "${BSC_COUNT}"); do
  idx=$((10#$i))
  mkdir -p "${ROOT_DIR}/instances/bsc-${i}/var/log"
  http_port=$((4100 + idx))
  sctp_port=$((29150 + idx))
  opc=$((2000 + idx))

  cat >> "${OUT_COMPOSE}" <<EOF

  bsc-${i}:
    image: rasti:\${RASTI_VERSION:-0.1.0}
    container_name: rasti-bsc-${i}
    restart: unless-stopped
    network_mode: host
    cap_add:
      - NET_ADMIN
      - NET_RAW
    depends_on:
      - rasti-mongo
    environment:
      RASTI_NODE_NAME: "BSC-SIM-${i}"
      RASTI_OPC: "${opc}"
      RASTI_HTTP_URI: "0.0.0.0:${http_port}"
      RASTI_MONGO_URI: "mongodb://127.0.0.1:27017"
      RASTI_LINK_1_LOCAL_PORT: "${sctp_port}"
      RUST_LOG: "info,rasti=debug"
    volumes:
      - ../conf/rasti.bsc.toml:/opt/rasti/conf/rasti.toml:ro
      - ../instances/bsc-${i}/var/log:/opt/rasti/var/log
EOF
done

echo "[+] Generated ${OUT_COMPOSE} for ${RNC_COUNT} RNC + ${BSC_COUNT} BSC instances!"
