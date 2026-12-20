/**
 * Synthetic data for demonstration and tests. Nothing here describes a real person:
 * surnames are built from words meaning "example" or "simulated", email uses the
 * reserved `.example` domain, and no national ID, address or private phone exists.
 *
 * build-sql.ts turns it into SQL. Never load it into a database that holds real staff.
 */

export type UnitType = { id: string; nameTh: string; isFilterDimension: boolean };
export type Unit = {
  id: string;
  code: string;
  nameTh: string;
  unitTypeId: string;
  parentUnitId: string | null;
};
export type StaffType = { id: string; nameTh: string };
export type ProfessionalType = { id: string; nameTh: string; issuingBody: string };
export type Assignment = {
  unitId: string;
  positionName: string;
  unitRole: "member" | "head";
  startDate: string;
  endDate: string | null;
};
export type Education = { level: string; degree: string; institution: string; graduationYear: number };
export type License = { number: string; issuingBody: string; issuedDate: string; expiryDate: string };
export type Training = { title: string; startDate: string; hours: number };
export type Staff = {
  id: string;
  staffCode: string;
  fullName: string;
  positionName: string;
  unitId: string;
  staffTypeId: string;
  professionalTypeId: string | null;
  status: "active" | "inactive";
  employedSince: string;
  workExtension: string;
  workEmail: string;
  assignments: Assignment[];
  education: Education[];
  licenses: License[];
  trainings: Training[];
};

export const unitTypes: UnitType[] = [
  { id: "hospital", nameTh: "โรงพยาบาล", isFilterDimension: false },
  { id: "mission", nameTh: "กลุ่มภารกิจ", isFilterDimension: true },
  { id: "group", nameTh: "กลุ่มงาน", isFilterDimension: true },
  { id: "ward", nameTh: "แผนก", isFilterDimension: true },
];

export const staffTypes: StaffType[] = [
  { id: "civil", nameTh: "ข้าราชการ" },
  { id: "moph", nameTh: "พนักงานกระทรวงสาธารณสุข" },
  { id: "gov", nameTh: "พนักงานราชการ" },
  { id: "permanent", nameTh: "ลูกจ้างประจำ" },
  { id: "temporary", nameTh: "ลูกจ้างชั่วคราว" },
];

export const professionalTypes: ProfessionalType[] = [
  { id: "doctor", nameTh: "แพทย์", issuingBody: "แพทยสภา" },
  { id: "nurse", nameTh: "พยาบาล", issuingBody: "สภาการพยาบาล" },
  { id: "pharmacist", nameTh: "เภสัชกร", issuingBody: "สภาเภสัชกรรม" },
  { id: "medtech", nameTh: "เทคนิคการแพทย์", issuingBody: "สภาเทคนิคการแพทย์" },
  { id: "physio", nameTh: "กายภาพบำบัด", issuingBody: "สภากายภาพบำบัด" },
];

type PositionKey = keyof typeof positions;
const positions = {
  doctor: { name: "นายแพทย์", profession: "doctor", degree: "แพทยศาสตรบัณฑิต" },
  nurse: { name: "พยาบาลวิชาชีพ", profession: "nurse", degree: "พยาบาลศาสตรบัณฑิต" },
  aide: { name: "ผู้ช่วยพยาบาล", profession: null, degree: "ประกาศนียบัตรผู้ช่วยพยาบาล" },
  pharmacist: { name: "เภสัชกร", profession: "pharmacist", degree: "เภสัชศาสตรบัณฑิต" },
  medtech: { name: "นักเทคนิคการแพทย์", profession: "medtech", degree: "เทคนิคการแพทยบัณฑิต" },
  physio: { name: "นักกายภาพบำบัด", profession: "physio", degree: "กายภาพบำบัดบัณฑิต" },
  health: { name: "นักวิชาการสาธารณสุข", profession: null, degree: "สาธารณสุขศาสตรบัณฑิต" },
  it: { name: "นักวิชาการคอมพิวเตอร์", profession: null, degree: "วิทยาศาสตรบัณฑิต" },
  hr: { name: "นักทรัพยากรบุคคล", profession: null, degree: "ศิลปศาสตรบัณฑิต" },
  finance: { name: "นักวิชาการเงินและบัญชี", profession: null, degree: "บัญชีบัณฑิต" },
  supply: { name: "นักวิชาการพัสดุ", profession: null, degree: "บริหารธุรกิจบัณฑิต" },
  clerk: { name: "เจ้าพนักงานธุรการ", profession: null, degree: "ประกาศนียบัตรวิชาชีพชั้นสูง" },
} as const satisfies Record<string, { name: string; profession: string | null; degree: string }>;

