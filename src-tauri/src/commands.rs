//! ชั้นบาง ๆ ที่หน้าจอเรียกใช้ ตรรกะทั้งหมดอยู่ใน `pos-core`

use crate::{AppState, Home, demo};
use chrono::{Local, NaiveDateTime};
use pos_core::credit::{Customer, LedgerEntry};
use pos_core::products::{Product, ProductInput};
use pos_core::reports::Report;
use pos_core::sales::{Cart, PayMethod, Quote, Sale};
use pos_core::settings::Settings;
use pos_core::stock::{Movement, StockSummary};
use pos_core::vat::VAT_RATE_BP;
use pos_core::{Store, promptpay};
use serde::Serialize;
use std::path::Path;
use std::sync::{MutexGuard, PoisonError};
use tauri::State;

const DEMO_DIR: &str = "demo-shop";

type Answer<T> = Result<T, String>;

fn store<'a>(state: &'a State<AppState>) -> MutexGuard<'a, Store> {
    state.0.lock().unwrap_or_else(PoisonError::into_inner)
}

fn now() -> NaiveDateTime {
    Local::now().naive_local()
}

fn answer<T>(result: pos_core::Result<T>) -> Answer<T> {
    result.map_err(|error| error.to_string())
}

#[tauri::command]
pub fn list_products(state: State<AppState>) -> Answer<Vec<Product>> {
    answer(store(&state).products())
}

#[tauri::command]
pub fn create_product(
    state: State<AppState>,
    input: ProductInput,
    initial_stock: i64,
) -> Answer<Product> {
    answer(store(&state).create_product(input, initial_stock, now()))
}

#[tauri::command]
pub fn update_product(state: State<AppState>, id: i64, input: ProductInput) -> Answer<Product> {
    answer(store(&state).update_product(id, input))
}

#[tauri::command]
pub fn set_product_active(state: State<AppState>, id: i64, active: bool) -> Answer<Product> {
    answer(store(&state).set_product_active(id, active))
}

#[tauri::command]
pub fn receive_stock(
    state: State<AppState>,
    product_id: i64,
    qty: i64,
    unit_cost: i64,
    as_pack: bool,
    note: String,
) -> Answer<Product> {
    answer(store(&state).receive_stock(product_id, qty, unit_cost, as_pack, &note, now()))
}

#[tauri::command]
pub fn adjust_stock(
    state: State<AppState>,
    product_id: i64,
    counted: i64,
    reason: String,
) -> Answer<Product> {
    answer(store(&state).adjust_stock(product_id, counted, &reason, now()))
}

#[tauri::command]
pub fn list_movements(state: State<AppState>, product_id: Option<i64>) -> Answer<Vec<Movement>> {
    answer(store(&state).movements(product_id, 300))
}

#[tauri::command]
pub fn stock_summary(state: State<AppState>) -> Answer<StockSummary> {
    answer(store(&state).stock_summary())
}

#[tauri::command]
pub fn quote(state: State<AppState>, cart: Cart) -> Answer<Quote> {
    answer(store(&state).quote(&cart))
}

#[tauri::command]
pub fn create_sale(
    state: State<AppState>,
    cart: Cart,
    method: PayMethod,
    received: i64,
    expected_total: i64,
) -> Answer<Sale> {
    let mut store = store(&state);
    let sale = answer(store.create_sale(&cart, method, received, expected_total, now()))?;
    // เผื่อร้านที่เปิดโปรแกรมทิ้งไว้ข้ามวัน การสำรองพลาดต้องไม่ทำให้บิลที่สำเร็จแล้วดูเหมือนล้มเหลว
    if let Err(error) = store.auto_backup(now()) {
        eprintln!("auto backup failed: {error}");
    }
    Ok(sale)
}

#[tauri::command]
pub fn get_sale(state: State<AppState>, id: i64) -> Answer<Sale> {
    answer(store(&state).sale(id))
}

#[tauri::command]
pub fn list_sales(
    state: State<AppState>,
    from: String,
    to: String,
    search: String,
) -> Answer<Vec<Sale>> {
    answer(store(&state).sales(&from, &to, &search))
}

#[tauri::command]
pub fn void_sale(state: State<AppState>, id: i64, reason: String) -> Answer<Sale> {
    answer(store(&state).void_sale(id, &reason, now()))
}

