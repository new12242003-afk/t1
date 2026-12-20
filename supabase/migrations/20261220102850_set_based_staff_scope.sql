-- Reads of many people must not check each person on its own: with 20,000 people that took longer
-- than the statement timeout for users whose role covers one unit. The units in reach are now
-- worked out once per statement. Who may see whom stays the same as in app_private.can_access_staff,
-- except that the history of a deleted person is hidden like the person.

-- Units, with everything below them, where a single-unit role gives the permission.
create function app_private.units_with(perm text) returns uuid[]
language sql stable security definer set search_path = ''
as $$
  select coalesce(array_agg(distinct p.descendant_unit_id), '{}')
  from app_private.active_grants(perm) g
  join app.organizational_unit_paths p on p.ancestor_unit_id = g.scope_unit_id
  where g.scope_kind = 'unit'
$$;

-- People who belong elsewhere but also work in those units now.
create function app_private.seconded_staff_with(perm text) returns uuid[]
language sql stable security definer set search_path = ''
as $$
  select coalesce(array_agg(distinct a.staff_id), '{}')
  from app.staff_assignments a
  where a.unit_id = any (app_private.units_with(perm)) and a.end_date is null and a.assignment_kind <> 'primary'
$$;

revoke execute on function app_private.units_with(text), app_private.seconded_staff_with(text) from public;
grant execute on function app_private.units_with(text), app_private.seconded_staff_with(text) to app_user;

-- current_unit_id is the unit of the open primary assignment, kept by the trigger sync_current.
alter policy read on app.staff using (
  deleted_at is null and (
    hospital_id = any ((select app_private.hospitals_with('staff.directory.read'))::uuid[])
    or current_unit_id = any ((select app_private.units_with('staff.directory.read'))::uuid[])
    or id = any ((select app_private.seconded_staff_with('staff.directory.read'))::uuid[])));

do $$
declare target text;
begin
  foreach target in array array['employment_records', 'staff_assignments', 'education_records', 'professional_licenses', 'training_records', 'staff_skills'] loop
    execute format($q$alter policy read on app.%1$I using (
      staff_id = (select app_private.current_staff_id())
      or exists (
        select 1 from app.staff s
        where s.id = %1$I.staff_id and (
          s.hospital_id = any ((select app_private.hospitals_with('staff.professional.read'))::uuid[])
          or s.current_unit_id = any ((select app_private.units_with('staff.professional.read'))::uuid[])
          or s.id = any ((select app_private.seconded_staff_with('staff.professional.read'))::uuid[]))))$q$, target);
  end loop;
end $$;
