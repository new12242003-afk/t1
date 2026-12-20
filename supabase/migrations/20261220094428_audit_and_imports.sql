-- No foreign keys on purpose: the log must survive changes to what it describes.
create table audit.audit_logs (
  id bigint generated always as identity,
  occurred_at timestamptz not null default now(),
  hospital_id uuid,
  actor_user_id uuid,
  actor_session_id uuid,
  action text not null check (action in ('insert', 'update', 'delete', 'read_personal', 'reveal_national_id',
    'download_document', 'export', 'import_confirm', 'login_success', 'login_failure', 'logout', 'session_revoke',
    'password_reset', 'role_grant', 'role_revoke', 'break_glass_activate', 'permission_denied')),
  entity_type text not null,
  entity_id uuid,
  changes jsonb,
  context jsonb,
  request_id uuid,
  ip_address inet,
  user_agent text,
  primary key (id, occurred_at)
) partition by range (occurred_at);
create index audit_logs_entity_idx on audit.audit_logs (entity_type, entity_id, occurred_at desc);
create index audit_logs_actor_idx on audit.audit_logs (actor_user_id, occurred_at desc);
create index audit_logs_hospital_idx on audit.audit_logs (hospital_id, occurred_at desc);

-- Catches rows if monthly partitions were not created in time, so no action is ever blocked or lost.
create table audit.audit_logs_default partition of audit.audit_logs default;
alter table audit.audit_logs_default enable row level security;

create function audit.ensure_partitions(months_ahead integer) returns integer
language plpgsql security definer set search_path = ''
as $$
declare
  first_day date;
  partition_name text;
  created integer := 0;
begin
  for offset_months in 0..least(months_ahead, 36) loop
    first_day := (date_trunc('month', now()) + make_interval(months => offset_months))::date;
    partition_name := 'audit_logs_' || to_char(first_day, 'YYYY_MM');
    if to_regclass('audit.' || partition_name) is null then
      execute format('create table audit.%I partition of audit.audit_logs for values from (%L) to (%L)',
                     partition_name, first_day, (first_day + interval '1 month')::date);
      execute format('alter table audit.%I enable row level security', partition_name);
      created := created + 1;
    end if;
  end loop;
  return created;
end $$;
select audit.ensure_partitions(24);

create function app_private.context_uuid(setting text) returns uuid
language sql stable set search_path = ''
as $$ select nullif(current_setting(setting, true), '')::uuid $$;

-- Row changes. Trigger arguments name the columns whose values must not be copied into the log.
create function audit.capture_change() returns trigger
language plpgsql security definer set search_path = ''
as $$
declare
  before_row jsonb := case when tg_op <> 'INSERT' then to_jsonb(old) else '{}'::jsonb end;
  after_row jsonb := case when tg_op <> 'DELETE' then to_jsonb(new) else '{}'::jsonb end;
  present jsonb := case when tg_op = 'DELETE' then before_row else after_row end;
  ignored constant text[] := array['created_at', 'updated_at', 'row_version', 'search_text'];
  event text := lower(tg_op);
  diff jsonb;
begin
  -- Role changes have their own action names, so a review of privileges needs no digging in row diffs.
  if tg_table_name = 'user_roles' then
    if tg_op = 'INSERT' then
      event := case when exists (select 1 from app.roles r where r.id = new.role_id and r.code = 'BREAK_GLASS')
                    then 'break_glass_activate' else 'role_grant' end;
    elsif tg_op = 'UPDATE' and old.revoked_at is null and new.revoked_at is not null then
      event := 'role_revoke';
    end if;
  end if;

  select jsonb_object_agg(key, case when key = any (tg_argv) then '"[REDACTED]"'::jsonb
                                    else jsonb_build_object('old', before_row -> key, 'new', after_row -> key) end)
  into diff
  from jsonb_object_keys(before_row || after_row) as key
  where key <> all (ignored) and (before_row -> key) is distinct from (after_row -> key)
    and not (tg_op = 'INSERT' and after_row -> key = 'null'::jsonb);
  if diff is null then return null; end if;

  insert into audit.audit_logs (hospital_id, actor_user_id, actor_session_id, action, entity_type, entity_id, changes, request_id, ip_address)
  values (
    coalesce((present ->> 'hospital_id')::uuid, (present ->> 'default_hospital_id')::uuid,
             (select s.hospital_id from app.staff s where s.id = (present ->> 'staff_id')::uuid)),
    app_private.current_user_id(), app_private.context_uuid('app.session_id'),
    event, tg_table_name, coalesce((present ->> 'id')::uuid, (present ->> 'staff_id')::uuid), diff,
    app_private.context_uuid('app.request_id'), nullif(current_setting('app.ip', true), '')::inet);
  return null;
end $$;

