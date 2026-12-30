use crate::db::{Store, timestamp};
use crate::error::{Result, invalid};
use crate::money::{MAX_QTY, check_money, check_qty};
use crate::stock;
use chrono::NaiveDateTime;
use rusqlite::{Connection, OptionalExtension, Row, params};
use serde::{Deserialize, Serialize};

/// หน่วยใหญ่ของสินค้า เช่น กล่องละ 12 ชิ้น
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pack {
    pub unit: String,
    /// จำนวนชิ้นเต็มใน 1 แพ็ก
    pub size: i64,
    /// ว่าง = ไม่ขายยกแพ็ก
    pub price: Option<i64>,
    pub barcode: Option<String>,
}

const MAX_PACK_SIZE: i64 = 10_000;

#[derive(Debug, Clone, Serialize)]
pub struct Product {
    pub id: i64,
    pub barcode: Option<String>,
    pub name: String,
    pub category: Option<String>,
    pub unit: String,
    pub cost: i64,
    pub price: i64,
    pub stock: i64,
    pub low_stock: i64,
    pub fractional: bool,
    pub active: bool,
    pub pack: Option<Pack>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ProductInput {
    pub barcode: Option<String>,
    pub name: String,
    pub category: Option<String>,
    pub unit: String,
    pub cost: i64,
    pub price: i64,
    pub low_stock: i64,
    pub fractional: bool,
    #[serde(default)]
    pub pack: Option<Pack>,
}

const SELECT: &str = "SELECT p.id, p.barcode, p.name, c.name, p.unit, p.cost, p.price, p.stock,
    p.low_stock, p.fractional, p.active, p.pack_unit, p.pack_size, p.pack_price, p.pack_barcode
    FROM products p LEFT JOIN categories c ON c.id = p.category_id";

fn from_row(row: &Row) -> rusqlite::Result<Product> {
    Ok(Product {
        id: row.get(0)?,
        barcode: row.get(1)?,
        name: row.get(2)?,
        category: row.get(3)?,
        unit: row.get(4)?,
        cost: row.get(5)?,
        price: row.get(6)?,
        stock: row.get(7)?,
        low_stock: row.get(8)?,
        fractional: row.get(9)?,
        active: row.get(10)?,
        pack: match (row.get(11)?, row.get(12)?) {
            (Some(unit), Some(size)) => Some(Pack {
                unit,
                size,
                price: row.get(13)?,
                barcode: row.get(14)?,
            }),
            _ => None,
        },
    })
}

pub(crate) fn find(conn: &Connection, id: i64) -> Result<Product> {
    match conn
        .query_row(&format!("{SELECT} WHERE p.id = ?1"), [id], from_row)
        .optional()?
    {
        Some(product) => Ok(product),
        None => invalid("ไม่พบสินค้านี้"),
    }
}

fn clean(text: Option<String>) -> Option<String> {
    text.map(|t| t.trim().to_owned()).filter(|t| !t.is_empty())
}

fn category_id(conn: &Connection, name: Option<&str>) -> Result<Option<i64>> {
    let Some(name) = name else { return Ok(None) };
    conn.execute(
        "INSERT INTO categories (name) VALUES (?1) ON CONFLICT DO NOTHING",
        [name],
    )?;
    Ok(Some(conn.query_row(
        "SELECT id FROM categories WHERE name = ?1",
        [name],
        |r| r.get(0),
    )?))
}

fn check_pack(pack: Pack, unit: &str, barcode: Option<&str>) -> Result<Pack> {
    let pack = Pack {
        unit: pack.unit.trim().to_owned(),
        barcode: clean(pack.barcode),
        ..pack
    };
    if pack.unit.is_empty() {
        return invalid("กรุณาใส่ว่าเรียกหน่วยใหญ่ว่าอะไร เช่น กล่อง แพ็ก ลัง");
    }
    if pack.unit == unit {
        return invalid(format!(
            "หน่วยใหญ่กับหน่วยนับเป็น \"{unit}\" เหมือนกัน กรุณาใช้คนละชื่อ"
        ));
    }
    if !(2..=MAX_PACK_SIZE).contains(&pack.size) {
        return invalid(format!("1 {} ต้องมี 2 ถึง 10,000 {unit}", pack.unit));
    }
    if let Some(price) = pack.price {
        check_money(price, "ราคาขาย")?;
        if price == 0 {
            return invalid(format!("กรุณาใส่ราคาขายต่อ{}", pack.unit));
        }
    }
    if pack.barcode.is_some() {
        if pack.price.is_none() {
            return invalid(format!("มีบาร์โค้ดแล้ว ต้องใส่ราคาขายต่อ{}ด้วย", pack.unit));
        }
        if pack.barcode.as_deref() == barcode {
            return invalid(format!("บาร์โค้ดของ{}ต้องไม่ซ้ำกับของ{unit}", pack.unit));
        }
    }
    Ok(pack)
}

fn validate(conn: &Connection, input: ProductInput, own_id: Option<i64>) -> Result<ProductInput> {
    let input = ProductInput {
        barcode: clean(input.barcode),
        category: clean(input.category),
        name: input.name.trim().to_owned(),
        unit: input.unit.trim().to_owned(),
        ..input
    };
    if input.name.is_empty() {
        return invalid("กรุณาใส่ชื่อสินค้า");
    }
    if input.unit.is_empty() {
        return invalid("กรุณาใส่หน่วยนับ เช่น ชิ้น ขวด กก.");
    }
    check_money(input.cost, "ราคาทุน")?;
    check_money(input.price, "ราคาขาย")?;
    if !(0..=MAX_QTY).contains(&input.low_stock) {
        return invalid("จุดเตือนใกล้หมดไม่ถูกต้อง");
    }
    let pack = match input.pack {
        Some(pack) => Some(check_pack(pack, &input.unit, input.barcode.as_deref())?),
        None => None,
    };
    let input = ProductInput { pack, ..input };
    let pack_barcode = input.pack.as_ref().and_then(|p| p.barcode.as_ref());
    for barcode in input.barcode.iter().chain(pack_barcode) {
        let owner: Option<String> = conn
            .query_row(
                "SELECT name FROM products
                 WHERE (barcode = ?1 OR pack_barcode = ?1) AND id IS NOT ?2",
                params![barcode, own_id],
                |r| r.get(0),
            )
            .optional()?;
        if let Some(owner) = owner {
            return invalid(format!("บาร์โค้ด {barcode} ใช้กับ \"{owner}\" อยู่แล้ว"));
        }
    }
    Ok(input)
}

impl Store {
    /// สินค้าทั้งหมด รวมที่เลิกขายแล้ว เรียงตามชื่อ
    pub fn products(&self) -> Result<Vec<Product>> {
        let mut stmt = self
            .conn
            .prepare(&format!("{SELECT} ORDER BY p.name, p.id"))?;
        let rows = stmt.query_map([], from_row)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn product(&self, id: i64) -> Result<Product> {
        find(&self.conn, id)
    }

    pub fn create_product(
        &mut self,
        input: ProductInput,
        initial_stock: i64,
        now: NaiveDateTime,
    ) -> Result<Product> {
        let tx = self.conn.transaction()?;
        let input = validate(&tx, input, None)?;
        let category = category_id(&tx, input.category.as_deref())?;
        tx.execute(
            "INSERT INTO products
             (barcode, name, category_id, unit, cost, price, low_stock, fractional, created_at,
              pack_unit, pack_size, pack_price, pack_barcode)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
            params![
                input.barcode,
                input.name,
                category,
                input.unit,
                input.cost,
                input.price,
                input.low_stock,
                input.fractional,
                timestamp(now),
                input.pack.as_ref().map(|p| &p.unit),
                input.pack.as_ref().map(|p| p.size),
                input.pack.as_ref().map(|p| p.price),
                input.pack.as_ref().map(|p| &p.barcode)
            ],
        )?;
        let id = tx.last_insert_rowid();
        if initial_stock != 0 {
            check_qty(initial_stock, input.fractional)?;
            stock::add(
                &tx,
                id,
                initial_stock,
                input.cost,
                "receive",
                "สต็อกเริ่มต้น",
                None,
                now,
            )?;
        }
        let product = find(&tx, id)?;
        tx.commit()?;
        Ok(product)
    }

    pub fn update_product(&mut self, id: i64, input: ProductInput) -> Result<Product> {
        let tx = self.conn.transaction()?;
        find(&tx, id)?;
        let input = validate(&tx, input, Some(id))?;
        let category = category_id(&tx, input.category.as_deref())?;
        tx.execute(
            "UPDATE products SET barcode = ?2, name = ?3, category_id = ?4, unit = ?5, cost = ?6,
             price = ?7, low_stock = ?8, fractional = ?9, pack_unit = ?10, pack_size = ?11,
             pack_price = ?12, pack_barcode = ?13 WHERE id = ?1",
            params![
                id,
                input.barcode,
                input.name,
                category,
                input.unit,
                input.cost,
                input.price,
                input.low_stock,
                input.fractional,
                input.pack.as_ref().map(|p| &p.unit),
                input.pack.as_ref().map(|p| p.size),
                input.pack.as_ref().map(|p| p.price),
                input.pack.as_ref().map(|p| &p.barcode)
            ],
        )?;
        tx.execute(
            "DELETE FROM categories WHERE id NOT IN
             (SELECT category_id FROM products WHERE category_id IS NOT NULL)",
            [],
        )?;
        let product = find(&tx, id)?;
        tx.commit()?;
        Ok(product)
    }

    /// เลิกขายหรือกลับมาขาย ประวัติเดิมอยู่ครบ
    pub fn set_product_active(&mut self, id: i64, active: bool) -> Result<Product> {
        self.conn.execute(
            "UPDATE products SET active = ?2 WHERE id = ?1",
            params![id, active],
        )?;
        self.product(id)
    }
}