type UnitSpec = {
  id: string;
  name: string;
  type: string;
  staff?: Partial<Record<PositionKey, number>>;
  children?: UnitSpec[];
};

const hospitalSpec: UnitSpec = {
  id: "hospital",
  name: "โรงพยาบาลตัวอย่าง",
  type: "hospital",
  staff: { doctor: 1 },
  children: [
    {
      id: "m-admin", name: "กลุ่มภารกิจด้านอำนวยการ", type: "mission", staff: { doctor: 1 },
      children: [
        { id: "g-general", name: "กลุ่มงานบริหารทั่วไป", type: "group", staff: { clerk: 9 } },
        { id: "g-hr", name: "กลุ่มงานทรัพยากรบุคคล", type: "group", staff: { hr: 6, clerk: 2 } },
        { id: "g-finance", name: "กลุ่มงานการเงิน", type: "group", staff: { finance: 7, clerk: 2 } },
        { id: "g-supply", name: "กลุ่มงานพัสดุ", type: "group", staff: { supply: 5, clerk: 2 } },
      ],
    },
    {
      id: "m-medical", name: "กลุ่มภารกิจด้านบริการทุติยภูมิและตติยภูมิ", type: "mission", staff: { doctor: 1 },
      children: [
        { id: "g-med", name: "กลุ่มงานอายุรกรรม", type: "group", staff: { doctor: 12 } },
        { id: "g-surg", name: "กลุ่มงานศัลยกรรม", type: "group", staff: { doctor: 10 } },
        { id: "g-ped", name: "กลุ่มงานกุมารเวชกรรม", type: "group", staff: { doctor: 6 } },
        { id: "g-ob", name: "กลุ่มงานสูติ-นรีเวชกรรม", type: "group", staff: { doctor: 6 } },
        { id: "g-pharm", name: "กลุ่มงานเภสัชกรรม", type: "group", staff: { pharmacist: 14, clerk: 3 } },
        { id: "g-lab", name: "กลุ่มงานเทคนิคการแพทย์", type: "group", staff: { medtech: 13 } },
        { id: "g-rehab", name: "กลุ่มงานเวชกรรมฟื้นฟู", type: "group", staff: { physio: 8, clerk: 1 } },
      ],
    },
    {
      id: "m-nursing", name: "กลุ่มภารกิจด้านการพยาบาล", type: "mission", staff: { nurse: 1 },
      children: [
        { id: "g-opd", name: "กลุ่มงานการพยาบาลผู้ป่วยนอก", type: "group", staff: { nurse: 12, aide: 6 } },
        {
          id: "g-ipd", name: "กลุ่มงานการพยาบาลผู้ป่วยใน", type: "group", staff: { nurse: 2 },
          children: [
            { id: "w-med-m", name: "หอผู้ป่วยอายุรกรรมชาย", type: "ward", staff: { nurse: 11, aide: 5 } },
            { id: "w-med-f", name: "หอผู้ป่วยอายุรกรรมหญิง", type: "ward", staff: { nurse: 10, aide: 5 } },
            { id: "w-surg", name: "หอผู้ป่วยศัลยกรรม", type: "ward", staff: { nurse: 12, aide: 4 } },
            { id: "w-ped", name: "หอผู้ป่วยกุมารเวชกรรม", type: "ward", staff: { nurse: 8, aide: 3 } },
          ],
        },
        {
          id: "g-icu", name: "กลุ่มงานการพยาบาลผู้ป่วยหนัก", type: "group", staff: { nurse: 1 },
          children: [
            { id: "w-icu-med", name: "หอผู้ป่วยหนักอายุรกรรม", type: "ward", staff: { nurse: 13, aide: 2 } },
            { id: "w-icu-surg", name: "หอผู้ป่วยหนักศัลยกรรม", type: "ward", staff: { nurse: 11, aide: 2 } },
          ],
        },
        { id: "g-er", name: "กลุ่มงานการพยาบาลผู้ป่วยอุบัติเหตุและฉุกเฉิน", type: "group", staff: { nurse: 14, aide: 5 } },
      ],
    },
    {
      id: "m-primary", name: "กลุ่มภารกิจด้านบริการปฐมภูมิ", type: "mission", staff: { doctor: 1 },
      children: [
        { id: "g-social", name: "กลุ่มงานเวชกรรมสังคม", type: "group", staff: { doctor: 2, nurse: 4, health: 8 } },
        { id: "g-occ", name: "กลุ่มงานอาชีวเวชกรรม", type: "group", staff: { doctor: 1, nurse: 2, health: 3 } },
      ],
    },
    {
      id: "m-digital", name: "กลุ่มภารกิจด้านสุขภาพดิจิทัล", type: "mission", staff: { doctor: 1 },
      children: [
        { id: "g-it", name: "กลุ่มงานเทคโนโลยีสารสนเทศ", type: "group", staff: { it: 9 } },
        { id: "g-records", name: "กลุ่มงานสารสนเทศทางการแพทย์", type: "group", staff: { it: 2, clerk: 6 } },
      ],
    },
  ],
};

