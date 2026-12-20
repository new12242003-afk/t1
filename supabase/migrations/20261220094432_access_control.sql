-- Row level security, grants and the functions they rely on.
-- Permission mapping: docs/phase-2/02-rls-and-privileges.md

-- ---------------------------------------------------------------- helpers
-- They read the caller from the transaction context and never take a user id as a parameter.

create function app_private.active_grants(perm text)
returns table (scope_kind text, hospital_id uuid, scope_unit_id uuid)
language sql stable security definer set search_path = ''
as $$
  select ur.scope_kind, ur.hospital_id, ur.scope_unit_id
  from app.user_roles ur
  join app.users u on u.id = ur.user_id and u.status = 'active'
  join app.role_permissions rp on rp.role_id = ur.role_id and rp.permission_code = perm
  where ur.user_id = app_private.current_user_id()
    and ur.revoked_at is null
    and (ur.expires_at is null or ur.expires_at > now())
$$;

create function app_private.current_staff_id() returns uuid
language sql stable security definer set search_path = ''
as $$ select u.staff_id from app.users u where u.id = app_private.current_user_id() $$;

create function app_private.has_system(perm text) returns boolean
language sql stable security definer set search_path = ''
as $$ select exists (select 1 from app_private.active_grants(perm) g where g.scope_kind = 'system') $$;

-- Hospitals where the permission covers everything, not just one unit.
create function app_private.hospitals_with(perm text) returns uuid[]
language sql stable security definer set search_path = ''
as $$
  select coalesce(array_agg(distinct h.id), '{}')
  from app_private.active_grants(perm) g
  join app.hospitals h on g.scope_kind = 'system' or (g.scope_kind = 'hospital' and h.id = g.hospital_id)
$$;

-- Hospitals where the user holds the permission in any scope, including a single unit.
create function app_private.hospitals_in_reach(perm text) returns uuid[]
language sql stable security definer set search_path = ''
as $$
  select coalesce(array_agg(distinct h.id), '{}')
  from app_private.active_grants(perm) g
  join app.hospitals h on g.scope_kind = 'system' or h.id = g.hospital_id
$$;

create function app_private.member_hospitals() returns uuid[]
language sql stable security definer set search_path = ''
as $$
  select coalesce(array_agg(distinct h.id), '{}')
  from app.user_roles ur
  join app.users u on u.id = ur.user_id and u.status = 'active'
  join app.hospitals h on ur.scope_kind = 'system' or h.id = ur.hospital_id
  where ur.user_id = app_private.current_user_id()
    and ur.revoked_at is null and (ur.expires_at is null or ur.expires_at > now())
$$;

create function app_private.can_access_unit(perm text, target_unit_id uuid) returns boolean
language sql stable security definer set search_path = ''
as $$
  select exists (
    select 1
    from app_private.active_grants(perm) g
    join app.organizational_units u on u.id = target_unit_id
    where g.scope_kind = 'system'
       or (g.scope_kind = 'hospital' and g.hospital_id = u.hospital_id)
       or (g.scope_kind = 'unit' and exists (
            select 1 from app.organizational_unit_paths p
            where p.ancestor_unit_id = g.scope_unit_id and p.descendant_unit_id = u.id)))
$$;

create function app_private.can_access_staff(perm text, target_staff_id uuid) returns boolean
language sql stable security definer set search_path = ''
as $$
  select exists (
    select 1
    from app_private.active_grants(perm) g
    join app.staff s on s.id = target_staff_id
    where g.scope_kind = 'system'
       or (g.scope_kind = 'hospital' and g.hospital_id = s.hospital_id)
       or (g.scope_kind = 'unit' and exists (
            select 1
            from app.staff_assignments a
            join app.organizational_unit_paths p on p.descendant_unit_id = a.unit_id and p.ancestor_unit_id = g.scope_unit_id
            where a.staff_id = s.id and a.end_date is null)))
$$;

-- A role can be granted only by someone who already holds all of it. Admin roles stay with system admins.
create function app_private.can_grant_role(target_role_id uuid, target_hospital_id uuid) returns boolean
language sql stable security definer set search_path = ''
as $$
  select app_private.has_system('role.assign') or (
    target_hospital_id = any (app_private.hospitals_with('role.assign'))
    and exists (select 1 from app.roles r where r.id = target_role_id and r.code <> 'BREAK_GLASS')
    and not exists (
      select 1 from app.role_permissions rp
      where rp.role_id = target_role_id
        and (rp.permission_code = 'role.assign' or not target_hospital_id = any (app_private.hospitals_with(rp.permission_code)))))
