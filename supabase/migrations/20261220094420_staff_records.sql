create table app.staff (
  id uuid primary key default app_private.uuid_v7(),
  hospital_id uuid not null references app.hospitals on delete restrict,
  staff_code text collate "C" not null check (staff_code ~ '^[A-Za-z0-9._-]{1,32}$'),
  name_prefix_th text,
  first_name_th text collate "th-x-icu" not null check (length(first_name_th) between 1 and 100),
  last_name_th text collate "th-x-icu" not null check (length(last_name_th) between 1 and 100),
  name_prefix_en text,
  first_name_en text,
  last_name_en text,
  professional_type_id uuid,
  current_unit_id uuid,
  current_position_id uuid,
  current_staff_type_id uuid,
  status text not null default 'active' check (status in ('active', 'inactive')),
  inactive_reason text check (inactive_reason in ('resigned', 'retired', 'contract_ended', 'transferred_out', 'deceased', 'other')),
  inactive_since date,
  photo_storage_key text,
  search_text text not null default '',
  row_version integer not null default 1,
  deleted_at timestamptz,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now(),
  unique (hospital_id, staff_code),
  unique (id, hospital_id),
  check ((status = 'inactive') = (inactive_since is not null)),
  foreign key (professional_type_id, hospital_id) references app.professional_types (id, hospital_id) on delete restrict,
  foreign key (current_unit_id, hospital_id) references app.organizational_units (id, hospital_id) on delete restrict,
  foreign key (current_position_id, hospital_id) references app.positions (id, hospital_id) on delete restrict,
  foreign key (current_staff_type_id, hospital_id) references app.staff_types (id, hospital_id) on delete restrict
);
comment on column app.staff.current_unit_id is 'Maintained by a trigger from the open primary assignment.';
comment on column app.staff.search_text is 'Maintained by a trigger: normalized name, staff code and position.';
create index staff_name_idx on app.staff (hospital_id, first_name_th, last_name_th, id) where deleted_at is null;
create index staff_updated_idx on app.staff (hospital_id, updated_at desc, id desc) where deleted_at is null;
create index staff_search_idx on app.staff using gin (search_text extensions.gin_trgm_ops) where deleted_at is null;
create index staff_unit_idx on app.staff (current_unit_id, hospital_id);
create index staff_position_idx on app.staff (current_position_id, hospital_id);
create index staff_staff_type_idx on app.staff (current_staff_type_id, hospital_id);
create index staff_professional_type_idx on app.staff (professional_type_id, hospital_id);

create table app.staff_personal_details (
  staff_id uuid primary key,
  hospital_id uuid not null,
  national_id_ciphertext bytea,
  national_id_hmac bytea,
  national_id_last4 text check (national_id_last4 ~ '^[0-9]{4}$'),
  crypto_key_version smallint,
  birth_date date check (birth_date > '1900-01-01'),
  address_text text,
  personal_phone text check (personal_phone ~ '^[0-9+() -]{5,30}$'),
  personal_email text,
  row_version integer not null default 1,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now(),
  unique (hospital_id, national_id_hmac),
  foreign key (staff_id, hospital_id) references app.staff (id, hospital_id) on delete cascade
);

create table app.staff_contacts (
  id uuid primary key default app_private.uuid_v7(),
  staff_id uuid not null references app.staff on delete cascade,
  contact_type text not null check (contact_type in ('work_phone', 'extension', 'work_mobile', 'work_email', 'other')),
  value text not null check (length(value) between 1 and 200),
  label text,
  is_primary boolean not null default false,
  sort_order smallint not null default 0,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);
create index staff_contacts_staff_idx on app.staff_contacts (staff_id);
create unique index staff_contacts_primary_idx on app.staff_contacts (staff_id, contact_type) where is_primary;

create table app.employment_records (
  id uuid primary key default app_private.uuid_v7(),
  hospital_id uuid not null,
  staff_id uuid not null,
  staff_type_id uuid not null,
  start_date date not null,
  end_date date check (end_date >= start_date),
  end_reason text check (end_reason in ('resigned', 'retired', 'contract_ended', 'transferred_out', 'terminated', 'deceased', 'other')),
  appointment_order_ref text,
  notes text,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now(),
  unique (id, staff_id),
  foreign key (staff_id, hospital_id) references app.staff (id, hospital_id) on delete cascade,
  foreign key (staff_type_id, hospital_id) references app.staff_types (id, hospital_id) on delete restrict
);
create unique index employment_records_one_open_idx on app.employment_records (staff_id) where end_date is null;
create index employment_records_staff_idx on app.employment_records (staff_id, start_date desc);
create index employment_records_staff_type_idx on app.employment_records (staff_type_id, hospital_id);

