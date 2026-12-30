//! ข้อมูลตัวอย่างสำหรับลองโปรแกรม มีเฉพาะตัว debug และเติมให้เฉพาะตอนที่ยังไม่มีสินค้า

use chrono::{Days, Local, NaiveTime};
use pos_core::products::ProductInput;
use pos_core::sales::{Cart, CartItem, PayMethod};
use pos_core::settings::Settings;
use pos_core::{Result, Store};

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

pub fn fill(store: &mut Store) -> Result<()> {
    if !store.products()?.is_empty() {
        return Ok(());
    }
    let today = Local::now().date_naive();
    let at = |days_ago: u64, minute: u32| {
        let time = NaiveTime::from_hms_opt(8 + minute / 60, minute % 60, 0).unwrap_or_default();
        (today - Days::new(days_ago)).and_time(time)
    };
    store.save_settings(Settings {
        shop_name: "ร้านตัวอย่าง".into(),
        address: "99 ถนนตัวอย่าง ตำบลทดลอง".into(),
        ..Settings::default()
    })?;
    let mut products = Vec::new();
    for &(name, category, unit, barcode, cost, price, stock, low) in PRODUCTS {
        let input = ProductInput {
            barcode: Some(barcode.into()),
            name: name.into(),
            category: Some(category.into()),
            unit: unit.into(),
            cost,
            price,
            low_stock: low * 1000,
            fractional: unit == "กก.",
            pack: None,
        };
        products.push(store.create_product(input, stock * 1000, at(14, 0))?);
    }
    // ลำดับสุ่มเทียมแบบคงที่ เปิดกี่ครั้งก็ได้ข้อมูลหน้าตาเดิม
    let mut seed: u64 = 20_270_101;
    let mut next = |limit: u64| {
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (seed >> 33) % limit
    };
    for days_ago in (1..=13).rev() {
        for bill in 0..(5 + next(6) as u32) {
            let mut items: Vec<CartItem> = Vec::new();
            for _ in 0..=next(4) {
                let product = &products[next(products.len() as u64) as usize];
                if items.iter().any(|item| item.product_id == Some(product.id)) {
                    continue;
                }
                let qty = 1000 * (1 + next(3) as i64);
                items.push(CartItem {
                    product_id: Some(product.id),
                    qty,
                    ..Default::default()
                });
            }
            let cart = Cart { items, discount: 0 };
            let total = store.quote(&cart)?.total;
            let method = if next(3) == 0 {
                PayMethod::Promptpay
            } else {
                PayMethod::Cash
            };
            let received = (total + 9_999) / 10_000 * 10_000;
            store.create_sale(&cart, method, received, total, at(days_ago, 30 + bill * 55))?;
        }
    }
    Ok(())
}
