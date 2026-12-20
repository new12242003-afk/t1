-- Schemas, database roles and shared functions.
-- Design: docs/phase-2/01-schema.md and docs/phase-2/02-rls-and-privileges.md

create schema if not exists extensions;
create extension if not exists pg_trgm with schema extensions;
create extension if not exists btree_gist with schema extensions;

create schema app;
create schema audit;
create schema app_private;
comment on schema app is 'Personnel data. Reached only through the Rust API.';
comment on schema app_private is 'Policy helpers and trigger functions. No role gets USAGE on it.';

-- The API logs in as app_api, which can do nothing until it switches role.
-- Its password is set outside migrations.
create role app_api login noinherit;
create role app_user nologin;
create role app_auth nologin;
create role app_worker nologin;
grant app_user, app_auth, app_worker to app_api with inherit false, set true;
alter role app_api set statement_timeout = '5s';
alter role app_api set idle_in_transaction_session_timeout = '30s';

revoke all on schema app, audit, app_private from public;
grant usage on schema app, audit to app_user, app_auth, app_worker;


-- PostgreSQL 17 has no uuidv7(); replace this with the built-in on PostgreSQL 18.
create function app_private.uuid_v7() returns uuid
language sql volatile parallel safe set search_path = ''
as $$
  select encode(
    set_bit(set_bit(
      overlay(uuid_send(gen_random_uuid())
              placing substring(int8send(floor(extract(epoch from clock_timestamp()) * 1000)::bigint) from 3)
              from 1 for 6),
      52, 1), 53, 1), 'hex')::uuid
$$;

-- One spelling for text that looks the same: NFKC, Thai digits, invisible
-- characters, the order of tone mark and nikhahit, case and spaces.
create function app_private.search_normalize(input text) returns text
language sql immutable parallel safe set search_path = ''
as $$
  select trim(regexp_replace(
    regexp_replace(
      translate(lower(normalize(coalesce(input, ''), NFKC)),
                U&'\0E50\0E51\0E52\0E53\0E54\0E55\0E56\0E57\0E58\0E59\200B\200C\200D\2060\FEFF', '0123456789'),
      U&'\0E4D([\0E48-\0E4B])\0E32', U&'\\1\0E4D\0E32', 'g'),
    '\s+', ' ', 'g'))
$$;

create function app_private.touch_updated_at() returns trigger
language plpgsql set search_path = ''
as $$
begin
  new.updated_at := now();
  return new;
end $$;

create function app_private.bump_row_version() returns trigger
language plpgsql set search_path = ''
as $$
begin
  new.row_version := old.row_version + 1;
  return new;
end $$;

-- Request context. The API sets these with set_config(..., true) in every transaction.
create function app_private.current_user_id() returns uuid
language sql stable set search_path = ''
as $$ select nullif(current_setting('app.user_id', true), '')::uuid $$;
