-- Design checks for the Phase 2 schema decisions. Everything is rolled back.
-- Each check prints PASS or FAIL; all names are synthetic.
\pset pager off
\pset format unaligned
\pset tuples_only on
\set ON_ERROR_STOP on
begin;
create extension if not exists btree_gist with schema extensions;
set local search_path = public, extensions;
create schema v;

create function v.report(name text, ok boolean) returns text language sql
as $$ select case when ok then 'PASS' else 'FAIL' end || '  ' || name $$;

-- ---------------------------------------------------------------- A. UUIDv7 fallback
create function v.uuid_v7() returns uuid language sql volatile parallel safe
as $$
  select encode(
    set_bit(set_bit(
      overlay(uuid_send(gen_random_uuid())
              placing substring(int8send(floor(extract(epoch from clock_timestamp()) * 1000)::bigint) from 3)
              from 1 for 6),
      52, 1), 53, 1), 'hex')::uuid
$$;
create table v.ids (n int, id uuid);
do $$ begin
  for i in 1..200 loop
    insert into v.ids values (i, v.uuid_v7());
    if i % 20 = 0 then perform pg_sleep(0.003); end if;
  end loop;
end $$;
select v.report('A1 uuid_v7 has version 7 and the RFC 9562 variant',
  bool_and(substr(id::text, 15, 1) = '7' and substr(id::text, 20, 1) in ('8', '9', 'a', 'b'))) from v.ids;
select v.report('A2 uuid_v7 embeds the current time in ms',
  bool_and(abs((('x' || lpad(replace(substr(id::text, 1, 13), '-', ''), 16, '0'))::bit(64)::bigint)
               - extract(epoch from clock_timestamp()) * 1000) < 60000)) from v.ids;
select v.report('A3 uuid_v7 sorts by creation time across batches',
  bool_and(prev is null or prev < first_id))
from (select first_id, lag(last_id) over (order by b) as prev
      from (select (n - 1) / 20 as b, min(id::text) as first_id, max(id::text) as last_id from v.ids group by 1) x) y;

-- ---------------------------------------------------------------- B. erasing a person (PDPA) with RESTRICT between child tables
-- first_fk decides which child table gets its cascading FK (and therefore its trigger) first
create function v.erase_works(action text, first_fk text) returns boolean language plpgsql as $$
declare ok boolean := true;
begin
  create table v.s (id int primary key);
  create table v.e (id int primary key, staff_id int not null, unique (id, staff_id));
  create table v.a (id int primary key, staff_id int not null, employment_id int not null);
  execute format('alter table v.%I add foreign key (staff_id) references v.s on delete cascade', first_fk);
  execute format('alter table v.%I add foreign key (staff_id) references v.s on delete cascade', case first_fk when 'e' then 'a' else 'e' end);
  execute format('alter table v.a add foreign key (employment_id, staff_id) references v.e (id, staff_id) on delete %s', action);
  insert into v.s values (1); insert into v.e values (1, 1), (2, 1); insert into v.a values (1, 1, 1), (2, 1, 2);
  begin
    delete from v.s where id = 1;
    ok := not exists (select 1 from v.e) and not exists (select 1 from v.a);
  exception when foreign_key_violation then ok := false;
  end;
  drop table v.a, v.e, v.s;
  return ok;
end $$;
select v.report('B1 erasing a person works with RESTRICT, employment FK created first', v.erase_works('restrict', 'e'));
select v.report('B2 erasing a person works with RESTRICT, assignment FK created first', v.erase_works('restrict', 'a'));

-- ---------------------------------------------------------------- C. declarative rules for assignments
create table v.staff (id int primary key, hospital_id int not null, unique (id, hospital_id));
create table v.unit (id int primary key, hospital_id int not null, unique (id, hospital_id));
create table v.employment (id int primary key, staff_id int not null, unique (id, staff_id));
create table v.assignment (
  id int generated always as identity primary key,
  hospital_id int not null, staff_id int not null, unit_id int not null, employment_id int not null,
  kind text not null, start_date date not null, end_date date,
  check (end_date >= start_date),
  foreign key (staff_id, hospital_id) references v.staff (id, hospital_id),
  foreign key (unit_id, hospital_id) references v.unit (id, hospital_id),
  foreign key (employment_id, staff_id) references v.employment (id, staff_id),
  exclude using gist (staff_id with =, daterange(start_date, end_date, '[]') with &&) where (kind = 'primary'));
insert into v.staff values (1, 1), (2, 1);
insert into v.unit values (10, 1), (11, 1), (20, 2);
insert into v.employment values (100, 1), (200, 2);
create function v.rejects(stmt text, state text) returns boolean language plpgsql as $$
begin
  execute stmt;
  return false;
exception when others then
  return sqlstate = state;
end $$;
insert into v.assignment (hospital_id, staff_id, unit_id, employment_id, kind, start_date, end_date)
values (1, 1, 10, 100, 'primary', '2024-01-01', '2024-06-30'),
       (1, 1, 11, 100, 'primary', '2024-07-01', null),
       (1, 1, 10, 100, 'temporary', '2024-08-01', null);
select v.report('C1 back-to-back primary periods and a parallel temporary one are accepted', count(*) = 3) from v.assignment;
select v.report('C2 overlapping primary period is rejected', v.rejects(
  $q$insert into v.assignment (hospital_id, staff_id, unit_id, employment_id, kind, start_date) values (1, 1, 10, 100, 'primary', '2025-01-01')$q$, '23P01'));
select v.report('C3 unit of another hospital is rejected', v.rejects(
  $q$insert into v.assignment (hospital_id, staff_id, unit_id, employment_id, kind, start_date) values (1, 2, 20, 200, 'primary', '2025-01-01')$q$, '23503'));
