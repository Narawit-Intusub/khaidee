use crate::db::Store;
use crate::error::{Result, invalid};
use chrono::NaiveDate;
use rusqlite::params;
use serde::Serialize;
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct DayTotal {
    pub day: String,
    pub sales: i64,
    pub profit: i64,
    pub bills: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct TopProduct {
    pub product_id: Option<i64>,
    pub name: String,
    pub unit: String,
    pub qty: i64,
    /// หลังส่วนลดรายการ ก่อนส่วนลดท้ายบิล
    pub amount: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Report {
    pub sales: i64,
    pub vat: i64,
    pub cost: i64,
    /// ยอดขาย - VAT - ทุน
    pub profit: i64,
    /// ยอดของรายการที่ใส่ราคาเอง ไม่มีทุนในระบบ กำไรส่วนนี้จึงสูงกว่าจริง
    pub no_cost: i64,
    pub bills: i64,
    pub voided: i64,
    pub cash: i64,
    pub promptpay: i64,
    /// ขายแบบเซ็นไว้ในช่วงนี้ นับเป็นยอดขายแล้วแม้ยังไม่ได้เงิน
    pub credit: i64,
    /// เงินที่ลูกค้ามาจ่ายหนี้ในช่วงนี้ ไม่นับซ้ำในยอดขาย
    pub repaid_cash: i64,
    pub repaid_promptpay: i64,
    pub days: Vec<DayTotal>,
    pub top: Vec<TopProduct>,
}

fn parse_day(text: &str) -> Result<NaiveDate> {
    match NaiveDate::parse_from_str(text, "%Y-%m-%d") {
        Ok(day) => Ok(day),
        Err(_) => invalid("วันที่ไม่ถูกต้อง"),
    }
}

impl Store {
    /// รายงานรวมวันแรกและวันสุดท้าย ไม่นับบิลที่ยกเลิก
    pub fn report(&self, from: &str, to: &str) -> Result<Report> {
        let (first, last) = (parse_day(from)?, parse_day(to)?);
        if first > last {
            return invalid("วันเริ่มต้นต้องไม่อยู่หลังวันสิ้นสุด");
        }
        if (last - first).num_days() > 366 {
            return invalid("เลือกช่วงได้ไม่เกิน 1 ปี");
        }
        let (from, to) = (first.to_string(), last.to_string());

        let mut report = self.conn.query_row(
            "SELECT COALESCE(SUM(total), 0), COALESCE(SUM(vat), 0), COALESCE(SUM(cost_total), 0),
                    COUNT(*),
                    COALESCE(SUM(CASE WHEN pay_method = 'cash' THEN total END), 0),
                    COALESCE(SUM(CASE WHEN pay_method = 'promptpay' THEN total END), 0),
                    (SELECT COUNT(*) FROM sales
                     WHERE day BETWEEN ?1 AND ?2 AND voided_at IS NOT NULL),
                    (SELECT COALESCE(SUM(i.line_total), 0)
                     FROM sale_items i JOIN sales s ON s.id = i.sale_id
                     WHERE s.day BETWEEN ?1 AND ?2 AND s.voided_at IS NULL
                       AND i.product_id IS NULL),
                    COALESCE(SUM(CASE WHEN pay_method = 'credit' THEN total END), 0),
                    (SELECT COALESCE(SUM(amount), 0) FROM debt_payments
                     WHERE day BETWEEN ?1 AND ?2 AND voided_at IS NULL AND method = 'cash'),
                    (SELECT COALESCE(SUM(amount), 0) FROM debt_payments
                     WHERE day BETWEEN ?1 AND ?2 AND voided_at IS NULL AND method = 'promptpay')
             FROM sales WHERE day BETWEEN ?1 AND ?2 AND voided_at IS NULL",
            params![from, to],
            |r| {
                let (sales, vat, cost): (i64, i64, i64) = (r.get(0)?, r.get(1)?, r.get(2)?);
                Ok(Report {
                    sales,
                    vat,
                    cost,
                    profit: sales - vat - cost,
                    no_cost: r.get(7)?,
                    bills: r.get(3)?,
                    cash: r.get(4)?,
                    promptpay: r.get(5)?,
                    voided: r.get(6)?,
                    credit: r.get(8)?,
                    repaid_cash: r.get(9)?,
                    repaid_promptpay: r.get(10)?,
                    days: Vec::new(),
                    top: Vec::new(),
                })
            },
        )?;

        let mut by_day: HashMap<String, DayTotal> = self
            .conn
            .prepare(
                "SELECT day, SUM(total), SUM(total - vat - cost_total), COUNT(*) FROM sales
                 WHERE day BETWEEN ?1 AND ?2 AND voided_at IS NULL GROUP BY day",
            )?
            .query_map(params![from, to], |r| {
                let day: String = r.get(0)?;
                let total = DayTotal {
                    day: day.clone(),
                    sales: r.get(1)?,
                    profit: r.get(2)?,
                    bills: r.get(3)?,
                };
                Ok((day, total))
            })?
            .collect::<rusqlite::Result<_>>()?;
        // วันที่ไม่มีบิลต้องอยู่ในกราฟด้วย
        report.days = first
            .iter_days()
            .take_while(|day| *day <= last)
            .map(|day| {
                let day = day.to_string();
                by_day.remove(&day).unwrap_or(DayTotal {
                    day,
                    sales: 0,
                    profit: 0,
                    bills: 0,
                })
            })
            .collect();

        report.top = self
            .conn
            .prepare(
                "SELECT i.product_id, COALESCE(p.name, i.name) AS name, COALESCE(p.unit, i.unit),
                        SUM(i.qty * i.pack_size), SUM(i.line_total) AS amount
                 FROM sale_items i
                 JOIN sales s ON s.id = i.sale_id
                 LEFT JOIN products p ON p.id = i.product_id
                 WHERE s.day BETWEEN ?1 AND ?2 AND s.voided_at IS NULL
                 GROUP BY i.product_id, CASE WHEN i.product_id IS NULL THEN i.name END
                 ORDER BY amount DESC, name LIMIT 10",
            )?
            .query_map(params![from, to], |r| {
                Ok(TopProduct {
                    product_id: r.get(0)?,
                    name: r.get(1)?,
                    unit: r.get(2)?,
                    qty: r.get(3)?,
                    amount: r.get(4)?,
                })
            })?
            .collect::<rusqlite::Result<_>>()?;
        Ok(report)
    }
}