const givenNames = [
  "กมล", "แก้ว", "ขวัญ", "จันทร์", "ชลธี", "ดารา", "ตะวัน", "ทิพย์", "ธารา", "นที",
  "น้ำทิพย์", "น้ำฝน", "บุญ", "ปลายฟ้า", "ฝน", "พลอย", "ภูผา", "มณี", "เมฆ", "รุ่งอรุณ",
  "ลำธาร", "วารี", "ศิลา", "สายลม", "สายชล", "หยก", "อรุณ", "อัญชัน", "เพชร", "ไพลิน",
];
const surnameStems = ["ตัวอย่าง", "สมมติ", "จำลอง", "ทดลอง"];
const surnameTails = ["กิจ", "กุล", "ชัย", "ดี", "ทอง", "พงศ์", "ไพร", "รักษ์", "วงศ์", "ศรี", "สุข", "งาม"];
const institutions = ["มหาวิทยาลัยตัวอย่าง ก", "มหาวิทยาลัยตัวอย่าง ข", "วิทยาลัยตัวอย่าง ค"];
const courses = [
  ["การช่วยชีวิตขั้นพื้นฐาน", 6],
  ["การป้องกันและควบคุมการติดเชื้อในโรงพยาบาล", 12],
  ["ความรู้เบื้องต้นเรื่อง PDPA สำหรับบุคลากร", 3],
  ["ความปลอดภัยของผู้ป่วย", 6],
] as const;

