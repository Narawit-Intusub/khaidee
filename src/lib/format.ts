export const UNIT = 1000;

const grouped = new Intl.NumberFormat("en-US");

function scaled(value: number, digits: number, fixed: boolean): string {
  const scale = 10 ** digits;
  const abs = Math.abs(value);
  let fraction = String(abs % scale).padStart(digits, "0");
  if (!fixed) fraction = fraction.replace(/0+$/, "");
  const whole = grouped.format(Math.floor(abs / scale));
  return (value < 0 ? "−" : "") + whole + (fraction ? `.${fraction}` : "");
}

/** สตางค์เป็นบาท เช่น 123450 → 1,234.50 */
export const baht = (satang: number) => scaled(satang, 2, true);
/** จำนวนสินค้า เช่น 1500 → 1.5 */
export const qty = (milli: number) => scaled(milli, 3, false);

/** แปลงข้อความเป็นจำนวนเต็มโดยไม่ผ่านทศนิยมลอยตัว คืน null ถ้าไม่ใช่ตัวเลข */
export function parseScaled(text: string, digits: number): number | null {
  const plain = text
    .replace(/[๐-๙]/g, (d) => String(d.charCodeAt(0) - 0x0e50))
    .replace(/[,\s]/g, "");
  const match = /^(\d{0,9})(?:\.(\d*))?$/.exec(plain);
  if (!match || !/\d/.test(plain)) return null;
  const fraction = match[2] ?? "";
  if (fraction.length > digits) return null;
  return Number(match[1] || "0") * 10 ** digits + Number(fraction.padEnd(digits, "0") || "0");
}

/** ข้อความสำหรับช่องกรอก ไม่มีลูกน้ำและไม่มีศูนย์ท้าย */
export function editable(value: number | null, digits: number): string {
  return value === null ? "" : scaled(value, digits, false).replaceAll(",", "");
}

const dateFormat = new Intl.DateTimeFormat("th-TH", {
  day: "numeric",
  month: "short",
  year: "numeric",
});
const shortFormat = new Intl.DateTimeFormat("th-TH", { day: "numeric", month: "short" });
const longMonthFormat = new Intl.DateTimeFormat("th-TH", { month: "long", year: "numeric" });
const monthFormat = new Intl.DateTimeFormat("th-TH", { month: "short", year: "2-digit" });

const toDate = (text: string) => new Date(text.length === 10 ? `${text}T00:00:00` : text.replace(" ", "T"));

export const date = (text: string) => dateFormat.format(toDate(text));
export const shortDate = (text: string) => shortFormat.format(toDate(text));
export const month = (text: string) => monthFormat.format(toDate(text));
/** ชื่อเดือนเต็ม เช่น ธันวาคม 2569 */
export const monthName = (text: string) => longMonthFormat.format(toDate(text)).replace("พ.ศ. ", "");
export const time = (text: string) => text.slice(11, 16);
export const dateTime = (text: string) => `${date(text)} ${time(text)}`;

/** วันที่แบบ YYYY-MM-DD ตามเวลาเครื่อง */
export function isoDay(offsetDays = 0, base = new Date()): string {
  const d = new Date(base.getFullYear(), base.getMonth(), base.getDate() + offsetDays);
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
}
