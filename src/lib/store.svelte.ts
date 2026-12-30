import {
  api,
  type Cart,
  type Customer,
  type PayMethod,
  type Product,
  type Quote,
  type QuoteLine,
  type Report,
  type Sale,
  type Settings,
} from "./api";
import { qty, UNIT } from "./format";
import { piecesIn, splitPacks } from "./pack";
import { fold } from "./search";

export type Screen = "sell" | "products" | "stock" | "bills" | "debts" | "reports" | "settings";

class Shop {
  screen = $state<Screen>("sell");
  products = $state.raw<Product[]>([]);
  /** คนที่เซ็นไว้ ค้างมากสุดก่อน */
  customers = $state.raw<Customer[]>([]);
  settings = $state.raw<Settings | null>(null);
  /** บิลที่กำลังส่งไปพิมพ์ */
  printing = $state.raw<Sale | null>(null);
  /** สรุปรายเดือนที่กำลังบันทึกเป็น PDF */
  sheet = $state.raw<{ from: string; to: string; report: Report } | null>(null);
  lastBackup = $state<string | null>(null);
  /** อัตรา VAT จาก pos-core เช่น 700 = 7% */
  vatRateBp = $state(0);
  /** กำลังใช้ร้านตัวอย่าง ไม่ใช่ข้อมูลร้านจริง */
  demo = $state(false);
  /** กำลังสลับระหว่างร้านจริงกับร้านตัวอย่าง */
  switching = $state(false);
  toasts = $state<{ id: number; text: string; bad: boolean }[]>([]);
  #nextToast = 0;

  active = $derived(this.products.filter((p) => p.active));
  categories = $derived(
    [...new Set(this.products.flatMap((p) => (p.category ? [p.category] : [])))].sort((a, b) =>
      a.localeCompare(b, "th"),
    ),
  );
  owingCount = $derived(this.customers.filter((c) => c.balance > 0).length);
  lowCount = $derived(this.active.filter(isLow).length);

  async reload() {
    const [products, customers, info] = await Promise.all([
      api.products(),
      api.customers(),
      api.dataInfo(),
    ]);
    this.products = products;
    this.customers = customers;
    this.lastBackup = info.last_backup;
    this.demo = info.demo;
    this.vatRateBp = info.vat_rate_bp;
  }

  async load() {
    this.settings = await api.settings();
    await this.reload();
  }

  async switchShop(demo: boolean) {
    if (this.switching) return;
    if (demo && till.lines.length > 0) return this.toast("ยังมีบิลค้างอยู่ บันทึกหรือลบรายการก่อน", true);
    this.switching = true;
    try {
      await (demo ? api.startDemo() : api.leaveDemo());
      till.clear();
      till.finished = null;
      await this.load();
      this.screen = "sell";
      this.toast(demo ? "เปิดร้านตัวอย่างแล้ว ลองได้เต็มที่" : "กลับมาที่ร้านจริงแล้ว");
    } catch (error) {
      this.toast(String(error), true);
    } finally {
      this.switching = false;
    }
  }

  /**
   * บาร์โค้ดอาจเป็นของชิ้นหรือของทั้งกล่อง
   *
   * `typed`: คนพิมพ์เอง ถ้าไม่มีรหัสที่ตรงทุกตัว ให้ยอมรับที่ต่างกันแค่ตัวพิมพ์เล็กใหญ่
   */
  byBarcode(code: string, typed = false): { product: Product; pack: boolean } | undefined {
    const find = (same: (barcode: string) => boolean) => {
      for (const product of this.products) {
        if (product.barcode && same(product.barcode)) return { product, pack: false };
        if (product.pack?.barcode && same(product.pack.barcode)) return { product, pack: true };
      }
    };
    return find((barcode) => barcode === code) ?? (typed ? find((barcode) => fold(barcode) === fold(code)) : undefined);
  }

  toast(text: string, bad = false) {
    const id = this.#nextToast++;
    this.toasts.push({ id, text, bad });
    setTimeout(() => (this.toasts = this.toasts.filter((t) => t.id !== id)), bad ? 6000 : 2500);
  }
}

/** ยอดเป็นกล่องกับเศษ เช่น "2 กล่อง 3 ชิ้น" ว่างถ้าไม่มีหน่วยใหญ่หรือไม่ถึงกล่อง */
export function inPacks(product: Product, amount = product.stock): string {
  const { pack, unit } = product;
  if (!pack || amount < piecesIn(UNIT, pack.size)) return "";
  const { packs, loose } = splitPacks(amount, pack.size);
  return `${qty(packs)} ${pack.unit}` + (loose ? ` ${qty(loose)} ${unit}` : "");
}

export const isLow = (p: Product) => p.stock <= p.low_stock;

export const shop = new Shop();

export interface CartLine {
  /** ไม่ซ้ำกันในบิลเดียว */
  key: string;
  /** null = ของไม่มีบาร์โค้ดที่ใส่ราคาเอง ชื่อและราคาอยู่ในแถวนี้ */
  product_id: number | null;
  /** ขายยกกล่อง qty เป็นจำนวนกล่อง */
  pack: boolean;
  name: string;
  price: number;
  qty: number;
  discount: number;
}

const lineKey = (id: number, pack: boolean) => (pack ? "k" : "p") + id;

