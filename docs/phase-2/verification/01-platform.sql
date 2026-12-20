-- V-01, V-02: version, built-in uuidv7, extensions, collations (read-only)
\pset pager off
\echo '== V-01 version'
select version();
select count(*) as builtin_uuidv7 from pg_proc where proname = 'uuidv7' and pronamespace = 'pg_catalog'::regnamespace;

\echo '== V-02 extensions'
select name, default_version, installed_version
from pg_available_extensions
where name in ('pg_trgm', 'btree_gist', 'ltree', 'pg_uuidv7', 'pgcrypto', 'pgtap', 'pg_cron', 'unaccent')
order by name;

\echo '== V-02 ICU Thai collations'
select collname, collprovider, colllocale, collisdeterministic
from pg_collation where collname like 'th%' order by collname;
select datname, datlocprovider, datcollate, pg_encoding_to_char(encoding) as enc from pg_database where datname = current_database();

\echo '== current role attributes'
select rolname, rolsuper, rolcreaterole, rolbypassrls from pg_roles
where rolname in (current_user, 'supabase_admin', 'anon', 'authenticated', 'authenticator', 'service_role') order by 1;
select name, setting from pg_settings where name in ('max_connections', 'shared_buffers', 'work_mem', 'statement_timeout', 'idle_in_transaction_session_timeout');
