//! ร้านตัวอย่างสำหรับลองโปรแกรม อยู่คนละโฟลเดอร์กับข้อมูลร้านจริง และสร้างใหม่ทุกครั้งที่เปิด

use chrono::{Datelike, Days, Local, Months, NaiveDate, NaiveDateTime, NaiveTime};
use pos_core::products::{Pack, Product, ProductInput};
use pos_core::sales::{Cart, CartItem, PayMethod};
use pos_core::settings::Settings;
use pos_core::{Result, Store};
use std::collections::HashMap;
use std::path::Path;

type Row = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    i64,
    i64,
    i64,
    i64,
);

// ชื่อ, หมวด, หน่วย, บาร์โค้ด, ทุน, ราคา, สต็อก (หน่วยเต็ม), จุดเตือน
const PRODUCTS: &[Row] = &[
    (
        "น้ำดื่ม 600 มล.",
        "เครื่องดื่ม",
        "ขวด",
        "2000000000011",
        450,
        700,
        240,
        48,
    ),
    (
        "ชาเขียวน้ำผึ้งมะนาว 500 มล.",
        "เครื่องดื่ม",
        "ขวด",
        "2000000000028",
        1450,
        2000,
        96,
        24,
    ),
    (
        "กาแฟกระป๋อง 180 มล.",
        "เครื่องดื่ม",
        "กระป๋อง",
        "2000000000035",
        1100,
        1500,
        120,
        24,
    ),
    (
        "นมสดพาสเจอร์ไรส์ 830 มล.",
        "เครื่องดื่ม",
        "ขวด",
        "2000000000042",
        4100,
        5000,
        60,
        12,
    ),
    (
        "น้ำแข็งหลอด 1.5 กก.",
        "เครื่องดื่ม",
        "ถุง",
        "2000000000059",
        700,
        1200,
        80,
        10,
    ),
    (
        "มันฝรั่งทอด รสดั้งเดิม 48 ก.",
        "ขนม",
        "ซอง",
        "2000000000066",
        1500,
        2000,
        90,
        20,
    ),
    (
        "ข้าวเกรียบกุ้ง 24 ก.",
        "ขนม",
        "ซอง",
        "2000000000073",
        380,
        500,
        150,
        30,
    ),
    (
        "เวเฟอร์ช็อกโกแลต",
        "ขนม",
        "ซอง",
        "2000000000080",
        360,
        500,
        140,
        30,
    ),
    (
        "ถั่วลิสงอบเกลือ 160 ก.",
        "ขนม",
        "ซอง",
        "2000000000097",
        2300,
        3000,
        40,
        10,
    ),
    (
        "บะหมี่กึ่งสำเร็จรูป ต้มยำกุ้ง",
        "ของแห้ง",
        "ซอง",
        "2000000000103",
        570,
        700,
        300,
        60,
    ),
    (
        "ปลากระป๋องซอสมะเขือเทศ",
        "ของแห้ง",
        "กระป๋อง",
        "2000000000110",
        1650,
        2100,
        110,
        20,
    ),
    (
        "น้ำปลาแท้ 700 มล.",
        "ของแห้ง",
        "ขวด",
        "2000000000127",
        2600,
        3300,
        50,
        10,
    ),
    (
        "น้ำมันปาล์ม 1 ลิตร",
        "ของแห้ง",
        "ขวด",
        "2000000000134",
        4500,
        5200,
        60,
        12,
    ),
    ("ข้าวหอมมะลิ", "ของชั่ง", "กก.", "", 3200, 4000, 180, 25),
    ("น้ำตาลทราย", "ของชั่ง", "กก.", "", 2200, 2700, 90, 15),
    ("กระเทียมไทย", "ของชั่ง", "กก.", "", 9000, 12000, 25, 5),
    (
        "สบู่ก้อน 75 ก.",
        "ของใช้",
        "ก้อน",
        "2000000000141",
        1100,
        1500,
        70,
        12,
    ),
    (
        "ผงซักฟอก 800 ก.",
        "ของใช้",
        "ถุง",
        "2000000000158",
        5200,
        6500,
        36,
        6,
    ),
    (
        "กระดาษทิชชู่ 6 ม้วน",
        "ของใช้",
        "แพ็ก",
        "2000000000165",
        4800,
        5900,
        40,
        8,
    ),
    (
        "ถ่านไฟฉาย AA แพ็ก 4",
        "ของใช้",
        "แพ็ก",
        "2000000000172",
        3900,
        5500,
        30,
        6,
    ),
];