-- Events that are not row changes. The actor comes from the request context, never from the caller.
create function audit.record_event(event_action text, entity_type text, entity_id uuid, hospital_id uuid, context jsonb)
returns void
language plpgsql security definer set search_path = ''
as $$
begin
  if event_action not in ('read_personal', 'download_document', 'export', 'import_confirm', 'login_success',
                          'login_failure', 'logout', 'session_revoke', 'password_reset', 'permission_denied') then
    raise exception 'action % is not recorded through this function', event_action using errcode = '22023';
  end if;
  insert into audit.audit_logs (hospital_id, actor_user_id, actor_session_id, action, entity_type, entity_id, context, request_id, ip_address, user_agent)
  values (record_event.hospital_id, app_private.current_user_id(), app_private.context_uuid('app.session_id'), event_action,
          record_event.entity_type, record_event.entity_id, record_event.context, app_private.context_uuid('app.request_id'),
          nullif(current_setting('app.ip', true), '')::inet, left(nullif(current_setting('app.user_agent', true), ''), 300));
end $$;

create table app.import_jobs (
  id uuid primary key default app_private.uuid_v7(),
  hospital_id uuid not null references app.hospitals on delete restrict,
  import_kind text not null check (import_kind in ('staff_basic')),
  file_format text not null check (file_format in ('xlsx', 'csv')),
  storage_key text not null,
  original_filename text not null,
  file_sha256 bytea not null check (octet_length(file_sha256) = 32),
  detected_encoding text,
  mode text not null check (mode in ('insert_only', 'upsert_by_staff_code')),
  status text not null check (status in ('uploaded', 'validating', 'validated', 'failed', 'confirmed', 'committing', 'completed', 'cancelled', 'expired')),
  total_rows integer not null default 0,
  valid_rows integer not null default 0,
  warning_rows integer not null default 0,
  error_rows integer not null default 0,
  created_by_user_id uuid not null references app.users on delete restrict,
  confirmed_by_user_id uuid references app.users on delete restrict,
  validated_at timestamptz,
  confirmed_at timestamptz,
  completed_at timestamptz,
  purge_after timestamptz not null,
  summary jsonb,
  failure_message text,
  row_version integer not null default 1,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);
create index import_jobs_hospital_idx on app.import_jobs (hospital_id, created_at desc);
create index import_jobs_queue_idx on app.import_jobs (status, created_at) where status in ('uploaded', 'confirmed');
create index import_jobs_created_by_idx on app.import_jobs (created_by_user_id);
create index import_jobs_confirmed_by_idx on app.import_jobs (confirmed_by_user_id);

create table app.import_job_rows (
  id bigint generated always as identity primary key,
  job_id uuid not null references app.import_jobs on delete cascade,
  row_number integer not null,
  raw_data jsonb not null,
  normalized_data jsonb,
  status text not null check (status in ('valid', 'warning', 'error', 'duplicate', 'skipped', 'committed')),
  messages jsonb not null default '[]',
  matched_staff_id uuid references app.staff on delete set null,
  created_at timestamptz not null default now(),
  unique (job_id, row_number)
);
create index import_job_rows_status_idx on app.import_job_rows (job_id, status, row_number);
create index import_job_rows_staff_idx on app.import_job_rows (matched_staff_id);

-- ---------------------------------------------------------------- triggers shared by many tables

do $$
declare
  target record;
begin
  for target in
    select c.table_name, bool_or(c.column_name = 'updated_at') as has_updated_at, bool_or(c.column_name = 'row_version') as has_version
    from information_schema.columns c
    join information_schema.tables t using (table_schema, table_name)
    where c.table_schema = 'app' and t.table_type = 'BASE TABLE'
    group by c.table_name
  loop
    if target.has_updated_at then
      execute format('create trigger touch_updated_at before update on app.%I for each row execute function app_private.touch_updated_at()', target.table_name);
    end if;
    if target.has_version then
      execute format('create trigger bump_row_version before update on app.%I for each row execute function app_private.bump_row_version()', target.table_name);
    end if;
  end loop;

  for target in
    select * from (values
      ('hospitals', ''), ('unit_types', ''), ('organizational_units', ''), ('staff_types', ''), ('professional_types', ''),
      ('positions', ''), ('skills', ''), ('staff', ''), ('staff_contacts', ''), ('employment_records', ''), ('staff_assignments', ''),
      ('education_records', ''), ('professional_licenses', ''), ('training_records', ''), ('staff_skills', ''), ('staff_documents', ''),
      ('roles', ''), ('role_permissions', ''), ('user_roles', ''),
      ('staff_personal_details', $q$'national_id_ciphertext', 'national_id_hmac', 'national_id_last4', 'birth_date', 'address_text', 'personal_phone', 'personal_email'$q$)
    ) as v (table_name, redacted)
  loop
    execute format('create trigger audit_change after insert or update or delete on app.%I for each row execute function audit.capture_change(%s)',
                   target.table_name, target.redacted);
  end loop;
end $$;

-- Sign-in bookkeeping on app.users is logged as login events, so only account changes are captured here.
create trigger audit_change after insert or delete on app.users
  for each row execute function audit.capture_change('password_hash', 'mfa_totp_secret_ciphertext');
create trigger audit_change_update after update of username, email, display_name, staff_id, default_hospital_id, password_hash,
  must_change_password, status, mfa_totp_secret_ciphertext, mfa_enabled_at on app.users
  for each row execute function audit.capture_change('password_hash', 'mfa_totp_secret_ciphertext');
