import type { Attachment } from "svelte/attachments";

/** ตัวอักษรที่ช่องหนึ่งรับได้ */
interface Rule {
  /** ข้อความทั้งช่องต้องเข้ารูปแบบนี้เสมอ */
  fits: RegExp;
  /** ตัวที่ตัดทิ้งเมื่อวางข้อความ เช่น จุลภาคใน 1,250.50 */
  drop: RegExp;
}

/** จำนวนเงินหรือจำนวนของ ทศนิยมไม่เกิน `digits` ตำแหน่ง */
export const amount = (digits: number): Rule =>
  digits > 0
    ? { fits: new RegExp(`^\\d{0,9}(\\.\\d{0,${digits}})?$`), drop: /[^\d.]/g }
    : { fits: /^\d{0,9}$/, drop: /\D/g };
/** เลขบัตร เลขผู้เสียภาษี หรือพร้อมเพย์ */
export const idNumber: Rule = { fits: /^\d{0,13}$/, drop: /\D/g };
export const phone: Rule = { fits: /^[\d+\-, ]{0,30}$/, drop: /[^\d+\-, ]/g };
/** บาร์โค้ดบางแบบมีตัวอักษรอังกฤษ จึงกันเฉพาะตัวที่ไม่มีทางอยู่ในบาร์โค้ด */
export const barcodeText: Rule = { fits: /^[\w\-./ ]*$/, drop: /[^\w\-./ ]/g };

const THAI = /[\u0e00-\u0e7f]/;

/** ปุ่มตัวเลขแถวบนในแป้นไทยให้ตัวอักษร เช่น 4 เป็น ภ ในช่องตัวเลขให้นับเป็นเลขตามปุ่ม */
function byPosition(event: KeyboardEvent): string | null {
  if (event.ctrlKey || event.altKey || event.metaKey || event.shiftKey || event.key.length !== 1) return null;
  const digit = /^Digit(\d)$/.exec(event.code);
  if (digit) return /[\d๐-๙]/.test(event.key) ? null : digit[1]!;
  if (!THAI.test(event.key)) return null;
  return { Period: ".", Minus: "-" }[event.code] ?? null;
}

/** ให้ช่องกรอกรับเฉพาะตัวอักษรตามกฎ ทั้งตอนพิมพ์ วาง และลากมาใส่ */
export function only(rule: Rule): Attachment<HTMLInputElement> {
  return (field) => {
    const clean = (text: string) =>
      text.replace(/[๐-๙]/g, (d) => String(d.charCodeAt(0) - 0x0e50)).replace(rule.drop, "");

    const after = (text: string) =>
      field.value.slice(0, field.selectionStart ?? 0) + text + field.value.slice(field.selectionEnd ?? 0);

    function insert(text: string) {
      if (!text || !rule.fits.test(after(text))) return;
      field.setRangeText(text, field.selectionStart ?? 0, field.selectionEnd ?? 0, "end");
      field.dispatchEvent(new Event("input", { bubbles: true }));
    }

    function keydown(event: KeyboardEvent) {
      const char = byPosition(event);
      if (char === null) return;
      event.preventDefault();
      insert(clean(char));
    }

    function beforeinput(event: InputEvent) {
      const text = event.data ?? event.dataTransfer?.getData("text/plain");
      if (!text) return;
      if (clean(text) === text && rule.fits.test(after(text))) return;
      event.preventDefault();
      insert(clean(text).trim());
    }

    /** ด่านสุดท้าย เผื่อข้อความเข้ามาทางอื่น เช่น โปรแกรมช่วยพิมพ์ */
    function input() {
      if (!rule.fits.test(field.value)) field.value = clean(field.value);
    }

    field.addEventListener("keydown", keydown);
    field.addEventListener("beforeinput", beforeinput);
    // capture: ต้องแก้ข้อความก่อนที่หน้าจอจะอ่านค่าไปใช้
    field.addEventListener("input", input, true);
    return () => {
      field.removeEventListener("keydown", keydown);
      field.removeEventListener("beforeinput", beforeinput);
      field.removeEventListener("input", input, true);
    };
  };
}
