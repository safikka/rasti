#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
DB_NAME="${RASTI_MONGO_DB:-smlc_resp_db}"
COLL_RNC="subscriber_data_rnc"
COLL_BSC="subscriber_data_bsc"
MONGO_CONTAINER="${RASTI_MONGO_CONTAINER:-rasti-mongo}"
MONGO_URI="${RASTI_MONGO_URI:-mongodb://127.0.0.1:27017}"

cmd="${1:-help}"
arg="${2:-}"

detect_runtime() {
  if command -v podman >/dev/null 2>&1 && podman exec "${MONGO_CONTAINER}" true >/dev/null 2>&1; then
    echo "podman"
  elif command -v docker >/dev/null 2>&1 && docker exec "${MONGO_CONTAINER}" true >/dev/null 2>&1; then
    echo "docker"
  else
    echo ""
  fi
}

RUNTIME="$(detect_runtime)"

run_mongosh() {
  local js="$1"
  if [[ -n "${RUNTIME}" ]]; then
    "${RUNTIME}" exec -i "${MONGO_CONTAINER}" mongosh --quiet "${DB_NAME}" --eval "${js}"
  elif command -v mongosh >/dev/null 2>&1; then
    mongosh --quiet "${MONGO_URI}/${DB_NAME}" --eval "${js}"
  else
    echo "[ERROR] Container '${MONGO_CONTAINER}' is not running and 'mongosh' is not installed on host."
    exit 1
  fi
}

upsert_json_file() {
  local coll="$1"
  local container_path="$2"
  local host_path="$3"
  local target_path="${host_path}"
  if [[ -n "${RUNTIME}" ]]; then
    target_path="${container_path}"
  fi

  run_mongosh "
    const fs = require('fs');
    const docs = JSON.parse(fs.readFileSync('${target_path}', 'utf8'));
    let upserted = 0;
    for (const doc of docs) {
      delete doc._id;
      db.getCollection('${coll}').replaceOne({ simulationId: doc.simulationId }, doc, { upsert: true });
      upserted++;
    }
    print('[OK] Upserted ' + upserted + ' document(s) into ${coll}');
  "
}

export_json_file() {
  local coll="$1"
  local container_path="$2"
  local host_path="$3"
  local target_path="${host_path}"
  if [[ -n "${RUNTIME}" ]]; then
    target_path="${container_path}"
  fi

  run_mongosh "
    const fs = require('fs');
    const docs = db.getCollection('${coll}').find({}, { _id: 0 }).toArray();
    fs.writeFileSync('${target_path}', JSON.stringify(docs, null, 2));
    print('[OK] Exported ' + docs.length + ' document(s) from ${coll}');
  "
}

case "${cmd}" in
  init)
    echo "[*] Initializing MongoDB database '${DB_NAME}' & unique indexes..."
    run_mongosh "
      db.createCollection('${COLL_RNC}');
      db.createCollection('${COLL_BSC}');
      db.${COLL_RNC}.createIndex({ simulationId: 1 }, { unique: true });
      db.${COLL_BSC}.createIndex({ simulationId: 1 }, { unique: true });
    "
    echo "[*] Importing default RNC & BSC seed scenarios..."
    upsert_json_file "${COLL_RNC}" "/db/rnc_example.json" "${ROOT_DIR}/db/rnc_example.json"
    upsert_json_file "${COLL_BSC}" "/db/bsc_example.json" "${ROOT_DIR}/db/bsc_example.json"
    echo "[+] MongoDB initialization complete!"
    ;;

  dump)
    ts="$(date +%Y%m%d-%H%M%S)"
    out_dir="${ROOT_DIR}/etc/backups/rasti-${ts}"
    mkdir -p "${out_dir}"
    echo "[*] Dumping '${DB_NAME}' to ${out_dir}..."
    export_json_file "${COLL_RNC}" "/backups/rasti-${ts}/rnc_example.json" "${out_dir}/rnc_example.json"
    export_json_file "${COLL_BSC}" "/backups/rasti-${ts}/bsc_example.json" "${out_dir}/bsc_example.json"
    echo "[+] Dump saved in ${out_dir}"
    ;;

  restore)
    if [[ -z "${arg}" || ! -d "${arg}" ]]; then
      echo "Usage: $0 restore <path-to-backup-dir>"
      exit 1
    fi
    echo "[*] Restoring scenarios from ${arg} into '${DB_NAME}'..."
    if [[ -n "${RUNTIME}" ]]; then
      "${RUNTIME}" cp "${arg}/rnc_example.json" "${MONGO_CONTAINER}:/tmp/rnc_restore.json"
      "${RUNTIME}" cp "${arg}/bsc_example.json" "${MONGO_CONTAINER}:/tmp/bsc_restore.json"
      upsert_json_file "${COLL_RNC}" "/tmp/rnc_restore.json" "${arg}/rnc_example.json"
      upsert_json_file "${COLL_BSC}" "/tmp/bsc_restore.json" "${arg}/bsc_example.json"
    else
      upsert_json_file "${COLL_RNC}" "${arg}/rnc_example.json" "${arg}/rnc_example.json"
      upsert_json_file "${COLL_BSC}" "${arg}/bsc_example.json" "${arg}/bsc_example.json"
    fi
    echo "[+] Restore complete!"
    ;;

  *)
    echo "Rasti MongoDB Scenario Manager (${DB_NAME}: ${COLL_RNC}, ${COLL_BSC})"
    echo "Usage: $0 {init|dump|restore <backup_dir>}"
    exit 1
    ;;
esac

