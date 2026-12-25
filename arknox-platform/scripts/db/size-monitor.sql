-- Run through the session pooler. Warns from 400 MB; Supabase free bills against 500 MB.
select
  pg_size_pretty(pg_database_size(current_database())) as database_size,
  (pg_database_size(current_database()) / 1048576)::int as size_mb,
  case
    when pg_database_size(current_database()) >= 400 * 1048576 then 'WARNING: 400 MB or more, plan the move to Cloud SQL'
    when pg_database_size(current_database()) >= 300 * 1048576 then 'NOTICE: 300 MB or more, clean up old rows'
    else 'ok'
  end as status;

select
  relname as table_name,
  pg_size_pretty(pg_total_relation_size(c.oid)) as total_size,
  pg_total_relation_size(c.oid) as total_bytes
from pg_class c
join pg_namespace n on n.oid = c.relnamespace
where n.nspname = 'public' and c.relkind = 'r'
order by pg_total_relation_size(c.oid) desc
limit 15;