/** Mulberry32: a seeded generator, so every build produces the same people. */
function createRandom(seed: number) {
  let state = seed;
  return () => {
    state = (state + 0x6d2b79f5) | 0;
    let t = Math.imul(state ^ (state >>> 15), 1 | state);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

const isoDate = (year: number, month: number, day: number) =>
  `${year}-${String(month).padStart(2, "0")}-${String(day).padStart(2, "0")}`;

function build() {
  const random = createRandom(20261220);
  const int = (min: number, max: number) => min + Math.floor(random() * (max - min + 1));
  const pick = <T,>(items: readonly T[]): T => items[int(0, items.length - 1)];
  const anyDate = (from: number, to: number) => isoDate(int(from, to), int(1, 12), int(1, 28));

  const units: Unit[] = [];
  const staff: Staff[] = [];
  const unitIdsByPosition = new Map<PositionKey, string[]>();

  const visit = (spec: UnitSpec, parentUnitId: string | null) => {
    units.push({
      id: spec.id,
      code: `U${String(units.length + 1).padStart(3, "0")}`,
      nameTh: spec.name,
      unitTypeId: spec.type,
      parentUnitId,
    });

    let isFirstInUnit = true;
    for (const [key, count] of Object.entries(spec.staff ?? {}) as [PositionKey, number][]) {
      for (let i = 0; i < count; i++) {
        staff.push(createStaff(spec.id, key, isFirstInUnit));
        isFirstInUnit = false;
      }
      unitIdsByPosition.set(key, [...(unitIdsByPosition.get(key) ?? []), spec.id]);
    }
    for (const child of spec.children ?? []) visit(child, spec.id);
  };

  const createStaff = (unitId: string, key: PositionKey, isHead: boolean): Staff => {
    const number = staff.length + 1;
    const position = positions[key];
    const profession = professionalTypes.find((type) => type.id === position.profession);
    const employedYear = int(1998, 2024);
    const employedSince = isoDate(employedYear, int(1, 12), int(1, 28));
    const movedYear = employedYear + int(1, 8);
    const previousUnitIds = unitIdsByPosition.get(key) ?? [];
    const hasMoved = previousUnitIds.length > 0 && movedYear < 2026 && random() < 0.4;
    const movedOn = isoDate(movedYear, 10, 1);
    const isInactive = !isHead && random() < 0.05;
    const endDate = isInactive ? anyDate(2026, 2026) : null;

    const assignments: Assignment[] = [
      {
        unitId,
        positionName: position.name,
        unitRole: isHead ? "head" : "member",
        startDate: hasMoved ? movedOn : employedSince,
        endDate,
      },
    ];
    if (hasMoved) {
      assignments.push({
        unitId: pick(previousUnitIds),
        positionName: position.name,
        unitRole: "member",
        startDate: employedSince,
        endDate: isoDate(movedYear, 9, 30),
      });
    }

    const education: Education[] = [
      { level: key === "aide" || key === "clerk" ? "ประกาศนียบัตร" : "ปริญญาตรี", degree: position.degree, institution: pick(institutions), graduationYear: employedYear - 1 },
    ];
    if (isHead || random() < 0.15) {
      education.unshift({ level: "ปริญญาโท", degree: "สาธารณสุขศาสตรมหาบัณฑิต", institution: pick(institutions), graduationYear: Math.min(employedYear + 5, 2025) });
    }

    const issuedYear = int(2022, 2026);
    const licenses: License[] = profession
      ? [{
          number: `ตัวอย่าง-${String(number).padStart(5, "0")}`,
          issuingBody: profession.issuingBody,
          issuedDate: isoDate(issuedYear, 1, 15),
          expiryDate: isoDate(issuedYear + 5, random() < 0.3 ? 1 : int(2, 12), 14),
        }]
      : [];

    return {
      id: `s${String(number).padStart(4, "0")}`,
      staffCode: `EX${String(number).padStart(5, "0")}`,
      fullName: `${pick(givenNames)} ${pick(surnameStems)}${pick(surnameTails)}`,
      positionName: position.name,
      unitId,
      staffTypeId: isHead ? "civil" : pick(["civil", "civil", "civil", "moph", "moph", "gov", "permanent", "temporary"]),
      professionalTypeId: position.profession,
      status: isInactive ? "inactive" : "active",
      employedSince,
      workExtension: String(1000 + number),
      workEmail: `staff${String(number).padStart(4, "0")}@hospital.example`,
      assignments,
      education,
      licenses,
      trainings: courses
        .filter(() => random() < 0.5)
        .map(([title, hours]) => ({ title, hours, startDate: anyDate(2024, 2025) })),
    };
  };

  visit(hospitalSpec, null);
  return { units, staff };
}

export const { units, staff } = build();
