import {
  api,
  type Cart,
  type PayMethod,
  type Product,
  type Quote,
  type Sale,
  type Settings,
} from "./api";

export type Screen = "sell" | "products" | "stock" | "bills" | "reports" | "settings";

class Shop {
  screen = $state<Screen>("sell");
  products = $state.raw<Product[]>([]);
  settings = $state.raw<Settings | null>(null);
  /** บิลที่กำลังส่งไปพิมพ์ */
  printing = $state.raw<Sale | null>(null);
  lastBackup = $state<string | null>(null);
  toasts = $state<{ id: number; text: string; bad: boolean }[]>([]);
  #nextToast = 0;

  active = $derived(this.products.filter((p) => p.active));
  categories = $derived(
    [...new Set(this.products.flatMap((p) => (p.category ? [p.category] : [])))].sort((a, b) =>
      a.localeCompare(b, "th"),
    ),
  );
  lowCount = $derived(this.active.filter(isLow).length);

  async reload() {
    const [products, info] = await Promise.all([api.products(), api.dataInfo()]);
    this.products = products;
    this.lastBackup = info.last_backup;
  }

  async load() {
    this.settings = await api.settings();
    await this.reload();
  }

  byBarcode(code: string) {
    return this.products.find((p) => p.barcode === code);
  }

  toast(text: string, bad = false) {
    const id = this.#nextToast++;
    this.toasts.push({ id, text, bad });
    setTimeout(() => (this.toasts = this.toasts.filter((t) => t.id !== id)), bad ? 6000 : 2500);
  }
}

export const isLow = (p: Product) => p.stock <= p.low_stock;

export const shop = new Shop();

export interface CartLine {
  product_id: number;
  qty: number;
  discount: number;
}

/** บิลที่กำลังขาย ยอดเงินทั้งหมดมาจาก Rust ผ่าน quote */
class Till {
  lines = $state<CartLine[]>([]);
  quote = $state.raw<Quote | null>(null);
  error = $state("");
  /** แถวที่เลือกอยู่ ปกติคือชิ้นที่เพิ่งยิง */
  selected = $state<number | null>(null);
  /** ส่วนลดท้ายบิลตามที่พิมพ์: สตางค์ หรือ 1/100 ของเปอร์เซ็นต์ */
  discountInput = $state<number | null>(null);
  discountUnit = $state<"baht" | "percent">("baht");
  method = $state<PayMethod>("cash");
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

  add(product: Product, qty = 1000) {
    if (this.finished) {
      this.finished = null;
      this.received = null;
    }
    const line = this.lines.find((l) => l.product_id === product.id);
    if (line) line.qty += qty;
    else this.lines.push({ product_id: product.id, qty, discount: 0 });
    this.selected = product.id;
    this.refresh();
  }

  setQty(id: number, qty: number) {
    if (qty <= 0) return this.remove(id);
    const line = this.lines.find((l) => l.product_id === id);
    if (line) line.qty = qty;
    this.refresh();
  }

  setLineDiscount(id: number, discount: number) {
    const line = this.lines.find((l) => l.product_id === id);
    if (line) line.discount = discount;
    this.refresh();
  }

  remove(id: number) {
    const index = this.lines.findIndex((l) => l.product_id === id);
    if (index < 0) return;
    this.lines.splice(index, 1);
    if (this.lines.length === 0) return this.clear();
    if (this.selected === id) {
      this.selected = this.lines[Math.min(index, this.lines.length - 1)]!.product_id;
    }
    this.refresh();
  }

  move(step: 1 | -1) {
    const index = this.lines.findIndex((l) => l.product_id === this.selected);
    const next = this.lines[Math.max(0, Math.min(this.lines.length - 1, index + step))];
    if (next) this.selected = next.product_id;
  }

  clear() {
    this.round++;
    this.lines = [];
    this.selected = null;
    this.discountInput = null;
    this.discountUnit = "baht";
    this.method = "cash";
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
      this.#discount = discount;
      this.error = "";
    } catch (error) {
      if (version === this.#version) this.error = String(error);
    }
  }
}

export const till = new Till();