/// ชื่อสินค้า, หน่วยใหญ่, จำนวนต่อหน่วย, ราคา, บาร์โค้ด
const PACKS: &[(&str, &str, i64, i64, &str)] = &[
    ("น้ำดื่ม 600 มล.", "แพ็ก", 12, 7500, "2000000000516"),
    ("บะหมี่กึ่งสำเร็จรูป ต้มยำกุ้ง", "กล่อง", 30, 19500, "2000000000523"),
];

const CUSTOMERS: &[&str] = &["ป้าศรี (ตัวอย่าง)", "ช่างเอก (ตัวอย่าง)", "น้องฝน (ตัวอย่าง)"];

fn at(day: NaiveDate, minute: u32) -> NaiveDateTime {
    day.and_time(NaiveTime::from_hms_opt(8 + minute / 60, minute % 60, 0).unwrap_or_default())
}

fn input(row: &Row) -> ProductInput {
    let &(name, category, unit, barcode, cost, price, _, low) = row;
    ProductInput {
        barcode: Some(barcode.into()),
        name: name.into(),
        category: Some(category.into()),
        unit: unit.into(),
        cost,
        price,
        low_stock: low * 1000,
        fractional: unit == "กก.",
        pack: PACKS
            .iter()
            .find(|pack| pack.0 == name)
            .map(|&(_, unit, size, price, barcode)| Pack {
                unit: unit.into(),
                size,
                price: Some(price),
                barcode: Some(barcode.into()),
            }),
    }
}

