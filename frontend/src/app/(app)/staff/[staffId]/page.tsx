import type { Metadata } from "next";
import Link from "next/link";
import { notFound } from "next/navigation";
import { Suspense } from "react";
import { LockIcon } from "@/components/ui/icons";
import { Avatar, Badge, Card, LoadingBlocks, StaffStatusBadge } from "@/components/ui/primitives";
import { getStaffProfile, type EducationLevel, type LicenseState, type StaffProfile } from "@/features/staff/queries";
import { formatBuddhistYear, formatNumber, formatThaiDate } from "@/lib/format/thai";

export const metadata: Metadata = { title: "โปรไฟล์บุคลากร" };

type Professional = NonNullable<StaffProfile["professional"]>;

const licenseBadges: Record<LicenseState, { tone: "good" | "warning" | "critical"; label: string }> = {
  valid: { tone: "good", label: "ใช้ได้" },
  expiring: { tone: "warning", label: "ใกล้หมดอายุ" },
  expired: { tone: "critical", label: "หมดอายุ" },
  suspended: { tone: "critical", label: "ถูกพักใช้" },
  revoked: { tone: "critical", label: "ถูกเพิกถอน" },
};
const educationLevels: Record<EducationLevel, string> = {
  below_bachelor: "ต่ำกว่าปริญญาตรี",
  diploma: "ประกาศนียบัตร",
  bachelor: "ปริญญาตรี",
  graduate_diploma: "ประกาศนียบัตรบัณฑิต",
  master: "ปริญญาโท",
  doctorate: "ปริญญาเอก",
  other: "อื่นๆ",
};
const unitRoles: Record<Professional["assignments"][number]["unitRole"], string> = {
  member: "",
  head: " (หัวหน้าหน่วยงาน)",
  acting_head: " (รักษาการหัวหน้าหน่วยงาน)",
  deputy_head: " (รองหัวหน้าหน่วยงาน)",
};
const contactLabels: Record<StaffProfile["contacts"][number]["contactType"], string> = {
  work_phone: "โทรศัพท์ที่ทำงาน",
  extension: "เบอร์ภายใน",
  work_mobile: "มือถือที่ทำงาน",
  work_email: "อีเมลที่ทำงาน",
  other: "ช่องทางอื่น",
};

export default function StaffProfilePage({ params }: PageProps<"/staff/[staffId]">) {
  return (
    <>
      <Link href="/staff" className="mb-4 inline-block rounded text-blue-700 hover:underline">รายชื่อบุคลากร</Link>
      <Suspense fallback={<LoadingBlocks />}>
        <StaffProfileContent params={params} />
      </Suspense>
    </>
  );
}

async function StaffProfileContent({ params }: { params: Promise<{ staffId: string }> }) {
  const person = await getStaffProfile((await params).staffId);
  if (!person) notFound();

  const employedSince = person.professional?.employedSince;
  const facts = [
    { label: "ประเภทบุคลากร", value: person.staffTypeName ?? "-" },
    { label: "วิชาชีพ", value: person.professionName ?? "ไม่มีใบอนุญาตวิชาชีพ" },
    ...(employedSince ? [{ label: "เริ่มปฏิบัติงาน", value: formatThaiDate(employedSince) }] : []),
    ...person.contacts.map(({ contactType, value }) => ({ label: contactLabels[contactType], value })),
  ];

  return (
    <div className="space-y-6">
      <Card>
        <div className="flex flex-wrap items-start gap-4">
          <Avatar fullName={person.fullName} />
          <div className="min-w-0 flex-1">
            <h1 className="text-2xl font-semibold text-balance">{person.fullName}</h1>
            {person.unitId ? (
              <p className="text-slate-600">
                {person.positionName ? `${person.positionName} · ` : ""}
                <Link href={`/org/${person.unitId}`} className="rounded text-blue-700 hover:underline">{person.unitName}</Link>
              </p>
            ) : (
              <p className="text-slate-600">ไม่มีสังกัดปัจจุบัน</p>
            )}
            <p className="text-sm text-slate-600" translate="no">{person.staffCode}</p>
          </div>
          <StaffStatusBadge status={person.status} />
        </div>
        <dl className="mt-5 grid gap-4 border-t border-slate-100 pt-5 sm:grid-cols-2 lg:grid-cols-3">
          {facts.map(({ label, value }) => (
            <div key={`${label}:${value}`} className="min-w-0">
              <dt className="text-sm text-slate-600">{label}</dt>
              <dd className="break-words">{value}</dd>
            </div>
          ))}
        </dl>
      </Card>
      {person.professional ? (
        <ProfessionalHistory {...person.professional} />
      ) : (
        <section className="flex gap-3 rounded-xl border border-slate-200 bg-slate-100 p-5 text-slate-700">
          <LockIcon />
          <div>
            <h2 className="font-semibold">ประวัติการทำงานและคุณวุฒิ</h2>
            <p>บัญชีนี้ไม่มีสิทธิ์ดูส่วนนี้</p>
          </div>
        </section>
      )}
    </div>
  );
}

