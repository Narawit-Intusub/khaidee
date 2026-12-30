-- รายการที่ใส่ราคาเอง (ของไม่มีบาร์โค้ด) ไม่ผูกกับสินค้า product_id จึงว่างได้
CREATE TABLE sale_items_new (
    id         INTEGER PRIMARY KEY,
    sale_id    INTEGER NOT NULL REFERENCES sales(id),
    product_id INTEGER REFERENCES products(id),
    name       TEXT NOT NULL,
    unit       TEXT NOT NULL,
    qty        INTEGER NOT NULL CHECK (qty > 0),
    price      INTEGER NOT NULL,
    unit_cost  INTEGER NOT NULL,
    discount   INTEGER NOT NULL,
    line_total INTEGER NOT NULL
);
INSERT INTO sale_items_new
    SELECT id, sale_id, product_id, name, unit, qty, price, unit_cost, discount, line_total
    FROM sale_items;
DROP TABLE sale_items;
ALTER TABLE sale_items_new RENAME TO sale_items;
CREATE INDEX sale_items_sale ON sale_items(sale_id);
CREATE INDEX sale_items_product ON sale_items(product_id);