$$;

-- Resetting someone's password is as strong as holding their roles, so it follows the same rule.
create function app_private.can_manage_user(target_user_id uuid) returns boolean
language sql stable security definer set search_path = ''
as $$
  select app_private.has_system('user.manage') or exists (
    select 1 from app.users u
    where u.id = target_user_id
      and u.default_hospital_id = any (app_private.hospitals_with('user.manage'))
      and not exists (
        select 1 from app.user_roles ur
        where ur.user_id = u.id and ur.revoked_at is null and (ur.expires_at is null or ur.expires_at > now())
          and not coalesce(app_private.can_grant_role(ur.role_id, ur.hospital_id), false)))
$$;

create function app_private.keep_one_super_admin() returns trigger
language plpgsql security definer set search_path = ''
as $$
begin
  if exists (select 1 from app.roles where code = 'SUPER_ADMIN') and not exists (
    select 1 from app.user_roles ur
    join app.roles r on r.id = ur.role_id and r.code = 'SUPER_ADMIN'
    join app.users u on u.id = ur.user_id and u.status = 'active'
    where ur.revoked_at is null and (ur.expires_at is null or ur.expires_at > now())) then
    raise exception 'at least one active super admin is required' using errcode = '23514', constraint = 'users_keep_one_super_admin';
  end if;
  return null;
end $$;
create trigger keep_one_super_admin after update of revoked_at, expires_at, role_id or delete on app.user_roles
  for each row execute function app_private.keep_one_super_admin();
create trigger keep_one_super_admin after update of status on app.users
  for each row when (new.status = 'disabled') execute function app_private.keep_one_super_admin();

-- ---------------------------------------------------------------- functions that are the only way to some data

create function app.reveal_national_id(target_staff_id uuid, reason text) returns bytea
language plpgsql security definer set search_path = ''
as $$
declare
  result bytea;
  hospital uuid;
begin
  if length(trim(coalesce(reason, ''))) < 10 then
    raise exception 'a reason is required' using errcode = '22023';
  end if;
  if not app_private.can_access_staff('staff.national_id.reveal', target_staff_id) then
    raise exception 'not found' using errcode = 'P0002';
  end if;
  select d.national_id_ciphertext, d.hospital_id into result, hospital
  from app.staff_personal_details d where d.staff_id = target_staff_id;
  if result is null then raise exception 'not found' using errcode = 'P0002'; end if;
  insert into audit.audit_logs (hospital_id, actor_user_id, actor_session_id, action, entity_type, entity_id, context, request_id, ip_address)
  values (hospital, app_private.current_user_id(), app_private.context_uuid('app.session_id'), 'reveal_national_id',
          'staff_personal_details', target_staff_id, jsonb_build_object('reason', reason),
          app_private.context_uuid('app.request_id'), nullif(current_setting('app.ip', true), '')::inet);
  return result;
end $$;

-- Who leads each unit is directory information; the rest of the assignment history is not.
create function app.current_unit_heads(target_hospital_id uuid)
returns table (unit_id uuid, staff_id uuid, full_name text, position_name text)
language sql stable security definer set search_path = ''
as $$
  select a.unit_id, s.id, concat_ws(' ', concat(s.name_prefix_th, s.first_name_th), s.last_name_th), p.name_th
  from app.staff_assignments a
  join app.staff s on s.id = a.staff_id and s.deleted_at is null and s.status = 'active'
  left join app.positions p on p.id = a.position_id
  where a.hospital_id = target_hospital_id and a.end_date is null and a.unit_role in ('head', 'acting_head')
    and target_hospital_id = any (app_private.hospitals_in_reach('org.read'))
$$;