create table app.staff_assignments (
  id uuid primary key default app_private.uuid_v7(),
  hospital_id uuid not null,
  staff_id uuid not null,
  employment_record_id uuid not null,
  unit_id uuid not null,
  position_id uuid,
  assignment_kind text not null check (assignment_kind in ('primary', 'secondary', 'temporary')),
  unit_role text not null default 'member' check (unit_role in ('member', 'head', 'acting_head', 'deputy_head')),
  start_date date not null,
  end_date date check (end_date >= start_date),
  order_ref text,
  notes text,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now(),
  foreign key (staff_id, hospital_id) references app.staff (id, hospital_id) on delete cascade,
  foreign key (employment_record_id, staff_id) references app.employment_records (id, staff_id) on delete restrict,
  foreign key (unit_id, hospital_id) references app.organizational_units (id, hospital_id) on delete restrict,
  foreign key (position_id, hospital_id) references app.positions (id, hospital_id) on delete restrict,
  constraint staff_assignments_primary_no_overlap
    exclude using gist (staff_id extensions.gist_uuid_ops with =, daterange(start_date, end_date, '[]') with &&)
    where (assignment_kind = 'primary')
);
create unique index staff_assignments_one_primary_idx on app.staff_assignments (staff_id) where assignment_kind = 'primary' and end_date is null;
create unique index staff_assignments_one_head_idx on app.staff_assignments (unit_id) where unit_role in ('head', 'acting_head') and end_date is null;
create index staff_assignments_staff_idx on app.staff_assignments (staff_id, start_date desc);
create index staff_assignments_unit_idx on app.staff_assignments (unit_id, end_date);
create index staff_assignments_position_idx on app.staff_assignments (position_id, hospital_id);
create index staff_assignments_employment_idx on app.staff_assignments (employment_record_id, staff_id);

create table app.staff_documents (
  id uuid primary key default app_private.uuid_v7(),
  staff_id uuid not null references app.staff on delete cascade,
  document_type text not null check (document_type in ('education_certificate', 'license_copy', 'training_certificate',
    'appointment_order', 'id_card_copy', 'house_registration_copy', 'other')),
  classification text not null check (classification in ('internal', 'restricted')),
  storage_key text not null unique,
  original_filename text not null check (length(original_filename) <= 255),
  content_type text not null check (content_type in ('application/pdf', 'image/jpeg', 'image/png', 'image/webp')),
  size_bytes bigint not null check (size_bytes > 0 and size_bytes <= 10485760),
  sha256 bytea not null check (octet_length(sha256) = 32),
  deleted_at timestamptz,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now(),
  unique (id, staff_id),
  check (document_type not in ('id_card_copy', 'house_registration_copy') or classification = 'restricted')
);
create index staff_documents_staff_idx on app.staff_documents (staff_id);

create table app.education_records (
  id uuid primary key default app_private.uuid_v7(),
  staff_id uuid not null references app.staff on delete cascade,
  education_level text not null check (education_level in ('below_bachelor', 'diploma', 'bachelor', 'graduate_diploma', 'master', 'doctorate', 'other')),
  degree_name text,
  major text,
  institution text not null,
  country_code text check (country_code ~ '^[A-Z]{2}$'),
  graduation_year smallint check (graduation_year between 1900 and 2200),
  is_highest boolean not null default false,
  evidence_document_id uuid,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now(),
  foreign key (evidence_document_id, staff_id) references app.staff_documents (id, staff_id) on delete set null (evidence_document_id)
);
create unique index education_records_one_highest_idx on app.education_records (staff_id) where is_highest;
create index education_records_staff_idx on app.education_records (staff_id);
create index education_records_evidence_idx on app.education_records (evidence_document_id, staff_id);

create table app.professional_licenses (
  id uuid primary key default app_private.uuid_v7(),
  hospital_id uuid not null,
  staff_id uuid not null,
  professional_type_id uuid,
  license_name text not null,
  license_number text not null,
  issuing_body text not null,
  issued_date date,
  expiry_date date check (expiry_date >= issued_date),
  administrative_status text not null default 'active' check (administrative_status in ('active', 'suspended', 'revoked')),
  verified_at timestamptz,
  evidence_document_id uuid,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now(),
  unique (staff_id, issuing_body, license_number),
  foreign key (staff_id, hospital_id) references app.staff (id, hospital_id) on delete cascade,
  foreign key (professional_type_id, hospital_id) references app.professional_types (id, hospital_id) on delete restrict,
  foreign key (evidence_document_id, staff_id) references app.staff_documents (id, staff_id) on delete set null (evidence_document_id)
);
create index professional_licenses_expiry_idx on app.professional_licenses (expiry_date)
  where administrative_status = 'active' and expiry_date is not null;