/// สร้างร้านตัวอย่างใหม่ทั้งหมดใน `dir` บิลเริ่มตั้งแต่ต้นเดือนที่แล้วถึงเมื่อวาน
/// `real` คือการตั้งค่าของร้านจริง เอามาแค่สีหน้าจอกับขนาดกระดาษ
pub fn create(dir: &Path, real: &Settings) -> Result<Store> {
    if dir.exists() {
        std::fs::remove_dir_all(dir)?;
    }
    let mut store = Store::open(dir)?;
    store.save_settings(Settings {
        shop_name: "ร้านตัวอย่าง".into(),
        address: "99 ถนนตัวอย่าง ตำบลทดลอง".into(),
        theme: real.theme.clone(),
        paper_mm: real.paper_mm,
        ..Settings::default()
    })?;

    let today = Local::now().date_naive();
    let yesterday = today - Days::new(1);
    let first = (today - Months::new(1)).with_day(1).unwrap_or(yesterday);
    let mut full = HashMap::new();
    for row in PRODUCTS {
        let product = store.create_product(input(row), row.6 * 1000, at(first, 0))?;
        full.insert(product.id, row.6 * 1000);
    }
    let mut customers = Vec::new();
    for name in CUSTOMERS {
        customers.push(store.create_customer(name, "", at(first, 0))?.id);
    }

    // ลำดับสุ่มเทียมแบบคงที่ เปิดกี่ครั้งก็ได้ข้อมูลหน้าตาเดิม
    let mut seed: u64 = 20_270_101;
    let mut next = |limit: u64| {
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (seed >> 33) % limit
    };
    let mut last_bill = None;
    for day in first.iter_days().take_while(|day| *day <= yesterday) {
        let products = store.products()?;
        for product in &products {
            let refill = full[&product.id];
            if product.stock < refill / 3 {
                store.receive_stock(product.id, refill, product.cost, false, "", at(day, 5))?;
            }
        }
        for bill in 0..(4 + next(5) as u32) {
            let cart = random_cart(&products, &mut next);
            let total = store.quote(&cart)?.total;
            let method = match next(12) {
                0 => PayMethod::Credit(customers[next(customers.len() as u64) as usize]),
                1..=4 => PayMethod::Promptpay,
                _ => PayMethod::Cash,
            };
            let received = match method {
                PayMethod::Cash => (total + 9_999) / 10_000 * 10_000,
                PayMethod::Promptpay => total,
                PayMethod::Credit(_) => 0,
            };
            let time = at(day, 30 + bill * 70);
            last_bill = Some(store.create_sale(&cart, method, received, total, time)?.id);
        }
    }

    // ให้มีครบทุกแบบ: จ่ายหนี้หมดแล้ว จ่ายบางส่วน ยังไม่จ่าย บิลที่ยกเลิก และของใกล้หมด
    let evening = at(yesterday, 660);
    for customer in store.customers()? {
        let amount = match customers.iter().position(|id| *id == customer.id) {
            Some(0) => customer.balance,
            Some(1) => customer.balance / 2,
            _ => 0,
        };
        if amount > 0 {
            store.pay_debt(customer.id, amount, PayMethod::Cash, evening)?;
        }
    }
    if let Some(id) = last_bill {
        store.void_sale(id, "ตัวอย่างบิลที่ยกเลิก", evening)?;
    }
    for product in store.products()? {
        let left = match product.name.as_str() {
            "กระเทียมไทย" => 1000,
            "ถ่านไฟฉาย AA แพ็ก 4" => 0,
            _ => continue,
        };
        store.adjust_stock(product.id, left, "นับสต็อก", evening)?;
    }
    Ok(store)
}

fn random_cart(products: &[Product], next: &mut impl FnMut(u64) -> u64) -> Cart {
    let mut items: Vec<CartItem> = Vec::new();
    for _ in 0..=next(4) {
        let product = &products[next(products.len() as u64) as usize];
        if items.iter().any(|item| item.product_id == Some(product.id)) {
            continue;
        }
        let pack = product.pack.is_some() && next(3) == 0;
        items.push(CartItem {
            product_id: Some(product.id),
            pack,
            qty: if pack {
                1000
            } else {
                1000 * (1 + next(3) as i64)
            },
            ..Default::default()
        });
    }
    if next(8) == 0 {
        items.push(CartItem {
            name: "น้ำแข็ง".into(),
            price: 500 * (1 + next(2) as i64),
            qty: 1000,
            ..Default::default()
        });
    }
    Cart { items, discount: 0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_shop_has_every_kind_of_data() {
        let dir = std::env::temp_dir().join(format!("khaidee-demo-{}", std::process::id()));
        // สร้างซ้ำทับของเดิมได้
        for _ in 0..2 {
            let store = create(&dir, &Settings::default()).unwrap();
            let products = store.products().unwrap();
            assert_eq!(products.len(), PRODUCTS.len());
            assert_eq!(products.iter().filter(|p| p.pack.is_some()).count(), 2);
            assert!(products.iter().all(|p| p.stock >= 0));

            let today = Local::now().date_naive();
            let first = (today - Months::new(1)).with_day(1).unwrap();
            let report = store
                .report(&first.to_string(), &today.to_string())
                .unwrap();
            assert!(report.bills > 100 && report.voided == 1);
            assert!(report.profit > 0 && report.no_cost > 0);
            assert!(report.credit > 0 && report.repaid_cash > 0 && report.promptpay > 0);
            let customers = store.customers().unwrap();
            assert_eq!(customers.iter().filter(|c| c.balance > 0).count(), 2);
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