/** บิลที่กำลังขาย ยอดเงินทั้งหมดมาจาก Rust ผ่าน quote */
class Till {
  lines = $state<CartLine[]>([]);
  quote = $state.raw<Quote | null>(null);
  /** ยอดของแต่ละแถวจาก quote ล่าสุด */
  priced = $state.raw(new Map<string, QuoteLine>());
  error = $state("");
  /** แถวที่เลือกอยู่ ปกติคือชิ้นที่เพิ่งยิง */
  selected = $state<string | null>(null);
  /** ส่วนลดท้ายบิลตามที่พิมพ์: สตางค์ หรือ 1/100 ของเปอร์เซ็นต์ */
  discountInput = $state<number | null>(null);
  discountUnit = $state<"baht" | "percent">("baht");
  method = $state<PayMethod>("cash");
  /** คนที่เซ็นบิลนี้ ใช้เมื่อ method เป็น credit */
  customerId = $state<number | null>(null);
  received = $state<number | null>(null);
  /** บิลที่เพิ่งบันทึก ค้างเงินทอนไว้ให้ดูจนกว่าจะเริ่มบิลถัดไป */
  finished = $state.raw<Sale | null>(null);
  /** นับบิล ใช้ล้างช่องกรอกที่ค้างข้อความไม่ถูกต้องไว้ */
  round = $state(0);
  #discount = 0;
  #version = 0;
  #settled: Promise<void> = Promise.resolve();

  /** ตะกร้าที่ตรงกับ quote ล่าสุด */
  get cart(): Cart {
    return { items: $state.snapshot(this.lines), discount: this.#discount };
  }

  add(product: Product, qty = 1000, pack = false) {
    const { id, name, price } = product;
    this.#put({ key: lineKey(id, pack), product_id: id, pack, name, price, qty });
  }

  /** ของไม่มีบาร์โค้ด ราคาและชื่อเดียวกันรวมเป็นแถวเดียว */
  addOpen(price: number, name = "", qty = 1000) {
    this.#put({ key: `o${price} ${name}`, product_id: null, pack: false, name, price, qty });
  }

  #put(item: Omit<CartLine, "discount">) {
    if (this.finished) {
      this.finished = null;
      this.received = null;
    }
    const line = this.lines.find((l) => l.key === item.key);
    if (line) line.qty += item.qty;
    else this.lines.push({ ...item, discount: 0 });
    this.selected = item.key;
    this.refresh();
  }

  setQty(key: string, qty: number) {
    if (qty <= 0) return this.remove(key);
    const line = this.lines.find((l) => l.key === key);
    if (line) line.qty = qty;
    this.refresh();
  }

  /** สลับแถวระหว่างขายเป็นชิ้นกับยกกล่อง จำนวนเท่าเดิม ถ้ามีแถวแบบนั้นอยู่แล้วจะรวมกัน */
  switchPack(key: string) {
    const line = this.lines.find((l) => l.key === key);
    if (!line || line.product_id === null) return;
    const next = lineKey(line.product_id, !line.pack);
    const whole = Math.max(1000, Math.round(line.qty / 1000) * 1000);
    const other = this.lines.find((l) => l.key === next);
    if (other) {
      other.qty += whole;
      this.lines = this.lines.filter((l) => l.key !== key);
    } else Object.assign(line, { key: next, pack: !line.pack, qty: whole, discount: 0 });
    this.selected = next;
    this.refresh();
  }

  setLineDiscount(key: string, discount: number) {
    const line = this.lines.find((l) => l.key === key);
    if (line) line.discount = discount;
    this.refresh();
  }

  remove(key: string) {
    const index = this.lines.findIndex((l) => l.key === key);
    if (index < 0) return;
    this.lines.splice(index, 1);
    if (this.lines.length === 0) return this.clear();
    if (this.selected === key) {
      this.selected = this.lines[Math.min(index, this.lines.length - 1)]!.key;
    }
    this.refresh();
  }

  move(step: 1 | -1) {
    const index = this.lines.findIndex((l) => l.key === this.selected);
    const next = this.lines[Math.max(0, Math.min(this.lines.length - 1, index + step))];
    if (next) this.selected = next.key;
  }

  clear() {
    this.round++;
    this.lines = [];
    this.selected = null;
    this.discountInput = null;
    this.discountUnit = "baht";
    this.method = "cash";
    this.customerId = null;
    this.received = null;
    this.refresh();
  }

  finish(sale: Sale) {
    this.clear();
    this.finished = sale;
  }

  refresh() {
    this.#settled = this.#requote();
  }

  /** รอจนยอดตรงกับรายการล่าสุด เผื่อกดบันทึกทันทีหลังยิง */
  async settle() {
    let current;
    do {
      current = this.#settled;
      await current;
    } while (current !== this.#settled);
  }

  async #requote() {
    const version = ++this.#version;
    if (this.lines.length === 0) {
      this.quote = null;
      this.error = "";
      this.#discount = 0;
      return;
    }
    const items = $state.snapshot(this.lines);
    const input = this.discountInput ?? 0;
    try {
      let discount = input;
      if (this.discountUnit === "percent") {
        const { subtotal } = await api.quote({ items, discount: 0 });
        discount = Math.round((subtotal * input) / 10000);
      }
      const quote = await api.quote({ items, discount });
      if (version !== this.#version) return;
      this.quote = quote;
      this.priced = new Map(items.map((item, index) => [item.key, quote.lines[index]!]));
      this.#discount = discount;
      this.error = "";
    } catch (error) {
      if (version === this.#version) this.error = String(error);
    }
  }
}

export const till = new Till();