create index professional_licenses_type_idx on app.professional_licenses (professional_type_id, hospital_id);
create index professional_licenses_evidence_idx on app.professional_licenses (evidence_document_id, staff_id);

create table app.training_records (
  id uuid primary key default app_private.uuid_v7(),
  staff_id uuid not null references app.staff on delete cascade,
  course_name text not null,
  provider text,
  start_date date not null,
  end_date date check (end_date >= start_date),
  hours numeric(6, 2) check (hours >= 0),
  credit_units numeric(6, 2) check (credit_units >= 0),
  certificate_no text,
  evidence_document_id uuid,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now(),
  foreign key (evidence_document_id, staff_id) references app.staff_documents (id, staff_id) on delete set null (evidence_document_id)
);
create index training_records_staff_idx on app.training_records (staff_id, start_date desc);
create index training_records_evidence_idx on app.training_records (evidence_document_id, staff_id);

create table app.staff_skills (
  hospital_id uuid not null,
  staff_id uuid not null,
  skill_id uuid not null,
  proficiency text check (proficiency in ('basic', 'intermediate', 'advanced', 'expert')),
  notes text,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now(),
  primary key (staff_id, skill_id),
  foreign key (staff_id, hospital_id) references app.staff (id, hospital_id) on delete cascade,
  foreign key (skill_id, hospital_id) references app.skills (id, hospital_id) on delete restrict
);
create index staff_skills_skill_idx on app.staff_skills (skill_id, hospital_id);

-- ---------------------------------------------------------------- derived columns on app.staff

create function app_private.set_staff_search_text() returns trigger
language plpgsql security definer set search_path = ''
as $$
begin
  new.search_text := app_private.search_normalize(concat_ws(' ',
    new.first_name_th, new.last_name_th, new.first_name_en, new.last_name_en, new.staff_code,
    (select p.name_th from app.positions p where p.id = new.current_position_id)));
  return new;
end $$;
create trigger set_search_text before insert or update on app.staff
  for each row execute function app_private.set_staff_search_text();

create function app_private.refresh_position_search_text() returns trigger
language plpgsql security definer set search_path = ''
as $$
begin
  update app.staff set search_text = '' where current_position_id = new.id;
  return null;
end $$;
create trigger refresh_search_text after update of name_th on app.positions
  for each row when (new.name_th is distinct from old.name_th) execute function app_private.refresh_position_search_text();

create function app_private.sync_current_assignment() returns trigger
language plpgsql security definer set search_path = ''
as $$
declare
  person uuid := case when tg_op = 'DELETE' then old.staff_id else new.staff_id end;
  open_unit uuid;
  open_position uuid;
begin
  select a.unit_id, a.position_id into open_unit, open_position
  from app.staff_assignments a
  where a.staff_id = person and a.assignment_kind = 'primary' and a.end_date is null;
  update app.staff s set current_unit_id = open_unit, current_position_id = open_position
  where s.id = person and (s.current_unit_id, s.current_position_id) is distinct from (open_unit, open_position);
  return null;
end $$;
create trigger sync_current after insert or update or delete on app.staff_assignments
  for each row execute function app_private.sync_current_assignment();

create function app_private.sync_current_employment() returns trigger
language plpgsql security definer set search_path = ''
as $$
declare
  person uuid := case when tg_op = 'DELETE' then old.staff_id else new.staff_id end;
  open_type uuid;
begin
  select e.staff_type_id into open_type from app.employment_records e where e.staff_id = person and e.end_date is null;
  update app.staff s set current_staff_type_id = open_type
  where s.id = person and s.current_staff_type_id is distinct from open_type;
  return null;
end $$;
create trigger sync_current after insert or update or delete on app.employment_records
  for each row execute function app_private.sync_current_employment();

create function app_private.require_active_unit() returns trigger
language plpgsql security definer set search_path = ''
as $$
begin
  if new.end_date is null and exists (
    select 1 from app.organizational_units where id = new.unit_id and status = 'inactive') then
    raise exception 'the unit is inactive' using errcode = '23514', constraint = 'staff_assignments_active_unit';
  end if;
  return new;
end $$;
create trigger require_active_unit before insert or update of unit_id, end_date on app.staff_assignments
  for each row execute function app_private.require_active_unit();
