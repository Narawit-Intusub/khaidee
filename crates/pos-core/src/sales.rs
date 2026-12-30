use crate::db::{Store, timestamp};
use crate::error::{Result, invalid};
use crate::money::{UNIT, check_money, check_qty, line_amount, pack_pieces};
use crate::products::find;
use crate::vat::{self, VAT_RATE_BP, VatMode};
use crate::{credit, settings, stock};
use chrono::NaiveDateTime;
use rusqlite::{Connection, OptionalExtension, Row, params};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// 1,000 ล้านบาทต่อบิล
const MAX_BILL: i64 = 100_000_000_000;
const OPEN_ITEM_NAME: &str = "สินค้าทั่วไป";
const OPEN_ITEM_UNIT: &str = "ชิ้น";

/// สินค้าที่ลงทะเบียนไว้ หรือของไม่มีบาร์โค้ดที่คนขายใส่ราคาเอง (`product_id` ว่าง)
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct CartItem {
    pub product_id: Option<i64>,
    /// ขายยกแพ็ก `qty` เป็นจำนวนแพ็ก
    pub pack: bool,
    /// ใช้เฉพาะรายการที่ใส่ราคาเอง ว่างได้
    pub name: String,
    /// ใช้เฉพาะรายการที่ใส่ราคาเอง สินค้าที่ลงทะเบียนใช้ราคาจากฐานข้อมูลเสมอ
    pub price: i64,
    pub qty: i64,
    pub discount: i64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Cart {
    pub items: Vec<CartItem>,
    /// ส่วนลดท้ายบิล
    #[serde(default)]
    pub discount: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PayMethod {
    Cash,
    Promptpay,
    /// เซ็นไว้ก่อน ยังไม่จ่าย พร้อมรหัสลูกค้า
    Credit(i64),
}

#[derive(Debug, Clone, Serialize)]
pub struct QuoteLine {
    pub product_id: Option<i64>,
    pub name: String,
    pub unit: String,
    pub qty: i64,
    pub price: i64,
    pub discount: i64,
    pub total: i64,
    /// ของในระบบไม่พอ เตือนอย่างเดียว ยังขายได้
    pub short: bool,
    /// ทุนต่อหน่วยที่ขาย ถ้าขายยกแพ็กคือทุนทั้งแพ็ก
    #[serde(skip)]
    unit_cost: i64,
    /// จำนวนชิ้นต่อหน่วยที่ขาย
    #[serde(skip)]
    pack_size: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Quote {
    pub lines: Vec<QuoteLine>,
    pub subtotal: i64,
    pub discount: i64,
    pub vat_mode: VatMode,
    pub vat: i64,
    pub total: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct SaleItem {
    pub product_id: Option<i64>,
    pub name: String,
    pub unit: String,
    pub qty: i64,
    pub price: i64,
    pub discount: i64,
    pub line_total: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Sale {
    pub id: i64,
    pub receipt_no: String,
    pub created_at: String,
    pub subtotal: i64,
    pub discount: i64,
    pub vat_mode: VatMode,
    pub vat: i64,
    pub total: i64,
    pub pay_method: String,
    pub received: i64,
    pub change: i64,
    pub voided_at: Option<String>,
    pub void_reason: Option<String>,
    /// มีเฉพาะบิลที่เซ็นไว้
    pub customer_id: Option<i64>,
    pub customer_name: Option<String>,
    pub items: Vec<SaleItem>,
}

const SELECT: &str = "SELECT id, receipt_no, created_at, subtotal, discount, vat_mode, vat, total,
    pay_method, received, change, voided_at, void_reason, customer_id,
    (SELECT name FROM customers WHERE id = customer_id) FROM sales";

fn from_row(r: &Row) -> rusqlite::Result<Sale> {
    Ok(Sale {
        id: r.get(0)?,
        receipt_no: r.get(1)?,
        created_at: r.get(2)?,
        subtotal: r.get(3)?,
        discount: r.get(4)?,
        vat_mode: VatMode::parse(&r.get::<_, String>(5)?),
        vat: r.get(6)?,
        total: r.get(7)?,
        pay_method: r.get(8)?,
        received: r.get(9)?,
        change: r.get(10)?,
        voided_at: r.get(11)?,
        void_reason: r.get(12)?,
        customer_id: r.get(13)?,
        customer_name: r.get(14)?,
        items: Vec::new(),
    })
}

/// ราคาและชื่อของรายการ ยังไม่คิดส่วนลดและยอดรวม
fn price_item(conn: &Connection, item: &CartItem) -> Result<QuoteLine> {
    let Some(id) = item.product_id else {
        check_money(item.price, "ราคาขาย")?;
        if item.price == 0 {
            return invalid("กรุณาใส่ราคา");
        }
        check_qty(item.qty, false)?;
        let name = match item.name.trim() {
            "" => OPEN_ITEM_NAME,
            name => name,
        };
        return Ok(QuoteLine {
            product_id: None,
            name: name.to_owned(),
            unit: OPEN_ITEM_UNIT.to_owned(),
            qty: item.qty,
            price: item.price,
            discount: item.discount,
            total: 0,
            short: false,
            unit_cost: 0,
            pack_size: 1,
        });
    };
    let product = find(conn, id)?;
    if !product.active {
        return invalid(format!("\"{}\" เลิกขายแล้ว", product.name));
    }
    let (unit, price, pack_size) = if item.pack {
        let Some((pack, price)) = product.pack.and_then(|p| p.price.map(|price| (p, price))) else {
            return invalid(format!("\"{}\" ไม่ได้ตั้งให้ขายยกแพ็ก", product.name));
        };
        pack_pieces(item.qty, pack.size)?;
        (pack.unit, price, pack.size)
    } else {
        check_qty(item.qty, product.fractional)?;
        (product.unit, product.price, 1)
    };
    Ok(QuoteLine {
        product_id: Some(id),
        short: false,
        name: product.name,
        unit,
        qty: item.qty,
        price,
        discount: item.discount,
        total: 0,
        unit_cost: product.cost * pack_size,
        pack_size,
    })
}

fn quote(conn: &Connection, cart: &Cart) -> Result<Quote> {
    let mode = settings::load(conn)?.vat_mode;
    let mut wanted: HashMap<i64, i64> = HashMap::new();
    let mut lines = Vec::with_capacity(cart.items.len());
    let mut subtotal: i64 = 0;
    for item in &cart.items {
        let mut line = price_item(conn, item)?;
        let gross = line_amount(line.price, line.qty);
        if !(0..=gross).contains(&line.discount) {
            return invalid(format!("ส่วนลดของ \"{}\" มากกว่าราคาสินค้า", line.name));
        }
        line.total = gross - line.discount;
        subtotal += line.total;
        if subtotal > MAX_BILL {
            return invalid("ยอดบิลสูงเกินไป");
        }
        if let Some(id) = line.product_id {
            // สินค้าเดียวกันอาจอยู่หลายแถว ต้องเทียบสต็อกกับจำนวนรวม
            let wanted = wanted.entry(id).or_default();
            *wanted += line.qty * line.pack_size;
            line.short = *wanted > find(conn, id)?.stock;
        }
        lines.push(line);
    }
    if !(0..=subtotal).contains(&cart.discount) {
        return invalid("ส่วนลดท้ายบิลมากกว่ายอดรวม");
    }
    let (vat, total) = vat::apply(mode, subtotal - cart.discount);
    Ok(Quote {
        lines,
        subtotal,
        discount: cart.discount,
        vat_mode: mode,
        vat,
        total,
    })
}

fn load_sale(conn: &Connection, id: i64) -> Result<Sale> {
    let Some(mut sale) = conn
        .query_row(&format!("{SELECT} WHERE id = ?1"), [id], from_row)
        .optional()?
    else {
        return invalid("ไม่พบบิลนี้");
    };
    let mut stmt = conn.prepare(
        "SELECT product_id, name, unit, qty, price, discount, line_total
         FROM sale_items WHERE sale_id = ?1 ORDER BY id",
    )?;
    let rows = stmt.query_map([id], |r| {
        Ok(SaleItem {
            product_id: r.get(0)?,
            name: r.get(1)?,
            unit: r.get(2)?,
            qty: r.get(3)?,
            price: r.get(4)?,
            discount: r.get(5)?,
            line_total: r.get(6)?,
        })
    })?;
    sale.items = rows.collect::<rusqlite::Result<_>>()?;
    Ok(sale)
}

impl Store {
    pub fn quote(&self, cart: &Cart) -> Result<Quote> {
        quote(&self.conn, cart)
    }

    /// บันทึกบิล ตัดสต็อก และออกเลขที่ใน transaction เดียว
    ///
    /// `expected_total` คือยอดที่คนขายเห็นบนจอ ถ้าไม่ตรงกับยอดที่คำนวณใหม่จะไม่บันทึก
    pub fn create_sale(
        &mut self,
        cart: &Cart,
        method: PayMethod,
        received: i64,
        expected_total: i64,
        now: NaiveDateTime,
    ) -> Result<Sale> {
        if cart.items.is_empty() {
            return invalid("ยังไม่มีสินค้าในบิล");
        }
        let tx = self.conn.transaction()?;
        let quote = quote(&tx, cart)?;
        if quote.total != expected_total {
            return invalid("ราคาหรือการตั้งค่าเปลี่ยนไป กรุณาตรวจยอดแล้วรับเงินใหม่");
        }
        let (method_name, received, change, customer_id) = match method {
            PayMethod::Cash if received < quote.total => return invalid("รับเงินมาไม่พอ"),
            PayMethod::Cash if received > MAX_BILL * 2 => {
                return invalid("จำนวนเงินที่รับไม่ถูกต้อง");
            }
            PayMethod::Cash => ("cash", received, received - quote.total, None),
            PayMethod::Promptpay => ("promptpay", quote.total, 0, None),
            PayMethod::Credit(id) => {
                if !credit::find(&tx, id)?.active {
                    return invalid("ลูกค้าคนนี้ถูกเอาออกจากรายชื่อแล้ว");
                }
                ("credit", 0, 0, Some(id))
            }
        };
        let cost_total: i64 = quote
            .lines
            .iter()
            .map(|l| line_amount(l.unit_cost, l.qty))
            .sum();
        let day = now.format("%Y-%m-%d").to_string();
        let seq: i64 = tx.query_row(
            "SELECT COALESCE(MAX(day_seq), 0) + 1 FROM sales WHERE day = ?1",
            [&day],
            |r| r.get(0),
        )?;
        let receipt_no = format!("{}-{seq:04}", now.format("%y%m%d"));
        tx.execute(
            "INSERT INTO sales (day, day_seq, receipt_no, created_at, subtotal, discount, vat_mode,
             vat_rate_bp, vat, total, cost_total, pay_method, received, change, customer_id)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)",
            params![
                day,
                seq,
                receipt_no,
                timestamp(now),
                quote.subtotal,
                quote.discount,
                quote.vat_mode.as_str(),
                if quote.vat_mode == VatMode::None {
                    0
                } else {
                    VAT_RATE_BP
                },
                quote.vat,
                quote.total,
                cost_total,
                method_name,
                received,
                change,
                customer_id
            ],
        )?;
        let id = tx.last_insert_rowid();
        for line in &quote.lines {
            tx.execute(
                "INSERT INTO sale_items (sale_id, product_id, name, unit, qty, price, unit_cost,
                 discount, line_total, pack_size) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![
                    id,
                    line.product_id,
                    line.name,
                    line.unit,
                    line.qty,
                    line.price,
                    line.unit_cost,
                    line.discount,
                    line.total,
                    line.pack_size
                ],
            )?;
            if let Some(product_id) = line.product_id {
                let note = if line.pack_size == 1 {
                    String::new()
                } else {
                    format!("{} {}", line.qty / UNIT, line.unit)
                };
                stock::record(
                    &tx,
                    product_id,
                    -line.qty * line.pack_size,
                    line.unit_cost / line.pack_size,
                    "sale",
                    &note,
                    Some(id),
                    now,
                )?;
            }
        }
        let sale = load_sale(&tx, id)?;
        tx.commit()?;
        Ok(sale)
    }

    pub fn sale(&self, id: i64) -> Result<Sale> {
        load_sale(&self.conn, id)
    }

    /// บิลในช่วงวันที่ (รวมวันแรกและวันสุดท้าย) ล่าสุดก่อน ไม่รวมรายการสินค้า
    pub fn sales(&self, from: &str, to: &str, search: &str) -> Result<Vec<Sale>> {
        let mut stmt = self.conn.prepare(&format!(
            "{SELECT} WHERE day BETWEEN ?1 AND ?2 AND instr(receipt_no, ?3) > 0
             ORDER BY id DESC LIMIT 1000"
        ))?;
        let rows = stmt.query_map(params![from, to, search.trim()], from_row)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// ยกเลิกบิลและคืนสต็อก ตัวบิลยังอยู่ในประวัติ
    pub fn void_sale(&mut self, id: i64, reason: &str, now: NaiveDateTime) -> Result<Sale> {
        let reason = reason.trim();
        if reason.is_empty() {
            return invalid("กรุณาใส่เหตุผลที่ยกเลิกบิล");
        }
        let tx = self.conn.transaction()?;
        if load_sale(&tx, id)?.voided_at.is_some() {
            return invalid("บิลนี้ถูกยกเลิกไปแล้ว");
        }
        tx.execute(
            "UPDATE sales SET voided_at = ?2, void_reason = ?3 WHERE id = ?1",
            params![id, timestamp(now), reason],
        )?;
        let items: Vec<(i64, i64, i64)> = tx
            .prepare(
                "SELECT product_id, qty * pack_size, unit_cost / pack_size FROM sale_items
                 WHERE sale_id = ?1 AND product_id IS NOT NULL",
            )?
            .query_map([id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
            .collect::<rusqlite::Result<_>>()?;
        for (product_id, qty, unit_cost) in items {
            stock::add(
                &tx,
                product_id,
                qty,
                unit_cost,
                "void",
                reason,
                Some(id),
                now,
            )?;
        }
        let sale = load_sale(&tx, id)?;
        tx.commit()?;
        Ok(sale)
    }
}