-- LIKE patterns, one per word typed in the search box. Wildcards in the input are matched literally.
create function app.search_patterns(input text) returns text[]
language sql immutable parallel safe security definer set search_path = ''
as $$
  select coalesce(array_agg('%' || replace(replace(replace(word, '\', '\\'), '%', '\%'), '_', '\_') || '%'), '{}')
  from regexp_split_to_table(app_private.search_normalize(left(input, 200)), ' ') as word
  where word <> ''
$$;

-- ---------------------------------------------------------------- RLS on every table

do $$
declare target record;
begin
  for target in
    select n.nspname, c.relname from pg_class c join pg_namespace n on n.oid = c.relnamespace
    where n.nspname in ('app', 'audit') and c.relkind in ('r', 'p')
  loop
    execute format('alter table %I.%I enable row level security', target.nspname, target.relname);
    execute format('alter table %I.%I force row level security', target.nspname, target.relname);
  end loop;
end $$;

revoke execute on all functions in schema app, audit, app_private from public;

-- ---------------------------------------------------------------- app_auth: sign-in only, no personnel data

grant select on app.users, app.user_sessions, app.user_roles, app.roles, app.role_permissions, app.hospitals to app_auth;
grant update (password_hash, must_change_password, password_changed_at, failed_login_count, locked_until,
              mfa_totp_secret_ciphertext, mfa_enabled_at, last_login_at) on app.users to app_auth;
grant insert (id, user_id, token_hash, auth_level, idle_expires_at, absolute_expires_at, ip_address, user_agent),
      update (last_seen_at, idle_expires_at, revoked_at, revoke_reason) on app.user_sessions to app_auth;
create policy auth_read on app.users for select to app_auth using (true);
create policy auth_update on app.users for update to app_auth using (true) with check (true);
create policy auth_read on app.user_sessions for select to app_auth using (true);
create policy auth_insert on app.user_sessions for insert to app_auth with check (true);
create policy auth_update on app.user_sessions for update to app_auth using (true) with check (true);
create policy auth_read on app.user_roles for select to app_auth using (true);
create policy auth_read on app.roles for select to app_auth using (true);
create policy auth_read on app.role_permissions for select to app_auth using (true);
create policy auth_read on app.hospitals for select to app_auth using (true);

-- ---------------------------------------------------------------- app_user: every signed-in request

grant execute on function
  app_private.uuid_v7(), app_private.search_normalize(text), app_private.current_user_id(), app_private.current_staff_id(),
  app_private.has_system(text), app_private.hospitals_with(text), app_private.hospitals_in_reach(text), app_private.member_hospitals(),
  app_private.can_access_unit(text, uuid), app_private.can_access_staff(text, uuid),
  app_private.can_grant_role(uuid, uuid), app_private.can_manage_user(uuid)
  to app_user;
grant execute on function app.reveal_national_id(uuid, text), app.current_unit_heads(uuid), app.search_patterns(text) to app_user;
grant execute on function audit.record_event(text, text, uuid, uuid, jsonb) to app_user, app_auth;
grant execute on function app_private.uuid_v7() to app_auth, app_worker;

-- organization
grant select on app.hospitals to app_user;
grant insert (id, code, name_th, name_en, status), update (code, name_th, name_en, status) on app.hospitals to app_user;
create policy read on app.hospitals for select to app_user using (id = any ((select app_private.member_hospitals())::uuid[]));
create policy add on app.hospitals for insert to app_user with check ((select app_private.has_system('hospital.manage')));
create policy edit on app.hospitals for update to app_user
  using (id = any ((select app_private.hospitals_with('hospital.manage'))::uuid[]))
  with check (id = any ((select app_private.hospitals_with('hospital.manage'))::uuid[]));

grant select on app.unit_types, app.organizational_units, app.organizational_unit_paths to app_user;
grant insert (id, hospital_id, code, name_th, name_en, is_filter_dimension, display_order, is_active),
      update (code, name_th, name_en, is_filter_dimension, display_order, is_active) on app.unit_types to app_user;
grant insert (id, hospital_id, parent_unit_id, unit_type_id, code, name_th, name_en, short_name, sort_order),
      update (parent_unit_id, unit_type_id, code, name_th, name_en, short_name, sort_order, status, inactive_since)
  on app.organizational_units to app_user;
create policy read on app.organizational_unit_paths for select to app_user
  using (hospital_id = any ((select app_private.hospitals_in_reach('org.read'))::uuid[]));

do $$
declare target text;
begin
  foreach target in array array['unit_types', 'organizational_units'] loop
    execute format($q$create policy read on app.%I for select to app_user
      using (hospital_id = any ((select app_private.hospitals_in_reach('org.read'))::uuid[]))$q$, target);
    execute format($q$create policy add on app.%I for insert to app_user
      with check (hospital_id = any ((select app_private.hospitals_with('org.manage'))::uuid[]))$q$, target);
    execute format($q$create policy edit on app.%I for update to app_user
      using (hospital_id = any ((select app_private.hospitals_with('org.manage'))::uuid[]))
      with check (hospital_id = any ((select app_private.hospitals_with('org.manage'))::uuid[]))$q$, target);
  end loop;

  -- master data: every member reads, HR admins maintain
  foreach target in array array['staff_types', 'professional_types', 'positions', 'skills'] loop
    execute format('grant select, insert, update on app.%I to app_user', target);
    execute format($q$create policy read on app.%I for select to app_user
      using (hospital_id = any ((select app_private.member_hospitals())::uuid[]))$q$, target);
    execute format($q$create policy add on app.%I for insert to app_user
      with check (hospital_id = any ((select app_private.hospitals_with('master_data.manage'))::uuid[]))$q$, target);
    execute format($q$create policy edit on app.%I for update to app_user
      using (hospital_id = any ((select app_private.hospitals_with('master_data.manage'))::uuid[]))
      with check (hospital_id = any ((select app_private.hospitals_with('master_data.manage'))::uuid[]))$q$, target);
  end loop;
end $$;

-- staff directory (D1)
grant select on app.staff to app_user;
grant insert (id, hospital_id, staff_code, name_prefix_th, first_name_th, last_name_th, name_prefix_en, first_name_en, last_name_en,
              professional_type_id, photo_storage_key),
      update (staff_code, name_prefix_th, first_name_th, last_name_th, name_prefix_en, first_name_en, last_name_en,
              professional_type_id, photo_storage_key, status, inactive_reason, inactive_since, deleted_at) on app.staff to app_user;
create policy read on app.staff for select to app_user using (
  deleted_at is null and (
    hospital_id = any ((select app_private.hospitals_with('staff.directory.read'))::uuid[])
    or app_private.can_access_staff('staff.directory.read', id)));
create policy add on app.staff for insert to app_user
  with check (hospital_id = any ((select app_private.hospitals_in_reach('staff.create'))::uuid[]));
create policy edit on app.staff for update to app_user
  using (app_private.can_access_staff('staff.update', id) or app_private.can_access_staff('staff.deactivate', id))
  with check (app_private.can_access_staff('staff.update', id) or app_private.can_access_staff('staff.deactivate', id));

grant select, insert, update, delete on app.staff_contacts to app_user;
create policy read on app.staff_contacts for select to app_user
  using (exists (select 1 from app.staff s where s.id = staff_id));
create policy add on app.staff_contacts for insert to app_user
  with check (app_private.can_access_staff('staff.update', staff_id) or staff_id = (select app_private.current_staff_id()));
create policy edit on app.staff_contacts for update to app_user
  using (app_private.can_access_staff('staff.update', staff_id) or staff_id = (select app_private.current_staff_id()))
  with check (app_private.can_access_staff('staff.update', staff_id) or staff_id = (select app_private.current_staff_id()));
create policy remove on app.staff_contacts for delete to app_user
  using (app_private.can_access_staff('staff.update', staff_id) or staff_id = (select app_private.current_staff_id()));

-- personal details (D3): the encrypted national ID is never selectable
grant select (staff_id, hospital_id, national_id_last4, birth_date, address_text, personal_phone, personal_email, row_version, created_at, updated_at),
      insert (staff_id, hospital_id, national_id_ciphertext, national_id_hmac, national_id_last4, crypto_key_version, birth_date, address_text, personal_phone, personal_email),
      update (national_id_ciphertext, national_id_hmac, national_id_last4, crypto_key_version, birth_date, address_text, personal_phone, personal_email)
  on app.staff_personal_details to app_user;
create policy read on app.staff_personal_details for select to app_user
  using (app_private.can_access_staff('staff.personal.read', staff_id) or staff_id = (select app_private.current_staff_id()));
create policy add on app.staff_personal_details for insert to app_user
  with check (app_private.can_access_staff('staff.personal.update', staff_id));
create policy edit on app.staff_personal_details for update to app_user
  using (app_private.can_access_staff('staff.personal.update', staff_id))
  with check (app_private.can_access_staff('staff.personal.update', staff_id));

-- professional history (D2)
grant select, insert, update on app.employment_records, app.staff_assignments to app_user;
create policy read on app.employment_records for select to app_user
  using (app_private.can_access_staff('staff.professional.read', staff_id) or staff_id = (select app_private.current_staff_id()));
create policy add on app.employment_records for insert to app_user
  with check (hospital_id = any ((select app_private.hospitals_in_reach('staff.employment.manage'))::uuid[]));
create policy edit on app.employment_records for update to app_user
  using (app_private.can_access_staff('staff.employment.manage', staff_id))
  with check (app_private.can_access_staff('staff.employment.manage', staff_id));
create policy read on app.staff_assignments for select to app_user
  using (app_private.can_access_staff('staff.professional.read', staff_id) or staff_id = (select app_private.current_staff_id()));
create policy add on app.staff_assignments for insert to app_user
  with check (app_private.can_access_unit('staff.employment.manage', unit_id));
create policy edit on app.staff_assignments for update to app_user
  using (app_private.can_access_staff('staff.employment.manage', staff_id))
  with check (app_private.can_access_unit('staff.employment.manage', unit_id));

do $$
declare target text;
begin
  foreach target in array array['education_records', 'professional_licenses', 'training_records', 'staff_skills'] loop
    execute format('grant select, insert, update, delete on app.%I to app_user', target);
    execute format($q$create policy read on app.%I for select to app_user
      using (app_private.can_access_staff('staff.professional.read', staff_id) or staff_id = (select app_private.current_staff_id()))$q$, target);
    execute format($q$create policy add on app.%I for insert to app_user
      with check (app_private.can_access_staff('staff.qualification.manage', staff_id))$q$, target);
    execute format($q$create policy edit on app.%I for update to app_user
      using (app_private.can_access_staff('staff.qualification.manage', staff_id))
      with check (app_private.can_access_staff('staff.qualification.manage', staff_id))$q$, target);
    execute format($q$create policy remove on app.%I for delete to app_user
      using (app_private.can_access_staff('staff.qualification.manage', staff_id))$q$, target);
  end loop;
end $$;

grant select, insert on app.staff_documents to app_user;
grant update (document_type, classification, original_filename, deleted_at) on app.staff_documents to app_user;
create policy read on app.staff_documents for select to app_user using (
  app_private.can_access_staff(case classification when 'internal' then 'staff.document.read_internal' else 'staff.document.read_restricted' end, staff_id)
  or staff_id = (select app_private.current_staff_id()));
create policy add on app.staff_documents for insert to app_user with check (
  app_private.can_access_staff('staff.document.manage', staff_id) and
  app_private.can_access_staff(case classification when 'internal' then 'staff.document.read_internal' else 'staff.document.read_restricted' end, staff_id));
create policy edit on app.staff_documents for update to app_user
  using (app_private.can_access_staff('staff.document.manage', staff_id) and
    app_private.can_access_staff(case classification when 'internal' then 'staff.document.read_internal' else 'staff.document.read_restricted' end, staff_id))
  with check (app_private.can_access_staff('staff.document.manage', staff_id) and
    app_private.can_access_staff(case classification when 'internal' then 'staff.document.read_internal' else 'staff.document.read_restricted' end, staff_id));

-- accounts: secrets are never selectable for this role
grant select (id, username, email, display_name, staff_id, default_hospital_id, must_change_password, password_changed_at, status,
              failed_login_count, locked_until, mfa_enabled_at, last_login_at, row_version, created_at, updated_at),
      insert (id, username, email, display_name, staff_id, default_hospital_id, password_hash, must_change_password),
      update (username, email, display_name, staff_id, default_hospital_id, password_hash, must_change_password, password_changed_at,
              status, failed_login_count, locked_until, mfa_totp_secret_ciphertext, mfa_enabled_at)
  on app.users to app_user;
create policy read on app.users for select to app_user using (
  id = (select app_private.current_user_id())
  or default_hospital_id = any ((select app_private.hospitals_with('user.read'))::uuid[])
  or (select app_private.has_system('user.read')));
create policy add on app.users for insert to app_user with check (
  default_hospital_id = any ((select app_private.hospitals_with('user.manage'))::uuid[]) or (select app_private.has_system('user.manage')));
create policy edit on app.users for update to app_user
  using (app_private.can_manage_user(id))
  with check (default_hospital_id = any ((select app_private.hospitals_with('user.manage'))::uuid[]) or (select app_private.has_system('user.manage')));

grant select (id, user_id, auth_level, last_seen_at, idle_expires_at, absolute_expires_at, revoked_at, revoke_reason, ip_address, user_agent, created_at),
      update (revoked_at, revoke_reason) on app.user_sessions to app_user;
create policy read on app.user_sessions for select to app_user
  using (user_id = (select app_private.current_user_id()) or app_private.can_manage_user(user_id));
create policy edit on app.user_sessions for update to app_user
  using (user_id = (select app_private.current_user_id()) or app_private.can_manage_user(user_id))
  with check (user_id = (select app_private.current_user_id()) or app_private.can_manage_user(user_id));

grant select on app.roles, app.permissions, app.role_permissions, app.user_roles to app_user;
grant insert (id, code, name_th, description, allowed_scope_kinds), update (name_th, description, allowed_scope_kinds) on app.roles to app_user;
grant insert, delete on app.role_permissions to app_user;
grant insert (id, user_id, role_id, scope_kind, hospital_id, scope_unit_id, granted_by_user_id, expires_at, reason),
      update (revoked_at) on app.user_roles to app_user;
create policy read on app.roles for select to app_user using ((select app_private.current_user_id()) is not null);
create policy read on app.permissions for select to app_user using ((select app_private.current_user_id()) is not null);
create policy read on app.role_permissions for select to app_user using ((select app_private.current_user_id()) is not null);
create policy add on app.roles for insert to app_user with check ((select app_private.has_system('role.manage')));
create policy edit on app.roles for update to app_user
  using ((select app_private.has_system('role.manage'))) with check ((select app_private.has_system('role.manage')));
create policy add on app.role_permissions for insert to app_user with check ((select app_private.has_system('role.manage')));
create policy remove on app.role_permissions for delete to app_user using ((select app_private.has_system('role.manage')));
create policy read on app.user_roles for select to app_user using (
  user_id = (select app_private.current_user_id())
  or hospital_id = any ((select app_private.hospitals_with('user.read'))::uuid[])
  or (select app_private.has_system('user.read')));
create policy add on app.user_roles for insert to app_user with check (
  granted_by_user_id = (select app_private.current_user_id()) and case
    when user_id = (select app_private.current_user_id())
      then (select app_private.has_system('role.manage')) and role_id = (select r.id from app.roles r where r.code = 'BREAK_GLASS')
    else app_private.can_grant_role(role_id, hospital_id) end);
create policy edit on app.user_roles for update to app_user
  using (app_private.can_grant_role(role_id, hospital_id)) with check (app_private.can_grant_role(role_id, hospital_id));

-- import
grant select, insert, update on app.import_jobs to app_user;
grant select on app.import_job_rows to app_user;
create policy read on app.import_jobs for select to app_user
  using (hospital_id = any ((select app_private.hospitals_in_reach('import.upload'))::uuid[]));
create policy add on app.import_jobs for insert to app_user
  with check (created_by_user_id = (select app_private.current_user_id())
              and hospital_id = any ((select app_private.hospitals_in_reach('import.upload'))::uuid[]));
create policy edit on app.import_jobs for update to app_user
  using (hospital_id = any ((select app_private.hospitals_in_reach('import.upload'))::uuid[]))
  with check (hospital_id = any ((select app_private.hospitals_in_reach('import.upload'))::uuid[]));
create policy read on app.import_job_rows for select to app_user
  using (exists (select 1 from app.import_jobs j where j.id = job_id));

-- audit: read by permission, written only by functions
grant select on audit.audit_logs to app_user;
create policy read on audit.audit_logs for select to app_user
  using (hospital_id = any ((select app_private.hospitals_with('audit.read'))::uuid[]) or (select app_private.has_system('audit.read')));

-- ---------------------------------------------------------------- app_worker: background jobs

grant select, update on app.import_jobs to app_worker;
grant select, insert, update, delete on app.import_job_rows to app_worker;
grant select (id, absolute_expires_at), delete on app.user_sessions to app_worker;
grant execute on function audit.ensure_partitions(integer) to app_worker;
create policy worker_all on app.import_jobs for all to app_worker using (true) with check (true);
create policy worker_all on app.import_job_rows for all to app_worker using (true) with check (true);
create policy worker_read on app.user_sessions for select to app_worker using (absolute_expires_at < now());
create policy worker_remove on app.user_sessions for delete to app_worker using (absolute_expires_at < now());
