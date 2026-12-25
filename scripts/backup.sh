#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"

# Load repo .env if present (without overriding already-exported env vars)
if [[ -f "${REPO_ROOT}/.env" ]]; then
  set -a
  # shellcheck disable=SC1091
  source "${REPO_ROOT}/.env"
  set +a
fi

POSTGRES_CONTAINER="${POSTGRES_CONTAINER:-my-ties-postgres}"
POSTGRES_USER="${POSTGRES_USER:-myties}"
POSTGRES_DB="${POSTGRES_DB:-my_ties}"
BACKUP_DIR="${BACKUP_DIR:-${HOME}/my-ties-backups}"
BACKUP_KEEP_DAYS="${BACKUP_KEEP_DAYS:-30}"
BACKUP_MIN_KEEP="${BACKUP_MIN_KEEP:-5}"
UPLOAD_DIR_RAW="${UPLOAD_DIR:-./uploads}"

# Resolve UPLOAD_DIR relative to repo root if it isn't absolute
if [[ "${UPLOAD_DIR_RAW}" == /* ]]; then
  UPLOAD_PATH="${UPLOAD_DIR_RAW}"
else
  UPLOAD_PATH="${REPO_ROOT}/${UPLOAD_DIR_RAW#./}"
fi

if ! command -v docker >/dev/null 2>&1; then
  echo "Error: docker is not installed or not in PATH." >&2
  exit 1
fi

if [[ "$(docker inspect -f '{{.State.Running}}' "${POSTGRES_CONTAINER}" 2>/dev/null || echo false)" != "true" ]]; then
  echo "Error: PostgreSQL container '${POSTGRES_CONTAINER}' is not running." >&2
  echo "Start it first with: docker compose up -d" >&2
  exit 1
fi

mkdir -p "${BACKUP_DIR}"
TIMESTAMP="$(date +%Y-%m-%d_%H%M%S)"
DUMP_FILE="${BACKUP_DIR}/${POSTGRES_DB}_${TIMESTAMP}.dump"
DUMP_TMP="${DUMP_FILE}.tmp"

cleanup() {
  rm -f "${DUMP_TMP}"
}
trap cleanup EXIT

echo "Backing up PostgreSQL database '${POSTGRES_DB}' from container '${POSTGRES_CONTAINER}'..."
docker exec "${POSTGRES_CONTAINER}" \
  pg_dump -U "${POSTGRES_USER}" -Fc --no-owner --no-acl "${POSTGRES_DB}" > "${DUMP_TMP}"

# Verify dump integrity before finalizing
docker exec -i "${POSTGRES_CONTAINER}" pg_restore --list < "${DUMP_TMP}" >/dev/null
mv "${DUMP_TMP}" "${DUMP_FILE}"
DUMP_SIZE="$(du -h "${DUMP_FILE}" | cut -f1)"
echo "  Database backup saved & verified: ${DUMP_FILE} (${DUMP_SIZE})"

UPLOADS_ARCHIVE=""
if [[ -d "${UPLOAD_PATH}" ]] && [[ -n "$(ls -A "${UPLOAD_PATH}" 2>/dev/null)" ]]; then
  UPLOADS_ARCHIVE="${BACKUP_DIR}/uploads_${TIMESTAMP}.tar.gz"
  UPLOADS_TMP="${UPLOADS_ARCHIVE}.tmp"
  tar -czf "${UPLOADS_TMP}" -C "$(dirname "${UPLOAD_PATH}")" "$(basename "${UPLOAD_PATH}")"
  mv "${UPLOADS_TMP}" "${UPLOADS_ARCHIVE}"
  UPLOADS_SIZE="$(du -h "${UPLOADS_ARCHIVE}" | cut -f1)"
  echo "  Uploads backup saved:             ${UPLOADS_ARCHIVE} (${UPLOADS_SIZE})"
else
  echo "  Uploads directory (${UPLOAD_PATH}) is empty or absent; skipping uploads archive."
fi

# Prune old backups while always keeping at least BACKUP_MIN_KEEP newest dumps
mapfile -t ALL_DUMPS < <(ls -1t "${BACKUP_DIR}/${POSTGRES_DB}_"*.dump 2>/dev/null || true)
if (( ${#ALL_DUMPS[@]} > BACKUP_MIN_KEEP )); then
  PRUNED=0
  for (( i = BACKUP_MIN_KEEP; i < ${#ALL_DUMPS[@]}; i++ )); do
    CANDIDATE="${ALL_DUMPS[$i]}"
    if [[ -n "$(find "${CANDIDATE}" -mtime +"${BACKUP_KEEP_DAYS}" -print 2>/dev/null)" ]]; then
      rm -f "${CANDIDATE}"
      MATCHING_UPLOADS="${CANDIDATE/${POSTGRES_DB}_/uploads_}"
      MATCHING_UPLOADS="${MATCHING_UPLOADS%.dump}.tar.gz"
      rm -f "${MATCHING_UPLOADS}"
      PRUNED=$((PRUNED + 1))
    fi
  done
  if (( PRUNED > 0 )); then
    echo "  Pruned ${PRUNED} backup(s) older than ${BACKUP_KEEP_DAYS} days."
  fi
fi

echo ""
echo "Backup complete! To restore later:"
if [[ -n "${UPLOADS_ARCHIVE}" ]]; then
  echo "  ./scripts/restore.sh \"${DUMP_FILE}\" \"${UPLOADS_ARCHIVE}\""
else
  echo "  ./scripts/restore.sh \"${DUMP_FILE}\""
fi
