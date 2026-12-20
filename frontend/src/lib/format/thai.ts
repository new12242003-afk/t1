const dateFormat = new Intl.DateTimeFormat("th-TH-u-ca-buddhist", {
  day: "numeric",
  month: "short",
  year: "numeric",
  timeZone: "UTC",
});
const numberFormat = new Intl.NumberFormat("th-TH");
const percentFormat = new Intl.NumberFormat("th-TH", { style: "percent", maximumFractionDigits: 1 });

/** Formats an ISO calendar date (YYYY-MM-DD) in the Buddhist era. */
export function formatThaiDate(isoDate: string): string {
  const parts = dateFormat.formatToParts(new Date(`${isoDate}T00:00:00Z`));
  return parts
    .filter((part) => part.type !== "era")
    .map((part) => part.value)
    .join("")
    .trim();
}

export const formatBuddhistYear = (gregorianYear: number) => String(gregorianYear + 543);
export const formatNumber = (value: number) => numberFormat.format(value);
export const formatPercent = (ratio: number) => percentFormat.format(ratio);

/** First consonant of the name; Thai leading vowels (เ แ โ ใ ไ) are skipped. */
export const nameInitial = (fullName: string) => fullName.replace(/^[เแโใไ]/, "").charAt(0);

const INVISIBLE = /[\u200B-\u200D\u2060\uFEFF]/g;
const NIKHAHIT_BEFORE_TONE = /\u0E4D([\u0E48-\u0E4B])/g;

/** Mirrors the search rules in docs/phase-2/01-schema.md (D-09). */
export function normalizeSearch(text: string): string {
  return text
    .normalize("NFKC")
    .replace(INVISIBLE, "")
    .replace(NIKHAHIT_BEFORE_TONE, "$1\u0E4D")
    .toLowerCase()
    .replace(/\s+/g, " ")
    .trim();
}
