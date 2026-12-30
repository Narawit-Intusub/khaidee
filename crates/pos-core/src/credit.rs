//! ลูกค้าที่เซ็นไว้ก่อน ยอดค้าง = บิลที่เซ็นไว้ (ไม่รวมที่ยกเลิก) ลบเงินที่มาจ่ายแล้ว

use crate::db::{Store, timestamp};
use crate::error::{Result, invalid};
use crate::sales::PayMethod;
use chrono::NaiveDateTime;
use rusqlite::{Connection, OptionalExtension, Row, params};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct Customer {
    pub id: i64,
    pub name: String,
    pub phone: String,
    pub active: bool,
    /// ติดลบได้ ถ้ายกเลิกบิลที่จ่ายไปแล้ว แปลว่าร้านค้างลูกค้า
    pub balance: i64,
    /// เวลาที่เซ็นครั้งล่าสุด
    pub last_sale_at: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum EntryKind {
    Sale,
    Payment,
}

#[derive(Debug, Clone, Serialize)]
pub struct LedgerEntry {
    pub kind: EntryKind,
    pub id: i64,
    pub created_at: String,
    /// เฉพาะบิล
    pub receipt_no: Option<String>,
    /// เฉพาะการจ่าย
    pub method: Option<String>,
    pub amount: i64,
    /// เฉพาะบิล: ส่วนที่ยังไม่จ่าย เงินที่จ่ายหักบิลเก่าสุดก่อน
    pub due: i64,
}

const SELECT: &str = "SELECT c.id, c.name, c.phone, c.active,
    (SELECT COALESCE(SUM(total), 0) FROM sales WHERE customer_id = c.id AND voided_at IS NULL)
    - (SELECT COALESCE(SUM(amount), 0) FROM debt_payments
       WHERE customer_id = c.id AND voided_at IS NULL) AS balance,
    (SELECT MAX(created_at) FROM sales WHERE customer_id = c.id AND voided_at IS NULL)
    FROM customers c";

fn from_row(r: &Row) -> rusqlite::Result<Customer> {
    Ok(Customer {
        id: r.get(0)?,
        name: r.get(1)?,
        phone: r.get(2)?,
        active: r.get(3)?,
        balance: r.get(4)?,
        last_sale_at: r.get(5)?,
    })
}

pub(crate) fn find(conn: &Connection, id: i64) -> Result<Customer> {
    match conn
        .query_row(&format!("{SELECT} WHERE c.id = ?1"), [id], from_row)
        .optional()?
    {
        Some(customer) => Ok(customer),
        None => invalid("ไม่พบลูกค้าคนนี้"),
    }
}

/// คืนชื่อที่ตัดช่องว่างแล้ว ชื่อซ้ำกันจะทำให้เซ็นผิดคน จึงไม่ยอมให้มี
fn check_name(conn: &Connection, name: &str, own_id: Option<i64>) -> Result<String> {
    let name = name.trim();
    if name.is_empty() {
        return invalid("กรุณาใส่ชื่อลูกค้า");
    }
    let taken: bool = conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM customers WHERE name = ?1 AND active AND id IS NOT ?2)",
        params![name, own_id],
        |r| r.get(0),
    )?;
    if taken {
        return invalid(format!("มีชื่อ \"{name}\" อยู่แล้ว ใส่ให้ต่างกัน เช่น เพิ่มชื่อซอย"));
    }
    Ok(name.to_owned())
}

