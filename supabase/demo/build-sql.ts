/**
 * Prints SQL that fills an empty database with the synthetic hospital in people.ts.
 * Run with `node supabase/demo/build-sql.ts > file.sql`. Ids are derived from the
 * synthetic keys, so a second run inserts nothing.
 */
import { createHash } from "node:crypto";
import { professionalTypes, staff, staffTypes, units, unitTypes } from "./people.ts";

function id(kind: string, key: string): string {
  const hex = createHash("sha256").update(`demo:${kind}:${key}`).digest("hex");
  // Version 8 marks a custom UUID; the variant nibble is fixed by RFC 9562.
  return `${hex.slice(0, 8)}-${hex.slice(8, 12)}-8${hex.slice(13, 16)}-8${hex.slice(17, 20)}-${hex.slice(20, 32)}`;
}

type Row = Record<string, string | number | boolean | null | undefined>;
const hospitalId = id("hospital", "main");
const statements: string[] = [];

/** Columns are listed as `name type`; rows travel as one JSON literal, so no value is spliced into SQL. */
function insert(table: string, columns: string, rows: Row[]) {
  const names = columns.split(",").map((column) => column.trim().split(" ")[0]);
  const json = JSON.stringify(rows);
  if (json.includes("$demo$")) throw new Error("the dollar-quote tag appears in the data");
  statements.push(
    `insert into ${table} (${names.join(", ")})\n` +
      `select ${names.join(", ")} from rows from (jsonb_to_recordset($demo$${json}$demo$::jsonb) as (${columns})) with ordinality as r\n` +
      `order by r.ordinality on conflict do nothing;`,
  );
}

const unitId = (key: string) => id("unit", key);
const staffId = (key: string) => id("staff", key);
const endOf = (person: (typeof staff)[number]) => person.assignments[0].endDate;
const positionNames = [...new Map(staff.map((person) => [person.positionName, person.professionalTypeId]))];
const degreeLevels: Record<string, string> = { ประกาศนียบัตร: "diploma", ปริญญาตรี: "bachelor", ปริญญาโท: "master" };

