-- ขายและรับเข้าเป็นแพ็ก/กล่อง สต็อกยังนับเป็นหน่วยย่อย (ชิ้น) เสมอ
ALTER TABLE products ADD COLUMN pack_unit TEXT;
-- จำนวนชิ้นเต็มใน 1 แพ็ก (ไม่ใช่ 1/1000)
ALTER TABLE products ADD COLUMN pack_size INTEGER;
-- ว่าง = รับเข้าเป็นแพ็กได้ แต่ไม่ขายยกแพ็ก
ALTER TABLE products ADD COLUMN pack_price INTEGER;
ALTER TABLE products ADD COLUMN pack_barcode TEXT;
CREATE UNIQUE INDEX products_pack_barcode ON products(pack_barcode);

-- จำนวนชิ้นต่อหน่วยที่ขายในแถวนั้น ขายเป็นชิ้น = 1
ALTER TABLE sale_items ADD COLUMN pack_size INTEGER NOT NULL DEFAULT 1;
