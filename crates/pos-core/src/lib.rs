//! ตรรกะทั้งหมดของโปรแกรมขายดี ไม่ผูกกับหน้าจอ
//!
//! หน่วยที่ใช้ทั้งระบบ: เงินเป็นสตางค์ (`i64`) และจำนวนสินค้าเป็น 1/1000 หน่วย (`i64`)

pub mod backup;
pub mod credit;
pub mod db;
pub mod error;
pub mod money;
pub mod products;
pub mod promptpay;
pub mod reports;
pub mod sales;
pub mod settings;
pub mod stock;
pub mod vat;

pub use db::Store;
pub use error::{Error, Result};