#[tauri::command]
pub fn list_customers(state: State<AppState>) -> Answer<Vec<Customer>> {
    answer(store(&state).customers())
}

#[tauri::command]
pub fn create_customer(state: State<AppState>, name: String, phone: String) -> Answer<Customer> {
    answer(store(&state).create_customer(&name, &phone, now()))
}

#[tauri::command]
pub fn update_customer(
    state: State<AppState>,
    id: i64,
    name: String,
    phone: String,
) -> Answer<Customer> {
    answer(store(&state).update_customer(id, &name, &phone))
}

#[tauri::command]
pub fn remove_customer(state: State<AppState>, id: i64) -> Answer<()> {
    answer(store(&state).remove_customer(id))
}

#[tauri::command]
pub fn customer_ledger(state: State<AppState>, customer_id: i64) -> Answer<Vec<LedgerEntry>> {
    answer(store(&state).ledger(customer_id))
}

#[tauri::command]
pub fn pay_debt(
    state: State<AppState>,
    customer_id: i64,
    amount: i64,
    method: PayMethod,
) -> Answer<Customer> {
    answer(store(&state).pay_debt(customer_id, amount, method, now()))
}

#[tauri::command]
pub fn void_payment(state: State<AppState>, id: i64) -> Answer<()> {
    answer(store(&state).void_payment(id, now()))
}

#[tauri::command]
pub fn report(state: State<AppState>, from: String, to: String) -> Answer<Report> {
    answer(store(&state).report(&from, &to))
}

#[tauri::command]
pub fn promptpay_qr(id: String, amount: i64) -> Answer<String> {
    answer(promptpay::qr_svg(&id, amount))
}

#[tauri::command]
pub fn get_settings(state: State<AppState>) -> Answer<Settings> {
    answer(store(&state).settings())
}

#[tauri::command]
pub fn save_settings(state: State<AppState>, input: Settings) -> Answer<Settings> {
    answer(store(&state).save_settings(input))
}

#[derive(Serialize)]
pub struct DataInfo {
    data_dir: String,
    backup_dir: String,
    /// วันที่ของชุดสำรองอัตโนมัติล่าสุด
    last_backup: Option<String>,
    /// กำลังเปิดร้านตัวอย่างอยู่
    demo: bool,
    /// หน้าจอใช้ค่านี้คิดกำไรก่อนบันทึก จะได้ตรงกับรายงานเสมอ
    vat_rate_bp: i64,
}

#[tauri::command]
pub fn data_info(state: State<AppState>, home: State<Home>) -> DataInfo {
    let store = store(&state);
    DataInfo {
        data_dir: store.data_dir().display().to_string(),
        backup_dir: store.backup_dir().display().to_string(),
        last_backup: store.last_backup(),
        demo: store.data_dir() != home.0,
        vat_rate_bp: VAT_RATE_BP,
    }
}

#[tauri::command]
pub fn backup_to(state: State<AppState>, path: String) -> Answer<()> {
    answer(store(&state).backup_to(Path::new(&path)))
}

#[tauri::command]
pub fn restore_from(state: State<AppState>, path: String) -> Answer<String> {
    answer(store(&state).restore_from(Path::new(&path), now()))
        .map(|safety| safety.display().to_string())
}

/// เปลี่ยนไปใช้ร้านตัวอย่างที่สร้างใหม่ ข้อมูลร้านจริงอยู่ที่เดิม เปิดโปรแกรมครั้งหน้าจะเป็นร้านจริงเสมอ
#[tauri::command(async)]
pub fn start_demo(state: State<AppState>, home: State<Home>) -> Answer<()> {
    let mut store = store(&state);
    if store.data_dir() == home.0 {
        let settings = answer(store.settings())?;
        *store = answer(demo::create(&home.0.join(DEMO_DIR), &settings))?;
    }
    Ok(())
}

#[tauri::command(async)]
pub fn leave_demo(state: State<AppState>, home: State<Home>) -> Answer<()> {
    let mut store = store(&state);
    if store.data_dir() != home.0 {
        *store = answer(Store::open(&home.0))?;
        // ลบไม่ได้ก็ไม่เป็นไร ครั้งหน้าที่เปิดร้านตัวอย่างจะสร้างทับ
        let _ = std::fs::remove_dir_all(home.0.join(DEMO_DIR));
    }
    Ok(())
}
