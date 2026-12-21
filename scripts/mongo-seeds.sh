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

run_mongosh() {
  local js="$1"
  if docker ps --format '{{.Names}}' 2>/dev/null | grep -qx "${MONGO_CONTAINER}"; then
    docker exec -i "${MONGO_CONTAINER}" mongosh --quiet "${DB_NAME}" --eval "${js}"
  else
    mongosh --quiet "${MONGO_URI}/${DB_NAME}" --eval "${js}"
  fi
}

run_mongoimport() {
  local coll="$1"
  local file_rel="$2"
  if docker ps --format '{{.Names}}' 2>/dev/null | grep -qx "${MONGO_CONTAINER}"; then
    docker exec -i "${MONGO_CONTAINER}" mongoimport --db "${DB_NAME}" --collection "${coll}" --jsonArray --mode=upsert --upsertFields=simulationId --file "/seeds/${file_rel}"
  else
    mongoimport --uri "${MONGO_URI}" --db "${DB_NAME}" --collection "${coll}" --jsonArray --mode=upsert --upsertFields=simulationId --file "${ROOT_DIR}/seeds/${file_rel}"
  fi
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
    run_mongoimport "${COLL_RNC}" "rnc_scenarios.json"
    run_mongoimport "${COLL_BSC}" "bsc_scenarios.json"
    echo "[+] MongoDB initialization complete!"
    ;;

  dump)
    ts="$(date +%Y%m%d-%H%M%S)"
    out_dir="${ROOT_DIR}/backups/rasti-${ts}"
    mkdir -p "${out_dir}"
    echo "[*] Dumping '${DB_NAME}' to ${out_dir}..."
    if docker ps --format '{{.Names}}' 2>/dev/null | grep -qx "${MONGO_CONTAINER}"; then
      docker exec -i "${MONGO_CONTAINER}" mongoexport --db "${DB_NAME}" --collection "${COLL_RNC}" --jsonArray --pretty --out "/backups/rasti-${ts}/rnc_scenarios.json"
      docker exec -i "${MONGO_CONTAINER}" mongoexport --db "${DB_NAME}" --collection "${COLL_BSC}" --jsonArray --pretty --out "/backups/rasti-${ts}/bsc_scenarios.json"
    else
      mongoexport --uri "${MONGO_URI}" --db "${DB_NAME}" --collection "${COLL_RNC}" --jsonArray --pretty --out "${out_dir}/rnc_scenarios.json"
      mongoexport --uri "${MONGO_URI}" --db "${DB_NAME}" --collection "${COLL_BSC}" --jsonArray --pretty --out "${out_dir}/bsc_scenarios.json"
    fi
    echo "[+] Dump saved in ${out_dir}"
    ;;

  restore)
    if [[ -z "${arg}" || ! -d "${arg}" ]]; then
      echo "Usage: $0 restore <path-to-backup-dir>"
      exit 1
    fi
    echo "[*] Restoring scenarios from ${arg} into '${DB_NAME}'..."
    if docker ps --format '{{.Names}}' 2>/dev/null | grep -qx "${MONGO_CONTAINER}"; then
      docker cp "${arg}/rnc_scenarios.json" "${MONGO_CONTAINER}:/tmp/rnc_restore.json"
      docker cp "${arg}/bsc_scenarios.json" "${MONGO_CONTAINER}:/tmp/bsc_restore.json"
      docker exec -i "${MONGO_CONTAINER}" mongoimport --db "${DB_NAME}" --collection "${COLL_RNC}" --jsonArray --mode=upsert --upsertFields=simulationId --file /tmp/rnc_restore.json
      docker exec -i "${MONGO_CONTAINER}" mongoimport --db "${DB_NAME}" --collection "${COLL_BSC}" --jsonArray --mode=upsert --upsertFields=simulationId --file /tmp/bsc_restore.json
    else
      mongoimport --uri "${MONGO_URI}" --db "${DB_NAME}" --collection "${COLL_RNC}" --jsonArray --mode=upsert --upsertFields=simulationId --file "${arg}/rnc_scenarios.json"
      mongoimport --uri "${MONGO_URI}" --db "${DB_NAME}" --collection "${COLL_BSC}" --jsonArray --mode=upsert --upsertFields=simulationId --file "${arg}/bsc_scenarios.json"
    fi
    echo "[+] Restore complete!"
    ;;

  *)
    echo "Rasti MongoDB Scenario Manager (${DB_NAME}: ${COLL_RNC}, ${COLL_BSC})"
    echo "Usage: $0 {init|dump|restore <backup_dir>}"
    exit 1
    ;;
esac
