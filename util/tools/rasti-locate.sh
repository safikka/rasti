#!/usr/bin/env bash
set -euo pipefail

SIM_ID=""
NODE_TYPE=""
CUSTOM_URL=""
CUSTOM_PORT=""
ISMSC_DID=1001
ENDPOINT="/api/v1/locate"

usage() {
  cat <<EOF
RASTI — HTTP Locate Trigger CLI Helper

Usage:
  ./scripts/rasti-locate.sh --simulationId <ID> --type <rnc|bsc> [OPTIONS]

Options:
  -s, --simulationId <ID>   Simulation ID in MongoDB (required)
  -t, --type <rnc|bsc>      Target type: 'rnc' (rncSubscriberLocation) or 'bsc' (bscSubscriberLocation) (required)
  -p, --port <PORT>         Override HTTP port (default: 4001 for rnc, 4101 for bsc)
  -u, --url <URL>           Override full target URL (e.g., http://127.0.0)
  -d, --ismscDid <ID>       Override ismscDid value (default: 1001)
  -h, --help                Show this help message

Examples:
  ./scripts/rasti-locate.sh --simulationId 1 --type rnc
  ./scripts/rasti-locate.sh -s 2 -t bsc
  ./scripts/rasti-locate.sh -s 3 -t rnc -p 4005
EOF
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    -s|--simulationId|--simulation-id)
      SIM_ID="$2"
      shift 2
      ;;
    -t|--type)
      NODE_TYPE="$2"
      shift 2
      ;;
    -p|--port)
      CUSTOM_PORT="$2"
      shift 2
      ;;
    -u|--url)
      CUSTOM_URL="$2"
      shift 2
      ;;
    -d|--ismscDid|--ismsc-did)
      ISMSC_DID="$2"
      shift 2
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      echo "[ERROR] Unknown argument: $1"
      usage
      exit 1
      ;;
  esac
done

if [[ -z "${SIM_ID}" || -z "${NODE_TYPE}" ]]; then
  echo "[ERROR] Both --simulationId and --type are required."
  usage
  exit 1
fi

# Normalize --type shorthand (rnc / bsc) and determine default port
case "${NODE_TYPE,,}" in
  rnc|rncsubscriberlocation)
    REQ_TYPE="rncSubscriberLocation"
    DEFAULT_PORT=4005
    ;;
  bsc|bscsubscriberlocation)
    REQ_TYPE="bscSubscriberLocation"
    DEFAULT_PORT=4005
    ;;
  *)
    echo "[ERROR] Invalid --type '${NODE_TYPE}'. Must be 'rnc' or 'bsc'."
    exit 1
    ;;
esac

PORT="${CUSTOM_PORT:-${DEFAULT_PORT}}"
TARGET_URL="${CUSTOM_URL:-http://0.0.0.0:${PORT}${ENDPOINT}}"

if command -v uuidgen >/dev/null 2>&1; then
  REQ_UUID="$(uuidgen | tr '[:upper:]' '[:lower:]')"
else
  REQ_UUID="rasti-$(date +%s)-$RANDOM"
fi

PAYLOAD=$(cat <<EOF
{
  "version": "1.0",
  "uuid": "${REQ_UUID}",
  "type": "${REQ_TYPE}",
  "param": {
    "simulationId": ${SIM_ID},
    "ismscDid": ${ISMSC_DID}
  }
}
EOF
)

echo "[>>>] POST ${TARGET_URL} (type=${REQ_TYPE}, simulationId=${SIM_ID})" >&2

RESPONSE=$(curl -sS -X POST "${TARGET_URL}" \
  -H "Content-Type: application/json" \
  -d "${PAYLOAD}")

if command -v jq >/dev/null 2>&1; then
  echo "${RESPONSE}" | jq .
elif command -v python3 >/dev/null 2>&1; then
  echo "${RESPONSE}" | python3 -m json.tool
else
  echo "${RESPONSE}"
fi
