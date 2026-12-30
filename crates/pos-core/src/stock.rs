use crate::db::{Store, timestamp};
use crate::error::{Result, invalid};
use crate::money::{MAX_QTY, UNIT, check_money, check_qty, check_whole, div_round, pack_pieces};
use crate::products::{Product, find};
use chrono::NaiveDateTime;
use rusqlite::{Connection, params};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct Movement {
    pub id: i64,
    pub product_id: i64,
    pub product_name: String,
    pub unit: String,
    pub kind: String,
    pub qty: i64,
    pub balance: i64,
    pub note: String,
    pub receipt_no: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Serialize)]
pub struct StockSummary {
    pub product_count: i64,
    pub low_count: i64,
    /// มูลค่าตามทุนเฉลี่ย
    pub value: i64,
}

/// บันทึกการเคลื่อนไหวและปรับยอดคงเหลือ ต้องเรียกภายใน transaction
#[allow(clippy::too_many_arguments)]
pub(crate) fn record(
    conn: &Connection,
    product_id: i64,
    qty: i64,
    unit_cost: i64,
    kind: &str,
    note: &str,
    sale_id: Option<i64>,
    now: NaiveDateTime,
) -> Result<()> {
    let balance: i64 = conn.query_row(
        "UPDATE products SET stock = stock + ?2 WHERE id = ?1 RETURNING stock",
        params![product_id, qty],
        |r| r.get(0),
    )?;
    conn.execute(
        "INSERT INTO stock_movements
         (product_id, kind, qty, balance, unit_cost, note, sale_id, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            product_id,
            kind,
            qty,
            balance,
            unit_cost,
            note,
            sale_id,
            timestamp(now)
        ],
    )?;
    Ok(())
}

/// ของเข้า: คิดทุนเฉลี่ยถ่วงน้ำหนักใหม่ก่อนเพิ่มยอด
#[allow(clippy::too_many_arguments)]
pub(crate) fn add(
    conn: &Connection,
    product_id: i64,
    qty: i64,
    unit_cost: i64,
    kind: &str,
    note: &str,
    sale_id: Option<i64>,
    now: NaiveDateTime,
) -> Result<()> {
    let product = find(conn, product_id)?;
    if product.stock + qty > MAX_QTY {
        return invalid("ยอดคงเหลือเกิน 1,000,000 หน่วย");
    }
    let cost = if product.stock <= 0 {
        unit_cost
    } else {
        div_round(
            product.stock * product.cost + qty * unit_cost,
            product.stock + qty,
        )
    };
    conn.execute(
        "UPDATE products SET cost = ?2 WHERE id = ?1",
        params![product_id, cost],
    )?;
    record(conn, product_id, qty, unit_cost, kind, note, sale_id, now)
}

impl Store {
    /// `as_pack`: จำนวนและทุนที่ส่งมาเป็นต่อแพ็ก ระบบแปลงเป็นชิ้นให้
    pub fn receive_stock(
        &mut self,
        product_id: i64,
        qty: i64,
        unit_cost: i64,
        as_pack: bool,
        note: &str,
        now: NaiveDateTime,
    ) -> Result<Product> {
        let tx = self.conn.transaction()?;
        let product = find(&tx, product_id)?;
        check_money(unit_cost, "ราคาทุน")?;
        let mut note = note.trim().to_owned();
        let (qty, unit_cost) = if as_pack {
            let Some(pack) = product.pack else {
                return invalid(format!("ยังไม่ได้ตั้งหน่วยใหญ่ของ \"{}\"", product.name));
            };
            let pieces = pack_pieces(qty, pack.size)?;
            note = format!("{} {} {note}", qty / UNIT, pack.unit)
                .trim_end()
                .to_owned();
            (pieces, div_round(unit_cost, pack.size))
        } else {
            check_qty(qty, product.fractional)?;
            (qty, unit_cost)
        };
        add(&tx, product_id, qty, unit_cost, "receive", &note, None, now)?;
        let product = find(&tx, product_id)?;
        tx.commit()?;
        Ok(product)
    }

    /// ตั้งยอดคงเหลือให้ตรงกับที่นับได้จริง
    pub fn adjust_stock(
        &mut self,
        product_id: i64,
        counted: i64,
        reason: &str,
        now: NaiveDateTime,
    ) -> Result<Product> {
        let reason = reason.trim();
        if reason.is_empty() {
            return invalid("กรุณาใส่เหตุผลที่ปรับยอด");
        }
        if !(0..=MAX_QTY).contains(&counted) {
            return invalid("จำนวนที่นับได้ไม่ถูกต้อง");
        }
        let tx = self.conn.transaction()?;
        let product = find(&tx, product_id)?;
        check_whole(counted, product.fractional)?;
        if counted == product.stock {
            return invalid("จำนวนที่นับได้ตรงกับในระบบอยู่แล้ว");
        }
        record(
            &tx,
            product_id,
            counted - product.stock,
            product.cost,
            "adjust",
            reason,
            None,
            now,
        )?;
        let product = find(&tx, product_id)?;
        tx.commit()?;
        Ok(product)
    }

    /// ล่าสุดก่อน ไม่ระบุสินค้า = ทุกสินค้า
    pub fn movements(&self, product_id: Option<i64>, limit: i64) -> Result<Vec<Movement>> {
        let mut stmt = self.conn.prepare(
            "SELECT m.id, m.product_id, p.name, p.unit, m.kind, m.qty, m.balance, m.note,
                    s.receipt_no, m.created_at
             FROM stock_movements m
             JOIN products p ON p.id = m.product_id
             LEFT JOIN sales s ON s.id = m.sale_id
             WHERE ?1 IS NULL OR m.product_id = ?1
             ORDER BY m.id DESC LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![product_id, limit], |r| {
            Ok(Movement {
                id: r.get(0)?,
                product_id: r.get(1)?,
                product_name: r.get(2)?,
                unit: r.get(3)?,
                kind: r.get(4)?,
                qty: r.get(5)?,
                balance: r.get(6)?,
                note: r.get(7)?,
                receipt_no: r.get(8)?,
                created_at: r.get(9)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn stock_summary(&self) -> Result<StockSummary> {
        let mut summary = StockSummary {
            product_count: 0,
            low_count: 0,
            value: 0,
        };
        for product in self.products()? {
            if product.active {
                summary.product_count += 1;
                summary.low_count += i64::from(product.stock <= product.low_stock);
            }
            summary.value += div_round(product.stock.max(0) * product.cost, crate::money::UNIT);
        }
        Ok(summary)
    }
}