impl Store {
    /// ค้างมากสุดก่อน แล้วเรียงตามชื่อ คนที่เอาออกแล้วจะเห็นเฉพาะเมื่อยังมียอด
    pub fn customers(&self) -> Result<Vec<Customer>> {
        let mut stmt = self.conn.prepare(&format!(
            "SELECT * FROM ({SELECT}) WHERE active OR balance != 0 ORDER BY balance DESC, name"
        ))?;
        let rows = stmt.query_map([], from_row)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn create_customer(
        &mut self,
        name: &str,
        phone: &str,
        now: NaiveDateTime,
    ) -> Result<Customer> {
        let name = check_name(&self.conn, name, None)?;
        self.conn.execute(
            "INSERT INTO customers (name, phone, created_at) VALUES (?1, ?2, ?3)",
            params![name, phone.trim(), timestamp(now)],
        )?;
        find(&self.conn, self.conn.last_insert_rowid())
    }

    pub fn update_customer(&mut self, id: i64, name: &str, phone: &str) -> Result<Customer> {
        let name = check_name(&self.conn, name, Some(id))?;
        self.conn.execute(
            "UPDATE customers SET name = ?2, phone = ?3 WHERE id = ?1",
            params![id, name, phone.trim()],
        )?;
        find(&self.conn, id)
    }

    /// เอาออกจากรายชื่อ บิลเก่ายังอยู่ครบ
    pub fn remove_customer(&mut self, id: i64) -> Result<()> {
        if find(&self.conn, id)?.balance != 0 {
            return invalid("ยังมียอดค้างอยู่ เอาออกจากรายชื่อไม่ได้");
        }
        self.conn
            .execute("UPDATE customers SET active = 0 WHERE id = ?1", [id])?;
        Ok(())
    }

    /// บิลและการจ่ายของลูกค้า ล่าสุดก่อน ไม่รวมรายการที่ยกเลิก
    pub fn ledger(&self, customer_id: i64) -> Result<Vec<LedgerEntry>> {
        let mut entries: Vec<LedgerEntry> = self
            .conn
            .prepare(
                "SELECT 0 AS kind, id, created_at, receipt_no, NULL, total FROM sales
                 WHERE customer_id = ?1 AND voided_at IS NULL
                 UNION ALL
                 SELECT 1, id, created_at, NULL, method, amount FROM debt_payments
                 WHERE customer_id = ?1 AND voided_at IS NULL
                 ORDER BY created_at, kind, id",
            )?
            .query_map([customer_id], |r| {
                Ok(LedgerEntry {
                    kind: match r.get::<_, i64>(0)? {
                        0 => EntryKind::Sale,
                        _ => EntryKind::Payment,
                    },
                    id: r.get(1)?,
                    created_at: r.get(2)?,
                    receipt_no: r.get(3)?,
                    method: r.get(4)?,
                    amount: r.get(5)?,
                    due: 0,
                })
            })?
            .collect::<rusqlite::Result<_>>()?;
        let mut paid: i64 = entries
            .iter()
            .filter(|e| e.kind == EntryKind::Payment)
            .map(|e| e.amount)
            .sum();
        for sale in entries.iter_mut().filter(|e| e.kind == EntryKind::Sale) {
            let covered = paid.min(sale.amount);
            sale.due = sale.amount - covered;
            paid -= covered;
        }
        entries.reverse();
        Ok(entries)
    }

    /// รับเงินที่ลูกค้ามาจ่าย จ่ายบางส่วนได้ แต่ไม่เกินยอดค้าง
    pub fn pay_debt(
        &mut self,
        customer_id: i64,
        amount: i64,
        method: PayMethod,
        now: NaiveDateTime,
    ) -> Result<Customer> {
        let method = match method {
            PayMethod::Cash => "cash",
            PayMethod::Promptpay => "promptpay",
            PayMethod::Credit(_) => return invalid("เลือกเงินสดหรือพร้อมเพย์"),
        };
        let tx = self.conn.transaction()?;
        let customer = find(&tx, customer_id)?;
        if amount <= 0 {
            return invalid("กรุณาใส่ยอดที่รับ");
        }
        if amount > customer.balance {
            return invalid("ยอดที่รับมากกว่ายอดค้าง");
        }
        tx.execute(
            "INSERT INTO debt_payments (customer_id, day, created_at, amount, method)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                customer_id,
                now.format("%Y-%m-%d").to_string(),
                timestamp(now),
                amount,
                method
            ],
        )?;
        let customer = find(&tx, customer_id)?;
        tx.commit()?;
        Ok(customer)
    }

    /// ยกเลิกการรับเงินที่กดผิด ยอดค้างกลับมาเท่าเดิม
    pub fn void_payment(&mut self, id: i64, now: NaiveDateTime) -> Result<()> {
        let changed = self.conn.execute(
            "UPDATE debt_payments SET voided_at = ?2 WHERE id = ?1 AND voided_at IS NULL",
            params![id, timestamp(now)],
        )?;
        if changed == 0 {
            return invalid("ไม่พบรายการรับเงินนี้ หรือยกเลิกไปแล้ว");
        }
        Ok(())
    }
}
