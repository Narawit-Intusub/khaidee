CREATE TABLE categories (
    id   INTEGER PRIMARY KEY,
    name TEXT NOT NULL UNIQUE
);

-- เงินทุกช่องเป็นสตางค์ จำนวนสินค้าทุกช่องเป็น 1/1000 หน่วย
CREATE TABLE products (
    id          INTEGER PRIMARY KEY,
    barcode     TEXT UNIQUE,
    name        TEXT NOT NULL,
    category_id INTEGER REFERENCES categories(id),
    unit        TEXT NOT NULL,
    cost        INTEGER NOT NULL CHECK (cost >= 0),
    price       INTEGER NOT NULL CHECK (price >= 0),
    stock       INTEGER NOT NULL DEFAULT 0,
    low_stock   INTEGER NOT NULL DEFAULT 0,
    fractional  INTEGER NOT NULL DEFAULT 0,
    active      INTEGER NOT NULL DEFAULT 1,
    created_at  TEXT NOT NULL
);

CREATE TABLE sales (
    id          INTEGER PRIMARY KEY,
    day         TEXT NOT NULL,
    day_seq     INTEGER NOT NULL,
    receipt_no  TEXT NOT NULL UNIQUE,
    created_at  TEXT NOT NULL,
    subtotal    INTEGER NOT NULL,
    discount    INTEGER NOT NULL,
    vat_mode    TEXT NOT NULL CHECK (vat_mode IN ('none', 'included', 'excluded')),
    vat_rate_bp INTEGER NOT NULL,
    vat         INTEGER NOT NULL,
    total       INTEGER NOT NULL,
    cost_total  INTEGER NOT NULL,
    pay_method  TEXT NOT NULL CHECK (pay_method IN ('cash', 'promptpay')),
    received    INTEGER NOT NULL,
    change      INTEGER NOT NULL,
    voided_at   TEXT,
    void_reason TEXT,
    UNIQUE (day, day_seq)
);

-- ชื่อ ราคา และทุน เป็นสำเนา ณ เวลาขาย
CREATE TABLE sale_items (
    id         INTEGER PRIMARY KEY,
    sale_id    INTEGER NOT NULL REFERENCES sales(id),
    product_id INTEGER NOT NULL REFERENCES products(id),
    name       TEXT NOT NULL,
    unit       TEXT NOT NULL,
    qty        INTEGER NOT NULL CHECK (qty > 0),
    price      INTEGER NOT NULL,
    unit_cost  INTEGER NOT NULL,
    discount   INTEGER NOT NULL,
    line_total INTEGER NOT NULL
);
CREATE INDEX sale_items_sale ON sale_items(sale_id);
CREATE INDEX sale_items_product ON sale_items(product_id);

-- บันทึกแบบเพิ่มอย่างเดียว ไม่มีการแก้หรือลบ
CREATE TABLE stock_movements (
    id         INTEGER PRIMARY KEY,
    product_id INTEGER NOT NULL REFERENCES products(id),
    kind       TEXT NOT NULL CHECK (kind IN ('receive', 'adjust', 'sale', 'void')),
    qty        INTEGER NOT NULL,
    balance    INTEGER NOT NULL,
    unit_cost  INTEGER NOT NULL,
    note       TEXT NOT NULL DEFAULT '',
    sale_id    INTEGER REFERENCES sales(id),
    created_at TEXT NOT NULL
);
CREATE INDEX stock_movements_product ON stock_movements(product_id, id);

CREATE TABLE settings (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
