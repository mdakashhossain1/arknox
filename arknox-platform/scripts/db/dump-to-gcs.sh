#!/usr/bin/env bash
# Daily logical backup of the production database to a Cloud Storage bucket.
#
#   DATABASE_URL=postgres://... scripts/db/dump-to-gcs.sh <bucket-name> [--no-upload <dir>]
#
# DATABASE_URL must be the Supabase session-pooler URL. Retention is set on the bucket, not
# here: infra/backup/lifecycle.json deletes daily/ objects after 35 days.
set -euo pipefail

usage() {
  echo "usage: DATABASE_URL=... $0 <bucket-name> [--no-upload <directory>]" >&2
  exit 2
}

[ $# -ge 1 ] || usage
bucket="$1"
shift
upload=1
out_dir="${TMPDIR:-/tmp}"
if [ "${1:-}" = "--no-upload" ]; then
  upload=0
  out_dir="${2:?directory required after --no-upload}"
  shift 2
fi
[ $# -eq 0 ] || usage
: "${DATABASE_URL:?DATABASE_URL is not set}"

warn_mb="${DB_SIZE_WARN_MB:-400}"
stamp="$(date -u +%Y-%m-%d)"
file="$out_dir/$stamp.dump"
mkdir -p "$out_dir"

size_mb="$(psql "$DATABASE_URL" -Atqc "select (pg_database_size(current_database()) / 1048576)::int" | tr -d "\r")"
echo "database size: ${size_mb} MB (warning at ${warn_mb} MB)"
if [ "$size_mb" -ge "$warn_mb" ]; then
  echo "WARNING: database size ${size_mb} MB is at or above ${warn_mb} MB; see docs/specs/db-operations.md" >&2
fi

pg_dump --format=custom --compress=gzip:6 --no-owner --no-privileges --file "$file" "$DATABASE_URL"
dump_bytes="$(wc -c <"$file" | tr -d ' ')"
[ "$dump_bytes" -gt 0 ] || { echo "dump is empty" >&2; exit 1; }
pg_restore --list "$file" >/dev/null
echo "dump written: $file (${dump_bytes} bytes)"

if [ "$upload" -eq 1 ]; then
  gcloud storage cp "$file" "gs://$bucket/daily/$stamp.dump"
  if [ "$(date -u +%d)" = "01" ]; then
    gcloud storage cp "$file" "gs://$bucket/monthly/$stamp.dump"
  fi
  rm -f "$file"
  echo "uploaded: gs://$bucket/daily/$stamp.dump"
fi
