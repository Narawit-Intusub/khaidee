import { UNIT } from "./format";

// สูตรแปลงระหว่างกล่องกับชิ้นของหน้าจอทั้งหมด ปัดเศษแบบเดียวกับ div_round ใน pos-core
// จำนวนเป็น 1/1000 หน่วย เงินเป็นสตางค์ size คือจำนวนชิ้นใน 1 กล่อง

export const piecesIn = (packs: number, size: number) => packs * size;

/** แยกจำนวนชิ้นเป็นกล่องเต็มกับเศษ */
export function splitPacks(pieces: number, size: number): { packs: number; loose: number } {
  const packs = Math.floor(pieces / piecesIn(UNIT, size)) * UNIT;
  return { packs, loose: pieces - piecesIn(packs, size) };
}

export const packCostOf = (pieceCost: number, size: number) => pieceCost * size;
export const pieceCostOf = (packCost: number, size: number) => Math.round(packCost / size);
