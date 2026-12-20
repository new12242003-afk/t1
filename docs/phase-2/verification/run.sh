#!/usr/bin/env bash
# Runs every Phase 2 check against the LOCAL Supabase database only.
# Usage (from the repository root): npx supabase db start && bash docs/phase-2/verification/run.sh
set -u
here="$(cd "$(dirname "$0")" && pwd)"
container="supabase_db_hospital-personnel"
psql_admin() { docker exec -i "$container" psql -X -q -U postgres -d postgres "$@"; }
# connects as the API login role, exactly as the Rust service will
psql_api() { docker exec -i "$container" psql -X -q -A -t "postgresql://v_app_api:local-verification-only@127.0.0.1:5432/postgres" "$@"; }
cleanup() { psql_admin < "$here/04-roles-cleanup.sql" > /dev/null 2>&1; }
failures=0
run_file() {
  local out status
  echo; echo "######## $1"
  out="$(psql_admin < "$here/$1" 2>&1)"; status=$?
  echo "$out"
  failures=$((failures + $(grep -c '^FAIL' <<< "$out")))
  if [ "$status" -ne 0 ]; then echo "FAIL  $1 stopped with an error"; failures=$((failures + 1)); fi
}

run_file 01-platform.sql
run_file 02-thai-text.sql

echo; echo "######## 03-roles.sql (V-05, T-11)"
cleanup
trap cleanup EXIT
psql_admin < "$here/03-roles.sql" || failures=$((failures + 1))
check() { if [ "$2" = "$3" ]; then echo "PASS  $1"; else echo "FAIL  $1 (got: $2)"; failures=$((failures + 1)); fi; }
out="$(psql_api -c 'select count(*) from v_app.t' 2>&1 | grep -c 'permission denied')"
check "L1 login role without SET ROLE is refused (T-11)" "$out" "1"
out="$(psql_api 2>&1 <<'SQL' | tail -1
begin;
set local role v_app_user;
select set_config('app.user_id', 'a', true) \g /dev/null
select string_agg(id::text, ',') from v_app.t;
commit;
SQL
)"
check "L2 SET LOCAL ROLE with a user context sees only its own rows" "$out" "1"
out="$(psql_api 2>&1 <<'SQL' | tail -1
begin;
set local role v_app_user;
select set_config('app.user_id', 'a', true) \g /dev/null
commit;
select current_user || '|' || coalesce(nullif(current_setting('app.user_id', true), ''), 'empty');
SQL
)"
check "L3 role and user context are gone after COMMIT" "$out" "v_app_api|empty"
out="$(psql_api -c 'show statement_timeout' 2>&1)"
check "L4 role-level statement_timeout applies" "$out" "5s"

run_file 05-design-prototype.sql
run_file 06-rls-prototype.sql
run_file 07-thai-search.sql
exit "$failures"