select v.report('C4 employment record of another person is rejected', v.rejects(
  $q$insert into v.assignment (hospital_id, staff_id, unit_id, employment_id, kind, start_date) values (1, 2, 10, 100, 'primary', '2025-01-01')$q$, '23503'));

-- evidence document must belong to the same person; deleting it clears only that column (PG15+)
create table v.doc (id int primary key, staff_id int not null, unique (id, staff_id));
create table v.edu (id int primary key, staff_id int not null, evidence_id int,
  foreign key (evidence_id, staff_id) references v.doc (id, staff_id) on delete set null (evidence_id));
insert into v.doc values (1, 1); insert into v.edu values (1, 1, 1);
select v.report('C5 evidence document of another person is rejected', v.rejects('insert into v.edu values (2, 2, 1)', '23503'));
delete from v.doc where id = 1;
select v.report('C6 deleting the document clears only evidence_id', staff_id = 1 and evidence_id is null) from v.edu;

-- erasing a person who has a document used as evidence (CASCADE and SET NULL on the same delete)
create table v.p (id int primary key);
create table v.pdoc (id int primary key, staff_id int not null references v.p on delete cascade, unique (id, staff_id));
create table v.pedu (id int primary key, staff_id int not null references v.p on delete cascade, evidence_id int,
  foreign key (evidence_id, staff_id) references v.pdoc (id, staff_id) on delete set null (evidence_id));
insert into v.p values (1); insert into v.pdoc values (1, 1); insert into v.pedu values (1, 1, 1);
delete from v.p where id = 1;
select v.report('C7 erasing a person with evidence documents leaves nothing behind',
  (select count(*) from v.pdoc) + (select count(*) from v.pedu) = 0);

-- ---------------------------------------------------------------- D. Thai search normalisation
create function v.search_normalize(input text) returns text language sql immutable parallel safe
as $$
  select trim(regexp_replace(
    regexp_replace(
      translate(lower(normalize(coalesce(input, ''), NFKC)),
                U&'\0E50\0E51\0E52\0E53\0E54\0E55\0E56\0E57\0E58\0E59\200B\200C\200D\FEFF', '0123456789'),
      U&'\0E4D([\0E48-\0E4B])\0E32', U&'\\1\0E4D\0E32', 'g'),
    '\s+', ' ', 'g'))
$$;
select v.report('D1 sara am typed as one or two code points matches',
  v.search_normalize(U&'\0E17\0E33') = v.search_normalize(U&'\0E17\0E4D\0E32'));
select v.report('D2 tone mark before or after nikhahit matches',
  v.search_normalize(U&'\0E19\0E49\0E33') = v.search_normalize(U&'\0E19\0E4D\0E49\0E32'));
select v.report('D3 Thai digits, case, zero-width and repeated spaces are unified',
  v.search_normalize(U&'  N\0E50\0E51\200B2 \00A0 Som ') = 'n012 som');

-- ---------------------------------------------------------------- E. closure table under random moves
create table v.units (id int primary key, parent_id int references v.units, check (parent_id <> id));
create table v.paths (ancestor_id int, descendant_id int, depth int, primary key (ancestor_id, descendant_id));
create index on v.paths (descendant_id, depth);
create function v.units_insert() returns trigger language plpgsql as $$
begin
  insert into v.paths select p.ancestor_id, new.id, p.depth + 1 from v.paths p where p.descendant_id = new.parent_id
  union all select new.id, new.id, 0;
  return null;
end $$;
create function v.units_check() returns trigger language plpgsql as $$
begin
  if exists (select 1 from v.paths where ancestor_id = new.id and descendant_id = new.parent_id) then
    raise exception 'cycle' using errcode = '23514';
  end if;
  return new;
end $$;
create function v.units_move() returns trigger language plpgsql as $$
begin
  delete from v.paths
  where descendant_id in (select descendant_id from v.paths where ancestor_id = new.id)
    and ancestor_id in (select ancestor_id from v.paths where descendant_id = new.id and ancestor_id <> new.id);
  insert into v.paths select sup.ancestor_id, sub.descendant_id, sup.depth + sub.depth + 1
  from v.paths sup cross join v.paths sub
  where sup.descendant_id = new.parent_id and sub.ancestor_id = new.id;
  return null;
end $$;
create trigger t1 after insert on v.units for each row execute function v.units_insert();
create trigger t2 before update of parent_id on v.units for each row execute function v.units_check();
create trigger t3 after update of parent_id on v.units for each row execute function v.units_move();
create table v.moves (ok int not null, rejected int not null);
do $$
declare moved int := 0; rejected int := 0;
begin
  perform setseed(0.42);
  insert into v.units values (1, null);
  for i in 2..300 loop insert into v.units values (i, 1 + floor(random() * (i - 1))::int); end loop;
  for i in 1..500 loop
    begin
      update v.units set parent_id = 1 + floor(random() * 300)::int where id = 2 + floor(random() * 299)::int;
      moved := moved + 1;
    exception when check_violation then rejected := rejected + 1;
    end;
  end loop;
  insert into v.moves values (moved, rejected);
end $$;
select 'INFO  E0 random moves applied: ' || ok || ', rejected as cycles: ' || rejected from v.moves;
with recursive r(a, d, depth) as (
  select id, id, 0 from v.units union all select r.a, u.id, r.depth + 1 from r join v.units u on u.parent_id = r.d),
diff as ((select * from r except select * from v.paths) union all (select * from v.paths except select * from r))
select v.report('E1 closure table equals the recursive result after 500 random moves', (select count(*) from diff) = 0);
select v.report('E2 every unit is still reachable from the root',
  (select count(*) from v.paths where ancestor_id = 1) = 300);
rollback;
