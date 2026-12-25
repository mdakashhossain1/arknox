#!/usr/bin/env bash
# Restores a dump into a throwaway database, checks it, and drops it again.
#
#   scripts/db/restore-drill.sh <dump-file | gs://bucket>
#
# With gs://bucket the newest object under daily/ is downloaded first.
# DRILL_ADMIN_URL is a role that may create databases on a LOCAL server; it must never point at
# production (the script refuses a host that is not localhost or 127.0.0.1).
set -euo pipefail

[ $# -eq 1 ] || { echo "usage: $0 <dump-file | gs://bucket>" >&2; exit 2; }
source_arg="$1"
admin_url="${DRILL_ADMIN_URL:-postgres://loco:loco@localhost:5432/postgres}"

case "$admin_url" in
  *@localhost[:/]* | *@127.0.0.1[:/]*) ;;
  *) echo "refusing: DRILL_ADMIN_URL must point at localhost" >&2; exit 2 ;;
esac

work="$(mktemp -d)"
scratch="arknox_drill_$$"
base="${admin_url%/*}"
scratch_url="$base/$scratch"
started="$(date +%s)"

cleanup() {
  psql "$admin_url" -qAtc "drop database if exists \"$scratch\" with (force)" >/dev/null 2>&1 || true
  rm -rf "$work"
}
trap cleanup EXIT

if [[ "$source_arg" == gs://* ]]; then
  latest="$(gcloud storage ls "${source_arg%/}/daily/" | sort | tail -n 1)"
  [ -n "$latest" ] || { echo "no dump found under $source_arg/daily/" >&2; exit 1; }
  echo "downloading $latest"
  gcloud storage cp "$latest" "$work/latest.dump"
  dump="$work/latest.dump"
else
  dump="$source_arg"
fi
[ -s "$dump" ] || { echo "dump file missing or empty: $dump" >&2; exit 1; }

psql "$admin_url" -qAtc "create database \"$scratch\"" >/dev/null
pg_restore --no-owner --no-privileges --exit-on-error --dbname "$scratch_url" "$dump"
echo "restore finished"

scalar() { psql "$scratch_url" -qAtc "$1" | tr -d '\r'; }
failures=0
fail() { echo "FAIL: $1" >&2; failures=$((failures + 1)); }

tables="$(scalar "select count(*) from information_schema.tables where table_schema='public' and table_type='BASE TABLE'")"
[ "$tables" -gt 0 ] || fail "no tables restored"
echo "tables: $tables"

echo "row counts:"
psql "$scratch_url" -qAt -F ' ' -c "select relname from pg_class c join pg_namespace n on n.oid=c.relnamespace where n.nspname='public' and c.relkind='r' order by relname" | tr -d '\r' |
  while read -r table; do
    printf '  %-32s %s\n' "$table" "$(scalar "select count(*) from public.\"$table\"")"
  done

for table in users staff jobs audit_logs seaql_migrations; do
  exists="$(scalar "select to_regclass('public.$table') is not null")"
  if [ "$exists" = "t" ]; then
    [ "$(scalar "select count(*) from public.\"$table\"")" -gt 0 ] || echo "note: $table is empty"
  else
    echo "note: table $table not present in this dump"
  fi
done

[ "$(scalar "select count(*) from pg_index where not indisvalid")" = "0" ] || fail "invalid indexes"
[ "$(scalar "select count(*) from pg_constraint where not convalidated")" = "0" ] || fail "unvalidated constraints"

orphans=0
while IFS='|' read -r child column parent pkey; do
  [ -n "$child" ] || continue
  n="$(scalar "select count(*) from public.\"$child\" c where c.\"$column\" is not null and not exists (select 1 from public.\"$parent\" p where p.\"$pkey\" = c.\"$column\")")"
  [ "$n" = "0" ] || { fail "$child.$column has $n rows with no parent in $parent"; orphans=1; }
done < <(psql "$scratch_url" -qAt -c "
  select cl.relname, a.attname, pl.relname, pa.attname
  from pg_constraint k
  join pg_class cl on cl.oid = k.conrelid
  join pg_class pl on pl.oid = k.confrelid
  join pg_namespace n on n.oid = cl.relnamespace and n.nspname = 'public'
  join pg_attribute a on a.attrelid = k.conrelid and a.attnum = k.conkey[1]
  join pg_attribute pa on pa.attrelid = k.confrelid and pa.attnum = k.confkey[1]
  where k.contype = 'f' and array_length(k.conkey, 1) = 1" | tr -d '\r')
[ "$orphans" -eq 0 ] && echo "foreign keys: no orphan rows"

elapsed=$(($(date +%s) - started))
if [ "$failures" -gt 0 ]; then
  echo "DRILL FAILED ($failures problem(s)) after ${elapsed}s" >&2
  exit 1
fi
echo "DRILL PASSED in ${elapsed}s: record the date and this time in docs/specs/deploy-plan.md"