function ProfessionalHistory({ assignments, licenses, education, trainings }: Professional) {
  return (
    <div className="grid items-start gap-6 lg:grid-cols-2">
      <Card title="ประวัติตำแหน่งและหน่วยงาน">
        {assignments.length === 0 ? (
          <p className="text-slate-600">ยังไม่มีประวัติที่บันทึกไว้</p>
        ) : (
          <ol className="space-y-4">
            {assignments.map((assignment) => (
              <li key={assignment.id} className="border-l-2 border-slate-200 pl-4">
                <p className="font-medium">{assignment.positionName ?? "ไม่ระบุตำแหน่ง"}{unitRoles[assignment.unitRole]}</p>
                <p className="text-slate-600">{assignment.unitName}</p>
                <p className="text-sm text-slate-600">
                  {formatThaiDate(assignment.startDate)} ถึง {assignment.endDate ? formatThaiDate(assignment.endDate) : "ปัจจุบัน"}
                </p>
              </li>
            ))}
          </ol>
        )}
      </Card>

      <Card title="ใบอนุญาตประกอบวิชาชีพ">
        {licenses.length === 0 ? (
          <p className="text-slate-600">ไม่มีใบอนุญาตที่บันทึกไว้</p>
        ) : (
          <ul className="space-y-4">
            {licenses.map((license) => (
              <li key={license.id} className="flex flex-wrap items-start justify-between gap-2">
                <div>
                  <p className="font-medium">{license.issuingBody}</p>
                  <p className="text-sm text-slate-600" translate="no">{license.licenseNumber}</p>
                  <p className="text-sm text-slate-600">{license.expiryDate ? `หมดอายุ ${formatThaiDate(license.expiryDate)}` : "ไม่มีวันหมดอายุ"}</p>
                </div>
                <Badge tone={licenseBadges[license.state].tone}>{licenseBadges[license.state].label}</Badge>
              </li>
            ))}
          </ul>
        )}
      </Card>

      <Card title="ประวัติการศึกษา">
        {education.length === 0 ? (
          <p className="text-slate-600">ยังไม่มีประวัติการศึกษา</p>
        ) : (
          <ul className="space-y-4">
            {education.map((item) => (
              <li key={item.id}>
                <p className="font-medium">{item.degreeName ?? educationLevels[item.educationLevel]}</p>
                <p className="text-sm text-slate-600">
                  {educationLevels[item.educationLevel]} · {item.institution}
                  {item.graduationYear ? ` · พ.ศ. ${formatBuddhistYear(item.graduationYear)}` : ""}
                </p>
              </li>
            ))}
          </ul>
        )}
      </Card>

      <Card title="การอบรม">
        {trainings.length === 0 ? (
          <p className="text-slate-600">ยังไม่มีประวัติการอบรม</p>
        ) : (
          <ul className="space-y-4">
            {trainings.map((item) => (
              <li key={item.id}>
                <p className="font-medium">{item.courseName}</p>
                <p className="text-sm text-slate-600">
                  {formatThaiDate(item.startDate)}
                  {item.hours === null ? "" : ` · ${formatNumber(item.hours)} ชั่วโมง`}
                </p>
              </li>
            ))}
          </ul>
        )}
      </Card>
    </div>
  );
}
