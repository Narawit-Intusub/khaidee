/**
 * เครื่องยิงบาร์โค้ดทำงานเหมือนคีย์บอร์ดที่พิมพ์เร็วมากแล้วกด Enter
 * อ่านจากตำแหน่งปุ่ม (`event.code`) แทนตัวอักษร จึงยิงถูกแม้เครื่องอยู่ในโหมดแป้นไทย
 */
const MAX_GAP_MS = 50;
const MIN_LENGTH = 4;
const SYMBOLS: Record<string, string> = {
  Minus: "-",
  NumpadSubtract: "-",
  Period: ".",
  NumpadDecimal: ".",
  Slash: "/",
  NumpadDivide: "/",
  Space: " ",
};

function charOf(event: KeyboardEvent): string | null {
  const digit = /^(?:Digit|Numpad)(\d)$/.exec(event.code);
  if (digit) return digit[1]!;
  const letter = /^Key([A-Z])$/.exec(event.code);
  if (letter) return event.shiftKey ? letter[1]! : letter[1]!.toLowerCase();
  return SYMBOLS[event.code] ?? null;
}

type Handler = (code: string) => void;
const handlers: Handler[] = [];

let buffer = "";
let lastTime = 0;
let field: HTMLInputElement | HTMLTextAreaElement | null = null;
let fieldValue = "";

function onKeydown(event: KeyboardEvent) {
  if (event.ctrlKey || event.altKey || event.metaKey || event.key === "Shift") return;
  const continues = event.timeStamp - lastTime <= MAX_GAP_MS;

  if (event.code === "Enter" || event.code === "NumpadEnter" || event.code === "Tab") {
    const code = buffer;
    buffer = "";
    if (!continues || code.length < MIN_LENGTH) return;
    event.preventDefault();
    event.stopImmediatePropagation();
    // รหัสที่ยิงหลุดเข้าไปในช่องที่กำลังพิมพ์อยู่ ต้องคืนค่าเดิมให้ช่องนั้น
    if (field?.isConnected) {
      field.value = fieldValue;
      field.dispatchEvent(new Event("input", { bubbles: true }));
    }
    handlers.at(-1)?.(code.trim());
    return;
  }

  const char = charOf(event);
  if (char === null) {
    buffer = "";
    return;
  }
  if (!continues || buffer === "") {
    buffer = "";
    const active = document.activeElement;
    field =
      active instanceof HTMLInputElement || active instanceof HTMLTextAreaElement ? active : null;
    fieldValue = field?.value ?? "";
  }
  buffer += char;
  lastTime = event.timeStamp;
}

/** ผู้ลงทะเบียนล่าสุดได้รับรหัส เช่น หน้าต่างที่เปิดทับอยู่ คืนฟังก์ชันสำหรับเลิกรับ */
export function onScan(handler: Handler): () => void {
  if (handlers.length === 0) window.addEventListener("keydown", onKeydown, true);
  handlers.push(handler);
  return () => {
    handlers.splice(handlers.lastIndexOf(handler), 1);
    if (handlers.length === 0) window.removeEventListener("keydown", onKeydown, true);
  };
}
