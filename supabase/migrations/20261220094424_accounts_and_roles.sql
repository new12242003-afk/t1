create table app.users (
  id uuid primary key default app_private.uuid_v7(),
  username text not null unique check (username ~ '^[a-z0-9._-]{3,64}$'),
  email text unique check (email = lower(email)),
  display_name text not null,
  staff_id uuid unique references app.staff on delete set null,
  default_hospital_id uuid references app.hospitals on delete set null,
  password_hash text check (password_hash like '$argon2id$%'),
  must_change_password boolean not null default true,
  password_changed_at timestamptz,
  status text not null default 'active' check (status in ('active', 'disabled')),
  failed_login_count smallint not null default 0,
  locked_until timestamptz,
  mfa_totp_secret_ciphertext bytea,
  mfa_enabled_at timestamptz,
  last_login_at timestamptz,
  row_version integer not null default 1,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);
create index users_default_hospital_idx on app.users (default_hospital_id);

create table app.user_sessions (
  id uuid primary key default app_private.uuid_v7(),
  user_id uuid not null references app.users on delete cascade,
  token_hash bytea not null unique check (octet_length(token_hash) = 32),
  auth_level text not null check (auth_level in ('password', 'mfa')),
  last_seen_at timestamptz not null default now(),
  idle_expires_at timestamptz not null,
  absolute_expires_at timestamptz not null,
  revoked_at timestamptz,
  revoke_reason text check (revoke_reason in ('logout', 'admin', 'password_change', 'security')),
  ip_address inet,
  user_agent text,
  created_at timestamptz not null default now()
);
create index user_sessions_user_idx on app.user_sessions (user_id);
create index user_sessions_expiry_idx on app.user_sessions (absolute_expires_at);

create table app.roles (
  id uuid primary key default app_private.uuid_v7(),
  code text not null unique check (code ~ '^[A-Z_]{3,40}$'),
  name_th text not null,
  description text,
  allowed_scope_kinds text[] not null
    check (allowed_scope_kinds <@ array['system', 'hospital', 'unit'] and cardinality(allowed_scope_kinds) > 0),
  is_builtin boolean not null default false,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);

create table app.permissions (
  code text primary key check (code ~ '^[a-z_]+(\.[a-z_]+)+$'),
  description_th text not null,
  data_class text check (data_class in ('D1', 'D2', 'D3', 'D4')),
  created_at timestamptz not null default now()
);

create table app.role_permissions (
  role_id uuid not null references app.roles on delete cascade,
  permission_code text not null references app.permissions on delete restrict,
  created_at timestamptz not null default now(),
  primary key (role_id, permission_code)
);
create index role_permissions_permission_idx on app.role_permissions (permission_code);

create table app.user_roles (
  id uuid primary key default app_private.uuid_v7(),
  user_id uuid not null references app.users on delete cascade,
  role_id uuid not null references app.roles on delete restrict,
  scope_kind text not null check (scope_kind in ('system', 'hospital', 'unit')),
  hospital_id uuid references app.hospitals on delete restrict,
  scope_unit_id uuid,
  granted_by_user_id uuid references app.users on delete set null,
  granted_at timestamptz not null default now(),
  expires_at timestamptz,
  revoked_at timestamptz,
  reason text,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now(),
  check ((scope_kind = 'system') = (hospital_id is null)),
  check ((scope_kind = 'unit') = (scope_unit_id is not null)),
  foreign key (scope_unit_id, hospital_id) references app.organizational_units (id, hospital_id) on delete restrict
);
create unique index user_roles_one_active_grant_idx
  on app.user_roles (user_id, role_id, hospital_id, scope_unit_id) nulls not distinct where revoked_at is null;
create index user_roles_active_user_idx on app.user_roles (user_id) where revoked_at is null;
create index user_roles_user_idx on app.user_roles (user_id);
create index user_roles_role_idx on app.user_roles (role_id);
create index user_roles_hospital_idx on app.user_roles (hospital_id);
create index user_roles_scope_unit_idx on app.user_roles (scope_unit_id, hospital_id);
create index user_roles_granted_by_idx on app.user_roles (granted_by_user_id);

create function app_private.guard_user_role() returns trigger
language plpgsql security definer set search_path = ''
as $$
declare
  role_code text;
  scopes text[];
begin
  select r.code, r.allowed_scope_kinds into role_code, scopes from app.roles r where r.id = new.role_id;
  if new.scope_kind <> all (scopes) then
    raise exception 'role % cannot be granted with scope %', role_code, new.scope_kind using errcode = '23514';
  end if;
  if role_code = 'BREAK_GLASS' and (
    length(trim(coalesce(new.reason, ''))) < 10 or new.expires_at is null
    or new.expires_at > new.granted_at + interval '1 hour') then
    raise exception 'break-glass needs a reason and at most one hour' using errcode = '23514';
  end if;
  return new;
end $$;
create trigger guard_user_role before insert or update on app.user_roles
  for each row execute function app_private.guard_user_role();
