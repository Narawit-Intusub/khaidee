use crate::db::{Store, timestamp};
use crate::error::{Result, invalid};
use crate::money::{check_qty, line_amount};
use crate::products::find;
use crate::vat::{self, VAT_RATE_BP, VatMode};
use crate::{settings, stock};
use chrono::NaiveDateTime;
use rusqlite::{Connection, OptionalExtension, Row, params};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// 1,000 ล้านบาทต่อบิล
const MAX_BILL: i64 = 100_000_000_000;

#[derive(Debug, Clone, Deserialize)]
pub struct CartItem {
    pub product_id: i64,
    pub qty: i64,
    #[serde(default)]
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
}

#[derive(Debug, Clone, Serialize)]
pub struct QuoteLine {
    pub product_id: i64,
    pub name: String,
    pub unit: String,
    pub qty: i64,
    pub price: i64,
    pub discount: i64,
    pub total: i64,
    /// ของในระบบไม่พอ เตือนอย่างเดียว ยังขายได้
    pub short: bool,
    #[serde(skip)]
    unit_cost: i64,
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
    pub product_id: i64,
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
    pub items: Vec<SaleItem>,
}

const SELECT: &str = "SELECT id, receipt_no, created_at, subtotal, discount, vat_mode, vat, total,
    pay_method, received, change, voided_at, void_reason FROM sales";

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
        items: Vec::new(),
    })
}

fn quote(conn: &Connection, cart: &Cart) -> Result<Quote> {
    let mode = settings::load(conn)?.vat_mode;
    let mut wanted: HashMap<i64, i64> = HashMap::new();
    let mut lines = Vec::with_capacity(cart.items.len());
    let mut subtotal: i64 = 0;
    for item in &cart.items {
        let product = find(conn, item.product_id)?;
        if !product.active {
            return invalid(format!("\"{}\" เลิกขายแล้ว", product.name));
        }
        check_qty(item.qty, product.fractional)?;
        let gross = line_amount(product.price, item.qty);
        if !(0..=gross).contains(&item.discount) {
            return invalid(format!("ส่วนลดของ \"{}\" มากกว่าราคาสินค้า", product.name));
        }
        let total = gross - item.discount;
        subtotal += total;
        if subtotal > MAX_BILL {
            return invalid("ยอดบิลสูงเกินไป");
        }
        let wanted = wanted.entry(product.id).or_default();
        *wanted += item.qty;
        lines.push(QuoteLine {
            product_id: product.id,
            short: *wanted > product.stock,
            name: product.name,
            unit: product.unit,
            qty: item.qty,
            price: product.price,
            discount: item.discount,
            total,
            unit_cost: product.cost,
        });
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
        let (method_name, received) = match method {
            PayMethod::Cash => ("cash", received),
            PayMethod::Promptpay => ("promptpay", quote.total),
        };
        if received < quote.total {
            return invalid("รับเงินมาไม่พอ");
        }
        if received > MAX_BILL * 2 {
            return invalid("จำนวนเงินที่รับไม่ถูกต้อง");
        }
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
             vat_rate_bp, vat, total, cost_total, pay_method, received, change)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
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
                received - quote.total
            ],
        )?;
        let id = tx.last_insert_rowid();
        for line in &quote.lines {
            tx.execute(
                "INSERT INTO sale_items (sale_id, product_id, name, unit, qty, price, unit_cost,
                 discount, line_total) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                params![
                    id,
                    line.product_id,
                    line.name,
                    line.unit,
                    line.qty,
                    line.price,
                    line.unit_cost,
                    line.discount,
                    line.total
                ],
            )?;
            stock::record(
                &tx,
                line.product_id,
                -line.qty,
                line.unit_cost,
                "sale",
                "",
                Some(id),
                now,
            )?;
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
            .prepare("SELECT product_id, qty, unit_cost FROM sale_items WHERE sale_id = ?1")?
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
