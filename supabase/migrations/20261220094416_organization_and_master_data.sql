create table app.hospitals (
  id uuid primary key default app_private.uuid_v7(),
  code text not null unique,
  name_th text not null,
  name_en text,
  status text not null default 'active' check (status in ('active', 'inactive')),
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);

create table app.unit_types (
  id uuid primary key default app_private.uuid_v7(),
  hospital_id uuid not null references app.hospitals on delete restrict,
  code text not null,
  name_th text not null,
  name_en text,
  is_filter_dimension boolean not null default false,
  display_order smallint not null default 0,
  is_active boolean not null default true,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now(),
  unique (hospital_id, code),
  unique (id, hospital_id)
);

create table app.organizational_units (
  id uuid primary key default app_private.uuid_v7(),
  hospital_id uuid not null references app.hospitals on delete restrict,
  parent_unit_id uuid,
  unit_type_id uuid not null,
  code text,
  name_th text not null,
  name_en text,
  short_name text,
  sort_order integer not null default 0,
  status text not null default 'active' check (status in ('active', 'inactive')),
  inactive_since date,
  row_version integer not null default 1,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now(),
  unique (id, hospital_id),
  unique (hospital_id, code),
  check (parent_unit_id <> id),
  check ((status = 'inactive') = (inactive_since is not null)),
  foreign key (parent_unit_id, hospital_id) references app.organizational_units (id, hospital_id) on delete restrict,
  foreign key (unit_type_id, hospital_id) references app.unit_types (id, hospital_id) on delete restrict
);
create index organizational_units_parent_idx on app.organizational_units (parent_unit_id, hospital_id);
create index organizational_units_type_idx on app.organizational_units (unit_type_id, hospital_id);
create unique index organizational_units_one_root_idx on app.organizational_units (hospital_id) where parent_unit_id is null;
create unique index organizational_units_sibling_name_idx
  on app.organizational_units (hospital_id, parent_unit_id, name_th) nulls not distinct where status = 'active';

-- Closure table: every (ancestor, descendant) pair, including each unit with itself.
create table app.organizational_unit_paths (
  hospital_id uuid not null references app.hospitals on delete restrict,
  ancestor_unit_id uuid not null references app.organizational_units on delete cascade,
  descendant_unit_id uuid not null references app.organizational_units on delete cascade,
  depth smallint not null check (depth >= 0),
  created_at timestamptz not null default now(),
  primary key (ancestor_unit_id, descendant_unit_id)
);
create index organizational_unit_paths_descendant_idx on app.organizational_unit_paths (descendant_unit_id, depth);
create index organizational_unit_paths_hospital_idx on app.organizational_unit_paths (hospital_id);

create table app.staff_types (
  id uuid primary key default app_private.uuid_v7(),
  hospital_id uuid not null references app.hospitals on delete restrict,
  code text not null,
  name_th text not null,
  name_en text,
  sort_order smallint not null default 0,
  is_active boolean not null default true,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now(),
  unique (hospital_id, code),
  unique (id, hospital_id)
);

create table app.professional_types (
  id uuid primary key default app_private.uuid_v7(),
  hospital_id uuid not null references app.hospitals on delete restrict,
  parent_type_id uuid,
  code text not null,
  name_th text not null,
  name_en text,
  requires_license boolean not null default false,
  sort_order smallint not null default 0,
  is_active boolean not null default true,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now(),
  unique (hospital_id, code),
  unique (id, hospital_id),
  foreign key (parent_type_id, hospital_id) references app.professional_types (id, hospital_id) on delete restrict
);
create index professional_types_parent_idx on app.professional_types (parent_type_id, hospital_id);

create table app.positions (
  id uuid primary key default app_private.uuid_v7(),
  hospital_id uuid not null references app.hospitals on delete restrict,
  code text,
  name_th text not null,
  name_en text,
  position_level text,
  professional_type_id uuid,
  sort_order smallint not null default 0,
  is_active boolean not null default true,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now(),
  unique (hospital_id, code),
  unique nulls not distinct (hospital_id, name_th, position_level),
  unique (id, hospital_id),
  foreign key (professional_type_id, hospital_id) references app.professional_types (id, hospital_id) on delete restrict
);
create index positions_professional_type_idx on app.positions (professional_type_id, hospital_id);

