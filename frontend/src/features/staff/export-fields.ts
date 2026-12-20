/** Columns the API can export. `professional` ones need a separate permission. */
export const exportFields = [
  { id: "staffCode", label: "รหัส", group: "directory", isDefault: true },
  { id: "fullName", label: "ชื่อ-นามสกุล", group: "directory", isDefault: true },
  { id: "positionName", label: "ตำแหน่ง", group: "directory", isDefault: true },
  { id: "unitName", label: "หน่วยงาน", group: "directory", isDefault: true },
  { id: "staffTypeName", label: "ประเภทบุคลากร", group: "directory", isDefault: true },
  { id: "professionName", label: "วิชาชีพ", group: "directory", isDefault: false },
  { id: "status", label: "สถานะ", group: "directory", isDefault: true },
  { id: "extension", label: "เบอร์ภายใน", group: "directory", isDefault: false },
  { id: "workEmail", label: "อีเมลที่ทำงาน", group: "directory", isDefault: false },
  { id: "employedSince", label: "เริ่มปฏิบัติงาน", group: "professional", isDefault: false },
  { id: "licenseNumber", label: "เลขที่ใบอนุญาต", group: "professional", isDefault: false },
  { id: "licenseExpiry", label: "ใบอนุญาตหมดอายุ", group: "professional", isDefault: false },
  { id: "highestEducation", label: "วุฒิสูงสุด", group: "professional", isDefault: false },
] as const;

export const exportFormats = [
  { id: "pdf", label: "PDF", hint: "สำหรับพิมพ์หรือส่งต่อ" },
  { id: "xlsx", label: "Excel (.xlsx)", hint: "สำหรับเรียงและคำนวณ" },
  { id: "docx", label: "Word (.docx)", hint: "สำหรับแก้ไขเอกสาร" },
] as const;
