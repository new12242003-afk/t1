-- RLS mechanics the design depends on. Everything is rolled back. Synthetic data only.
\pset pager off
\pset format unaligned
\pset tuples_only on
\set ON_ERROR_STOP on
begin;
create schema v;
create schema v_private;
create role v_user nologin;
create role v_auth nologin;
grant v_user, v_auth to current_user with inherit false, set true;
create function v.report(name text, ok boolean) returns text language sql
as $$ select case when ok then 'PASS' else 'FAIL' end || '  ' || name $$;
create function v.rejects(stmt text, state text) returns boolean language plpgsql as $$
begin
  execute stmt;
  return false;
exception when others then
  return sqlstate = state;
end $$;
grant usage on schema v to v_user, v_auth;

create table v.users (id int primary key, username text not null, password_hash text not null);
create table v.grants (user_id int not null, permission text not null, hospital_id int not null);
create table v.details (staff_id int primary key, hospital_id int not null, phone text, national_id_ciphertext bytea);
create table v.events (id int generated always as identity primary key, actor int, action text not null, reason text);
insert into v.users values (1, 'hr', 'h1'), (2, 'viewer', 'h2');
insert into v.grants values (1, 'personal.read', 1), (1, 'reveal', 1), (2, 'directory.read', 1);
insert into v.details values (501, 1, '000', '\x01'), (502, 2, '000', '\x02');
alter table v.users enable row level security;   alter table v.users force row level security;
alter table v.grants enable row level security;  alter table v.grants force row level security;
alter table v.details enable row level security; alter table v.details force row level security;
alter table v.events enable row level security;  alter table v.events force row level security;

create function v_private.user_id() returns int language sql stable
as $$ select nullif(current_setting('app.user_id', true), '')::int $$;
create function v_private.hospitals_with(perm text) returns int[] language sql stable security definer set search_path = ''
as $$ select coalesce(array_agg(g.hospital_id), '{}') from v.grants g
      where g.user_id = v_private.user_id() and g.permission = perm $$;
revoke execute on all functions in schema v_private from public;

create policy details_select on v.details for select to v_user
  using (hospital_id = any ((select v_private.hospitals_with('personal.read'))::int[]));
create policy users_self on v.users for select to v_user using (id = (select v_private.user_id()));
create policy users_auth on v.users for select to v_auth using (true);
grant select (staff_id, hospital_id, phone) on v.details to v_user;
grant select (id, username) on v.users to v_user;
grant select on v.users to v_auth;

\echo '-- R. policies and helper functions'
set local role v_user;
select set_config('app.user_id', '1', true) \g /dev/null
select v.report('R1 policy helper without EXECUTE for the querying role fails (Phase 1 text must change)',
  v.rejects('select count(staff_id) from v.details', '42501'));
reset role;
grant execute on all functions in schema v_private to v_user;
set local role v_user;
select v.report('R2 with EXECUTE but without USAGE on the private schema the policy works', count(staff_id) = 1) from v.details;
select v.report('R3 the role still cannot call the helper directly', v.rejects($q$select v_private.hospitals_with('reveal')$q$, '42501'));
select set_config('app.user_id', '2', true) \g /dev/null
select v.report('R4 user without the permission sees 0 rows', count(staff_id) = 0) from v.details;
select set_config('app.user_id', '', true) \g /dev/null
select v.report('R5 missing user context sees 0 rows', count(staff_id) = 0) from v.details;

\echo '-- S. secrets stay unreadable for the request role'
select v.report('S1 request role cannot read password_hash', v.rejects('select password_hash from v.users', '42501'));
select v.report('S2 request role cannot read the national id ciphertext', v.rejects('select national_id_ciphertext from v.details', '42501'));
reset role;
set local role v_auth;
select v.report('S3 login role finds the account before anyone is signed in', count(*) = 1) from v.users where username = 'hr';
select v.report('S4 login role cannot read personal details', v.rejects('select staff_id from v.details', '42501'));
reset role;

\echo '-- N. national id is returned only together with an audit row'
create function v.reveal_national_id(target int, reason text) returns bytea
language plpgsql security definer set search_path = '' as $$
declare result bytea;
begin
  if length(trim(coalesce(reason, ''))) < 10 then raise exception 'reason required' using errcode = '22023'; end if;
  select d.national_id_ciphertext into result from v.details d
  where d.staff_id = target and d.hospital_id = any (v_private.hospitals_with('reveal'));
  if not found then raise exception 'not found' using errcode = 'P0002'; end if;
  insert into v.events (actor, action, reason) values (v_private.user_id(), 'reveal_national_id', reason);
  return result;
end $$;
revoke execute on function v.reveal_national_id(int, text) from public;
grant execute on function v.reveal_national_id(int, text) to v_user;
set local role v_user;
select set_config('app.user_id', '1', true) \g /dev/null
select v.report('N1 reveal without a reason is rejected', v.rejects($q$select v.reveal_national_id(501, '')$q$, '22023'));
select v.report('N2 reveal outside the scope looks like not found', v.rejects($q$select v.reveal_national_id(502, 'synthetic test reason')$q$, 'P0002'));
select v.report('N3 reveal with permission and reason returns the value', v.reveal_national_id(501, 'synthetic test reason') = '\x01'::bytea);
select v.report('N4 request role cannot forge an audit row', v.rejects($q$insert into v.events (actor, action) values (2, 'x')$q$, '42501'));
reset role;
select v.report('N5 exactly one audit row with the real actor exists', count(*) = 1 and min(actor) = 1) from v.events;
rollback;
