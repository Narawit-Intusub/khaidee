import { invoke } from "@tauri-apps/api/core";

// เงินทุกช่องเป็นสตางค์ จำนวนสินค้าทุกช่องเป็น 1/1000 หน่วย ให้ตรงกับฝั่ง Rust

export type VatMode = "none" | "included" | "excluded";
export type PayMethod = "cash" | "promptpay" | "credit";
/** วิธีจ่ายที่ส่งไปบันทึก แบบเซ็นไว้ต้องบอกด้วยว่าใคร */
export type Payment = "cash" | "promptpay" | { credit: number };

/** หน่วยใหญ่ของสินค้า เช่น กล่องละ 12 ชิ้น */
export interface Pack {
  unit: string;
  /** จำนวนชิ้นเต็มใน 1 กล่อง */
  size: number;
  /** null = รับเข้าเป็นกล่องได้ แต่ไม่ขายยกกล่อง */
  price: number | null;
  barcode: string | null;
}

export interface Product {
  id: number;
  barcode: string | null;
  name: string;
  category: string | null;
  unit: string;
  cost: number;
  price: number;
  stock: number;
  low_stock: number;
  fractional: boolean;
  active: boolean;
  pack: Pack | null;
}

export type ProductInput = Omit<Product, "id" | "stock" | "active">;

export interface Movement {
  id: number;
  product_id: number;
  product_name: string;
  unit: string;
  kind: "receive" | "adjust" | "sale" | "void";
  qty: number;
  balance: number;
  note: string;
  receipt_no: string | null;
  created_at: string;
}

export interface StockSummary {
  product_count: number;
  low_count: number;
  value: number;
}

export interface Cart {
  /** product_id ว่าง = ของไม่มีบาร์โค้ดที่ใส่ราคาเอง ใช้ name กับ price */
  items: { product_id: number | null; pack?: boolean; name?: string; price?: number; qty: number; discount: number }[];
  discount: number;
}

export interface QuoteLine {
  product_id: number | null;
  name: string;
  unit: string;
  qty: number;
  price: number;
  discount: number;
  total: number;
  short: boolean;
}

export interface Quote {
  lines: QuoteLine[];
  subtotal: number;
  discount: number;
  vat_mode: VatMode;
  vat: number;
  total: number;
}

export interface Sale {
  id: number;
  receipt_no: string;
  created_at: string;
  subtotal: number;
  discount: number;
  vat_mode: VatMode;
  vat: number;
  total: number;
  pay_method: PayMethod;
  received: number;
  change: number;
  voided_at: string | null;
  void_reason: string | null;
  customer_id: number | null;
  customer_name: string | null;
  items: {
    product_id: number | null;
    name: string;
    unit: string;
    qty: number;
    price: number;
    discount: number;
    line_total: number;
  }[];
}

export interface Customer {
  id: number;
  name: string;
  phone: string;
  active: boolean;
  /** ติดลบ = ร้านต้องคืนลูกค้า */
  balance: number;
  last_sale_at: string | null;
}

export interface LedgerEntry {
  kind: "sale" | "payment";
  id: number;
  created_at: string;
  receipt_no: string | null;
  method: "cash" | "promptpay" | null;
  amount: number;
  /** ส่วนของบิลที่ยังไม่จ่าย */
  due: number;
}

export interface DayTotal {
  day: string;
  sales: number;
  profit: number;
  bills: number;
}

export interface Report {
  sales: number;
  vat: number;
  cost: number;
  profit: number;
  /** ยอดของรายการที่ใส่ราคาเอง ไม่มีทุนในระบบ */
  no_cost: number;
  bills: number;
  voided: number;
  cash: number;
  promptpay: number;
  credit: number;
  repaid_cash: number;
  repaid_promptpay: number;
  days: DayTotal[];
  top: { product_id: number | null; name: string; unit: string; qty: number; amount: number }[];
}

export interface Settings {
  shop_name: string;
  address: string;
  phone: string;
  tax_id: string;
  receipt_footer: string;
  vat_mode: VatMode;
  promptpay_id: string;
  paper_mm: number;
  theme: "system" | "light" | "dark";
}

export interface DataInfo {
  data_dir: string;
  backup_dir: string;
  last_backup: string | null;
  demo: boolean;
  /** 700 = 7% */
  vat_rate_bp: number;
}

export const api = {
  products: () => invoke<Product[]>("list_products"),
  createProduct: (input: ProductInput, initialStock: number) =>
    invoke<Product>("create_product", { input, initialStock }),
  updateProduct: (id: number, input: ProductInput) =>
    invoke<Product>("update_product", { id, input }),
  setProductActive: (id: number, active: boolean) =>
    invoke<Product>("set_product_active", { id, active }),
  /** asPack: จำนวนและทุนเป็นต่อกล่อง */
  receiveStock: (productId: number, qty: number, unitCost: number, asPack: boolean, note: string) =>
    invoke<Product>("receive_stock", { productId, qty, unitCost, asPack, note }),
  adjustStock: (productId: number, counted: number, reason: string) =>
    invoke<Product>("adjust_stock", { productId, counted, reason }),
  movements: (productId: number | null) => invoke<Movement[]>("list_movements", { productId }),
  stockSummary: () => invoke<StockSummary>("stock_summary"),
  quote: (cart: Cart) => invoke<Quote>("quote", { cart }),
  createSale: (cart: Cart, method: Payment, received: number, expectedTotal: number) =>
    invoke<Sale>("create_sale", { cart, method, received, expectedTotal }),
  sale: (id: number) => invoke<Sale>("get_sale", { id }),
  sales: (from: string, to: string, search: string) =>
    invoke<Sale[]>("list_sales", { from, to, search }),
  voidSale: (id: number, reason: string) => invoke<Sale>("void_sale", { id, reason }),
  customers: () => invoke<Customer[]>("list_customers"),
  createCustomer: (name: string, phone: string) => invoke<Customer>("create_customer", { name, phone }),
  updateCustomer: (id: number, name: string, phone: string) =>
    invoke<Customer>("update_customer", { id, name, phone }),
  removeCustomer: (id: number) => invoke<void>("remove_customer", { id }),
  ledger: (customerId: number) => invoke<LedgerEntry[]>("customer_ledger", { customerId }),
  payDebt: (customerId: number, amount: number, method: "cash" | "promptpay") =>
    invoke<Customer>("pay_debt", { customerId, amount, method }),
  voidPayment: (id: number) => invoke<void>("void_payment", { id }),
  report: (from: string, to: string) => invoke<Report>("report", { from, to }),
  /** บันทึกหน้าที่อยู่ใน #print-root เป็น PDF ขนาด A4 */
  savePdf: (path: string) => invoke<void>("save_pdf", { path }),
  openPdf: () => invoke<void>("open_pdf"),
  promptpayQr: (id: string, amount: number) => invoke<string>("promptpay_qr", { id, amount }),
  settings: () => invoke<Settings>("get_settings"),
  saveSettings: (input: Settings) => invoke<Settings>("save_settings", { input }),
  dataInfo: () => invoke<DataInfo>("data_info"),
  backupTo: (path: string) => invoke<void>("backup_to", { path }),
  restoreFrom: (path: string) => invoke<string>("restore_from", { path }),
  startDemo: () => invoke<void>("start_demo"),
  leaveDemo: () => invoke<void>("leave_demo"),
};