insert("app.hospitals", "id uuid, code text, name_th text", [{ id: hospitalId, code: "DEMO", name_th: "โรงพยาบาลตัวอย่าง" }]);
insert(
  "app.unit_types",
  "id uuid, hospital_id uuid, code text, name_th text, is_filter_dimension boolean, display_order smallint",
  unitTypes.map((type, index) => ({
    id: id("unit-type", type.id),
    hospital_id: hospitalId,
    code: type.id,
    name_th: type.nameTh,
    is_filter_dimension: type.isFilterDimension,
    display_order: index,
  })),
);
insert(
  "app.organizational_units",
  "id uuid, hospital_id uuid, parent_unit_id uuid, unit_type_id uuid, code text, name_th text, sort_order integer",
  units.map((unit, index) => ({
    id: unitId(unit.id),
    hospital_id: hospitalId,
    parent_unit_id: unit.parentUnitId ? unitId(unit.parentUnitId) : null,
    unit_type_id: id("unit-type", unit.unitTypeId),
    code: unit.code,
    name_th: unit.nameTh,
    sort_order: index,
  })),
);
insert(
  "app.staff_types",
  "id uuid, hospital_id uuid, code text, name_th text, sort_order smallint",
  staffTypes.map((type, index) => ({
    id: id("staff-type", type.id),
    hospital_id: hospitalId,
    code: type.id,
    name_th: type.nameTh,
    sort_order: index,
  })),
);
insert(
  "app.professional_types",
  "id uuid, hospital_id uuid, code text, name_th text, requires_license boolean, sort_order smallint",
  professionalTypes.map((type, index) => ({
    id: id("profession", type.id),
    hospital_id: hospitalId,
    code: type.id,
    name_th: type.nameTh,
    requires_license: true,
    sort_order: index,
  })),
);
insert(
  "app.positions",
  "id uuid, hospital_id uuid, name_th text, professional_type_id uuid, sort_order smallint",
  positionNames.map(([name, profession], index) => ({
    id: id("position", name),
    hospital_id: hospitalId,
    name_th: name,
    professional_type_id: profession ? id("profession", profession) : null,
    sort_order: index,
  })),
);
insert(
  "app.staff",
  "id uuid, hospital_id uuid, staff_code text, first_name_th text, last_name_th text, professional_type_id uuid, status text, inactive_reason text, inactive_since date",
  staff.map((person) => {
    const [firstName, lastName] = person.fullName.split(" ");
    return {
      id: staffId(person.id),
      hospital_id: hospitalId,
      staff_code: person.staffCode,
      first_name_th: firstName,
      last_name_th: lastName,
      professional_type_id: person.professionalTypeId ? id("profession", person.professionalTypeId) : null,
      status: person.status,
      inactive_reason: person.status === "inactive" ? "other" : null,
      inactive_since: endOf(person),
    };
  }),
);
insert(
  "app.staff_contacts",
  "id uuid, staff_id uuid, contact_type text, value text, is_primary boolean",
  staff.flatMap((person) => [
    { id: id("extension", person.id), staff_id: staffId(person.id), contact_type: "extension", value: person.workExtension, is_primary: true },
    { id: id("email", person.id), staff_id: staffId(person.id), contact_type: "work_email", value: person.workEmail, is_primary: true },
  ]),
);
insert(
  "app.employment_records",
  "id uuid, hospital_id uuid, staff_id uuid, staff_type_id uuid, start_date date, end_date date, end_reason text",
  staff.map((person) => ({
    id: id("employment", person.id),
    hospital_id: hospitalId,
    staff_id: staffId(person.id),
    staff_type_id: id("staff-type", person.staffTypeId),
    start_date: person.employedSince,
    end_date: endOf(person),
    end_reason: endOf(person) ? "other" : null,
  })),
);
insert(
  "app.staff_assignments",
  "id uuid, hospital_id uuid, staff_id uuid, employment_record_id uuid, unit_id uuid, position_id uuid, assignment_kind text, unit_role text, start_date date, end_date date",
  staff.flatMap((person) =>
    person.assignments.map((assignment) => ({
      id: id("assignment", `${person.id}:${assignment.startDate}`),
      hospital_id: hospitalId,
      staff_id: staffId(person.id),
      employment_record_id: id("employment", person.id),
      unit_id: unitId(assignment.unitId),
      position_id: id("position", assignment.positionName),
      assignment_kind: "primary",
      unit_role: assignment.unitRole,
      start_date: assignment.startDate,
      end_date: assignment.endDate,
    })),
  ),
);
insert(
  "app.education_records",
  "id uuid, staff_id uuid, education_level text, degree_name text, institution text, graduation_year smallint, is_highest boolean",
  staff.flatMap((person) =>
    person.education.map((item, index) => ({
      id: id("education", `${person.id}:${index}`),
      staff_id: staffId(person.id),
      education_level: degreeLevels[item.level],
      degree_name: item.degree,
      institution: item.institution,
      graduation_year: item.graduationYear,
      is_highest: index === 0,
    })),
  ),
);
insert(
  "app.professional_licenses",
  "id uuid, hospital_id uuid, staff_id uuid, professional_type_id uuid, license_name text, license_number text, issuing_body text, issued_date date, expiry_date date",
  staff.flatMap((person) =>
    person.licenses.map((license) => ({
      id: id("license", license.number),
      hospital_id: hospitalId,
      staff_id: staffId(person.id),
      professional_type_id: person.professionalTypeId ? id("profession", person.professionalTypeId) : null,
      license_name: "ใบอนุญาตประกอบวิชาชีพ",
      license_number: license.number,
      issuing_body: license.issuingBody,
      issued_date: license.issuedDate,
      expiry_date: license.expiryDate,
    })),
  ),
);
insert(
  "app.training_records",
  "id uuid, staff_id uuid, course_name text, start_date date, hours numeric",
  staff.flatMap((person) =>
    person.trainings.map((training) => ({
      id: id("training", `${person.id}:${training.title}`),
      staff_id: staffId(person.id),
      course_name: training.title,
      start_date: training.startDate,
      hours: training.hours,
    })),
  ),
);

// One statement, because `supabase db query` runs exactly one.
process.stdout.write(`do $setup$ begin\n${statements.join("\n\n")}\nend $setup$;\n`);