create table app.skills (
  id uuid primary key default app_private.uuid_v7(),
  hospital_id uuid not null references app.hospitals on delete restrict,
  name_th text not null,
  name_en text,
  category text,
  is_active boolean not null default true,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now(),
  unique (hospital_id, name_th),
  unique (id, hospital_id)
);

-- ---------------------------------------------------------------- unit tree

-- Structural changes of one hospital run one at a time, so two concurrent moves cannot form a cycle.
create function app_private.guard_unit() returns trigger
language plpgsql security definer set search_path = ''
as $$
declare
  open_children integer;
  open_staff integer;
begin
  perform pg_advisory_xact_lock(hashtextextended('org:' || new.hospital_id::text, 0));

  if tg_op = 'UPDATE' then
    if new.hospital_id <> old.hospital_id then
      raise exception 'a unit cannot move to another hospital' using errcode = '23514';
    end if;
    if new.parent_unit_id is distinct from old.parent_unit_id and exists (
      select 1 from app.organizational_unit_paths
      where ancestor_unit_id = new.id and descendant_unit_id = new.parent_unit_id) then
      raise exception 'a unit cannot move under its own descendant' using errcode = '23514', constraint = 'organizational_units_no_cycle';
    end if;
    if new.status = 'inactive' and old.status = 'active' then
      select count(*) into open_children from app.organizational_units where parent_unit_id = new.id and status = 'active';
      select count(*) into open_staff from app.staff_assignments where unit_id = new.id and end_date is null;
      if open_children > 0 or open_staff > 0 then
        raise exception 'unit still has % active sub-units and % people', open_children, open_staff
          using errcode = '23514', constraint = 'organizational_units_empty_before_close';
      end if;
    end if;
  end if;

  if new.status = 'active' and exists (
    select 1 from app.organizational_units where id = new.parent_unit_id and status = 'inactive') then
    raise exception 'the parent unit is inactive' using errcode = '23514', constraint = 'organizational_units_active_parent';
  end if;
  return new;
end $$;

create function app_private.add_unit_paths() returns trigger
language plpgsql security definer set search_path = ''
as $$
begin
  insert into app.organizational_unit_paths (hospital_id, ancestor_unit_id, descendant_unit_id, depth)
  select new.hospital_id, p.ancestor_unit_id, new.id, p.depth + 1
  from app.organizational_unit_paths p
  where p.descendant_unit_id = new.parent_unit_id
  union all
  select new.hospital_id, new.id, new.id, 0;
  return null;
end $$;

create function app_private.move_unit_paths() returns trigger
language plpgsql security definer set search_path = ''
as $$
begin
  delete from app.organizational_unit_paths
  where descendant_unit_id in (select descendant_unit_id from app.organizational_unit_paths where ancestor_unit_id = new.id)
    and ancestor_unit_id in (select ancestor_unit_id from app.organizational_unit_paths
                             where descendant_unit_id = new.id and ancestor_unit_id <> new.id);
  insert into app.organizational_unit_paths (hospital_id, ancestor_unit_id, descendant_unit_id, depth)
  select new.hospital_id, above.ancestor_unit_id, below.descendant_unit_id, above.depth + below.depth + 1
  from app.organizational_unit_paths above
  cross join app.organizational_unit_paths below
  where above.descendant_unit_id = new.parent_unit_id and below.ancestor_unit_id = new.id;
  return null;
end $$;

create trigger guard_unit before insert or update on app.organizational_units
  for each row execute function app_private.guard_unit();
create trigger add_unit_paths after insert on app.organizational_units
  for each row execute function app_private.add_unit_paths();
create trigger move_unit_paths after update of parent_unit_id on app.organizational_units
  for each row when (new.parent_unit_id is distinct from old.parent_unit_id) execute function app_private.move_unit_paths();
