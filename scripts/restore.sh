#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"

usage() {
  cat <<EOF
Usage: $(basename "$0") [--yes] <backup.dump> [uploads.tar.gz]

Restores a My Ties PostgreSQL backup created by scripts/backup.sh.
Automatically creates a pre-restore safety snapshot before modifying the database.

Options:
  --yes    Skip the interactive confirmation prompt.
EOF
}

AUTO_YES=false
ARGS=()
for arg in "$@"; do
  case "${arg}" in
    --yes|-y) AUTO_YES=true ;;
    --help|-h) usage; exit 0 ;;
    *) ARGS+=("${arg}") ;;
  esac
done

if (( ${#ARGS[@]} < 1 || ${#ARGS[@]} > 2 )); then
  usage >&2
  exit 1
fi

DUMP_FILE="${ARGS[0]}"
UPLOADS_ARCHIVE="${ARGS[1]:-}"

if [[ ! -f "${DUMP_FILE}" ]]; then
  echo "Error: Backup file not found: ${DUMP_FILE}" >&2
  exit 1
fi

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
UPLOAD_DIR_RAW="${UPLOAD_DIR:-./uploads}"

if [[ "${UPLOAD_DIR_RAW}" == /* ]]; then
  UPLOAD_PATH="${UPLOAD_DIR_RAW}"
else
  UPLOAD_PATH="${REPO_ROOT}/${UPLOAD_DIR_RAW#./}"
fi

# Auto-detect matching uploads archive if not explicitly passed
if [[ -z "${UPLOADS_ARCHIVE}" ]]; then
  CANDIDATE_UPLOADS="${DUMP_FILE/${POSTGRES_DB}_/uploads_}"
  CANDIDATE_UPLOADS="${CANDIDATE_UPLOADS%.dump}.tar.gz"
  if [[ -f "${CANDIDATE_UPLOADS}" ]]; then
    UPLOADS_ARCHIVE="${CANDIDATE_UPLOADS}"
  fi
fi

if [[ -n "${UPLOADS_ARCHIVE}" && ! -f "${UPLOADS_ARCHIVE}" ]]; then
  echo "Error: Uploads archive not found: ${UPLOADS_ARCHIVE}" >&2
  exit 1
fi

if [[ "$(docker inspect -f '{{.State.Running}}' "${POSTGRES_CONTAINER}" 2>/dev/null || echo false)" != "true" ]]; then
  echo "Error: PostgreSQL container '${POSTGRES_CONTAINER}' is not running." >&2
  echo "Start it first with: docker compose up -d" >&2
  exit 1
fi

echo "Validating dump file: ${DUMP_FILE}..."
docker exec -i "${POSTGRES_CONTAINER}" pg_restore --list < "${DUMP_FILE}" >/dev/null

if [[ "${AUTO_YES}" != "true" ]]; then
  echo ""
  echo "WARNING: This will replace all data in database '${POSTGRES_DB}' inside '${POSTGRES_CONTAINER}'."
  echo "  Dump file: ${DUMP_FILE}"
  if [[ -n "${UPLOADS_ARCHIVE}" ]]; then
    echo "  Uploads:   ${UPLOADS_ARCHIVE} -> ${UPLOAD_PATH}"
  fi
  echo ""
  read -r -p "Type RESTORE to continue: " CONFIRM
  if [[ "${CONFIRM}" != "RESTORE" ]]; then
    echo "Aborted."
    exit 1
  fi
fi

# Take a safety snapshot before overwriting
mkdir -p "${BACKUP_DIR}"
SAFETY_DUMP="${BACKUP_DIR}/pre_restore_${POSTGRES_DB}_$(date +%Y-%m-%d_%H%M%S).dump"
echo "Creating safety snapshot before restore: ${SAFETY_DUMP}..."
docker exec "${POSTGRES_CONTAINER}" \
  pg_dump -U "${POSTGRES_USER}" -Fc --no-owner --no-acl "${POSTGRES_DB}" > "${SAFETY_DUMP}"

echo "Restoring database '${POSTGRES_DB}'..."
docker exec -i "${POSTGRES_CONTAINER}" \
  pg_restore -U "${POSTGRES_USER}" -d "${POSTGRES_DB}" \
  --clean --if-exists --no-owner --no-acl --single-transaction \
  < "${DUMP_FILE}"

if [[ -n "${UPLOADS_ARCHIVE}" ]]; then
  echo "Restoring uploads to ${UPLOAD_PATH}..."
  mkdir -p "$(dirname "${UPLOAD_PATH}")"
  tar -xzf "${UPLOADS_ARCHIVE}" -C "$(dirname "${UPLOAD_PATH}")"
fi

echo ""
echo "Restore complete! If the backend server is running, restart it to refresh sessions/caches."
