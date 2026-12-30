import type { Product } from "./api";

/** ไม่สนตัวพิมพ์เล็กใหญ่ ต้องใช้กับทั้งคำค้นและข้อมูลที่นำมาเทียบ */
export const fold = (text: string) => text.trim().toLowerCase();

/** ค้นสินค้าจากชื่อและบาร์โค้ด (ของชิ้นหรือของทั้งกล่อง) */
export function matchProduct(
  search: string,
  options: {
    /** บาร์โค้ดต้องขึ้นต้นตรงกัน ใช้ที่หน้าขาย ไม่งั้นพิมพ์เลขตัวเดียวจะเจอแทบทุกอย่าง */
    barcodeStart?: boolean;
    category?: boolean;
  } = {},
): (product: Product) => boolean {
  const text = fold(search);
  const inBarcode = (code: string | null | undefined) =>
    !!code && (options.barcodeStart ? fold(code).startsWith(text) : fold(code).includes(text));
  return (p) =>
    fold(p.name).includes(text) ||
    inBarcode(p.barcode) ||
    inBarcode(p.pack?.barcode) ||
    (!!options.category && !!p.category && fold(p.category).includes(text));
}
