-- เซ็นไว้ก่อน: ลูกค้าที่ค้างจ่าย และเงินที่มาจ่ายทีหลัง
CREATE TABLE customers (
    id         INTEGER PRIMARY KEY,
    name       TEXT NOT NULL,
    phone      TEXT NOT NULL DEFAULT '',
    active     INTEGER NOT NULL DEFAULT 1,
    created_at TEXT NOT NULL
);

CREATE TABLE debt_payments (
    id          INTEGER PRIMARY KEY,
    customer_id INTEGER NOT NULL REFERENCES customers(id),
    day         TEXT NOT NULL,
    created_at  TEXT NOT NULL,
    amount      INTEGER NOT NULL CHECK (amount > 0),
    method      TEXT NOT NULL CHECK (method IN ('cash', 'promptpay')),
    voided_at   TEXT
);
CREATE INDEX debt_payments_customer ON debt_payments(customer_id);
CREATE INDEX debt_payments_day ON debt_payments(day);

-- SQLite แก้ CHECK ของตารางเดิมไม่ได้ จึงต้องสร้างใหม่แล้วย้ายข้อมูล
CREATE TABLE sales_new (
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
    pay_method  TEXT NOT NULL CHECK (pay_method IN ('cash', 'promptpay', 'credit')),
    received    INTEGER NOT NULL,
    change      INTEGER NOT NULL,
    voided_at   TEXT,
    void_reason TEXT,
    customer_id INTEGER REFERENCES customers(id),
    UNIQUE (day, day_seq),
    CHECK ((pay_method = 'credit') = (customer_id IS NOT NULL))
);
INSERT INTO sales_new
    SELECT id, day, day_seq, receipt_no, created_at, subtotal, discount, vat_mode, vat_rate_bp,
           vat, total, cost_total, pay_method, received, change, voided_at, void_reason, NULL
    FROM sales;
DROP TABLE sales;
ALTER TABLE sales_new RENAME TO sales;
CREATE INDEX sales_customer ON sales(customer_id);
