import { invoke } from "@tauri-apps/api/core";

// เงินทุกช่องเป็นสตางค์ จำนวนสินค้าทุกช่องเป็น 1/1000 หน่วย ให้ตรงกับฝั่ง Rust

export type VatMode = "none" | "included" | "excluded";
export type PayMethod = "cash" | "promptpay";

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
  items: { product_id: number; qty: number; discount: number }[];
  discount: number;
}

export interface QuoteLine {
  product_id: number;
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
  items: {
    product_id: number;
    name: string;
    unit: string;
    qty: number;
    price: number;
    discount: number;
    line_total: number;
  }[];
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
  bills: number;
  voided: number;
  cash: number;
  promptpay: number;
  days: DayTotal[];
  top: { product_id: number; name: string; unit: string; qty: number; amount: number }[];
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
}

export const api = {
  products: () => invoke<Product[]>("list_products"),
  createProduct: (input: ProductInput, initialStock: number) =>
    invoke<Product>("create_product", { input, initialStock }),
  updateProduct: (id: number, input: ProductInput) =>
    invoke<Product>("update_product", { id, input }),
  setProductActive: (id: number, active: boolean) =>
    invoke<Product>("set_product_active", { id, active }),
  receiveStock: (productId: number, qty: number, unitCost: number, note: string) =>
    invoke<Product>("receive_stock", { productId, qty, unitCost, note }),
  adjustStock: (productId: number, counted: number, reason: string) =>
    invoke<Product>("adjust_stock", { productId, counted, reason }),
  movements: (productId: number | null) => invoke<Movement[]>("list_movements", { productId }),
  stockSummary: () => invoke<StockSummary>("stock_summary"),
  quote: (cart: Cart) => invoke<Quote>("quote", { cart }),
  createSale: (cart: Cart, method: PayMethod, received: number, expectedTotal: number) =>
    invoke<Sale>("create_sale", { cart, method, received, expectedTotal }),
  sale: (id: number) => invoke<Sale>("get_sale", { id }),
  sales: (from: string, to: string, search: string) =>
    invoke<Sale[]>("list_sales", { from, to, search }),
  voidSale: (id: number, reason: string) => invoke<Sale>("void_sale", { id, reason }),
  report: (from: string, to: string) => invoke<Report>("report", { from, to }),
  promptpayQr: (id: string, amount: number) => invoke<string>("promptpay_qr", { id, amount }),
  settings: () => invoke<Settings>("get_settings"),
  saveSettings: (input: Settings) => invoke<Settings>("save_settings", { input }),
  dataInfo: () => invoke<DataInfo>("data_info"),
  backupTo: (path: string) => invoke<void>("backup_to", { path }),
  restoreFrom: (path: string) => invoke<string>("restore_from", { path }),
};
