-- V-05: login role without privileges + SET LOCAL ROLE. Creates throwaway objects; 04 removes them.
\pset pager off
\set ON_ERROR_STOP on
create role v_app_user nologin;
create role v_app_api login noinherit password 'local-verification-only';
grant v_app_user to v_app_api with inherit false, set true;
alter role v_app_api set statement_timeout = '5s';
create schema v_app;
create table v_app.t (id int primary key, owner_id text not null);
insert into v_app.t values (1, 'a'), (2, 'b');
alter table v_app.t enable row level security;
alter table v_app.t force row level security;
grant usage on schema v_app to v_app_user;
grant select on v_app.t to v_app_user;
create policy t_select on v_app.t for select to v_app_user
  using (owner_id = (select nullif(current_setting('app.user_id', true), '')));
