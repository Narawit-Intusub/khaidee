use chrono::{NaiveDate, NaiveDateTime};
use pos_core::products::{Product, ProductInput};
use pos_core::sales::{Cart, CartItem, PayMethod};
use pos_core::settings::Settings;
use pos_core::vat::VatMode;
use pos_core::{Store, promptpay};
use tempfile::TempDir;

const U: i64 = 1000;

fn at(day: u32, hour: u32) -> NaiveDateTime {
    NaiveDate::from_ymd_opt(2027, 1, day)
        .unwrap()
        .and_hms_opt(hour, 0, 0)
        .unwrap()
}

fn shop() -> (TempDir, Store) {
    let dir = TempDir::new().unwrap();
    let store = Store::open(dir.path()).unwrap();
    (dir, store)
}

fn input(name: &str, cost: i64, price: i64) -> ProductInput {
    ProductInput {
        barcode: None,
        name: name.into(),
        category: None,
        unit: "ชิ้น".into(),
        cost,
        price,
        low_stock: 0,
        fractional: false,
    }
}

fn add(store: &mut Store, name: &str, cost: i64, price: i64, stock: i64) -> Product {
    store
        .create_product(input(name, cost, price), stock * U, at(1, 8))
        .unwrap()
}

fn cart(items: &[(i64, i64)]) -> Cart {
    Cart {
        items: items
            .iter()
            .map(|&(product_id, n)| CartItem {
                product_id,
                qty: n * U,
                discount: 0,
            })
            .collect(),
        discount: 0,
    }
}

fn set_vat(store: &mut Store, vat_mode: VatMode) {
    let settings = Settings {
        vat_mode,
        tax_id: "0105551234567".into(),
        ..store.settings().unwrap()
    };
    store.save_settings(settings).unwrap();
}

#[test]
fn whole_journey_sell_then_void() {
    let (_dir, mut store) = shop();
    let water = store
        .create_product(input("น้ำดื่ม", 500, 1000), 0, at(1, 8))
        .unwrap();
    store
        .receive_stock(water.id, 10 * U, 500, "", at(1, 9))
        .unwrap();

    let sale = store
        .create_sale(
            &cart(&[(water.id, 2)]),
            PayMethod::Cash,
            10_000,
            2000,
            at(1, 10),
        )
        .unwrap();
    assert_eq!((sale.total, sale.change), (2000, 8000));
    assert_eq!(sale.receipt_no, "270101-0001");
    assert_eq!(store.product(water.id).unwrap().stock, 8 * U);

    let report = store.report("2027-01-01", "2027-01-01").unwrap();
    assert_eq!(
        (report.sales, report.cost, report.profit, report.bills),
        (2000, 1000, 1000, 1)
    );

    let voided = store.void_sale(sale.id, "กดผิด", at(1, 11)).unwrap();
    assert_eq!(voided.void_reason.as_deref(), Some("กดผิด"));
    assert_eq!(voided.items.len(), 1);
    let after = store.product(water.id).unwrap();
    assert_eq!((after.stock, after.cost), (10 * U, 500));
    let report = store.report("2027-01-01", "2027-01-01").unwrap();
    assert_eq!((report.sales, report.bills, report.voided), (0, 0, 1));
    assert!(store.void_sale(sale.id, "ซ้ำ", at(1, 12)).is_err());
    assert_eq!(store.product(water.id).unwrap().stock, 10 * U);

    let kinds: Vec<_> = store
        .movements(Some(water.id), 10)
        .unwrap()
        .into_iter()
        .map(|m| (m.kind, m.balance))
        .collect();
    let expected = [("void", 10 * U), ("sale", 8 * U), ("receive", 10 * U)];
    assert_eq!(kinds, expected.map(|(k, b)| (k.to_string(), b)));
}

#[test]
fn receipt_numbers_run_per_day_and_keep_voided_ones() {
    let (_dir, mut store) = shop();
    let p = add(&mut store, "ขนม", 100, 200, 100);
    let mut sell = |day, hour| {
        store
            .create_sale(
                &cart(&[(p.id, 1)]),
                PayMethod::Cash,
                200,
                200,
                at(day, hour),
            )
            .unwrap()
    };
    let first = sell(1, 9);
    assert_eq!(sell(1, 10).receipt_no, "270101-0002");
    assert_eq!(sell(2, 9).receipt_no, "270102-0001");
    store.void_sale(first.id, "ทดสอบ", at(1, 11)).unwrap();
    let next = store
        .create_sale(&cart(&[(p.id, 1)]), PayMethod::Cash, 200, 200, at(1, 12))
        .unwrap();
    assert_eq!(next.receipt_no, "270101-0003");
    assert_eq!(
        store.sales("2027-01-01", "2027-01-01", "").unwrap().len(),
        3
    );
    assert_eq!(
        store
            .sales("2027-01-01", "2027-01-02", "0102-")
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn average_cost_is_weighted() {
    let (_dir, mut store) = shop();
    let p = add(&mut store, "สบู่", 1000, 2000, 10);
    let p = store
        .receive_stock(p.id, 30 * U, 1400, "", at(2, 9))
        .unwrap();
    assert_eq!((p.stock, p.cost), (40 * U, 1300));
    // ของติดลบแล้วรับเข้า ใช้ทุนล็อตใหม่
    let q = add(&mut store, "แชมพู", 1000, 2000, 1);
    store
        .create_sale(&cart(&[(q.id, 3)]), PayMethod::Cash, 6000, 6000, at(2, 10))
        .unwrap();
    let q = store
        .receive_stock(q.id, 5 * U, 1500, "", at(2, 11))
        .unwrap();
    assert_eq!((q.stock, q.cost), (3 * U, 1500));
}

#[test]
fn discounts_and_vat() {
    let (_dir, mut store) = shop();
    let p = add(&mut store, "กาแฟ", 3000, 5000, 100);
    let mut c = cart(&[(p.id, 3)]);
    c.items[0].discount = 1000;
    c.discount = 500;
    let q = store.quote(&c).unwrap();
    assert_eq!((q.subtotal, q.vat, q.total), (14_000, 0, 13_500));

    set_vat(&mut store, VatMode::Included);
    let q = store.quote(&c).unwrap();
    assert_eq!((q.vat, q.total), (883, 13_500));

    set_vat(&mut store, VatMode::Excluded);
    let q = store.quote(&c).unwrap();
    assert_eq!((q.vat, q.total), (945, 14_445));
    store
        .create_sale(&c, PayMethod::Promptpay, 0, 14_445, at(1, 9))
        .unwrap();
    let r = store.report("2027-01-01", "2027-01-01").unwrap();
    // กำไร = 135.00 - ทุน 90.00 ไม่นับ VAT
    assert_eq!(
        (r.sales, r.vat, r.profit, r.promptpay, r.cash),
        (14_445, 945, 4500, 14_445, 0)
    );

    c.items[0].discount = 15_001;
    assert!(store.quote(&c).is_err());
    c.items[0].discount = 0;
    c.discount = 15_001;
    assert!(store.quote(&c).is_err());
    c.discount = -1;
    assert!(store.quote(&c).is_err());
}

#[test]
fn old_bills_keep_their_prices() {
    let (_dir, mut store) = shop();
    let p = add(&mut store, "นม", 800, 1200, 10);
    let sale = store
        .create_sale(&cart(&[(p.id, 1)]), PayMethod::Cash, 1200, 1200, at(1, 9))
        .unwrap();
    store
        .update_product(p.id, input("นมสด", 900, 1500))
        .unwrap();
    let old = store.sale(sale.id).unwrap();
    assert_eq!(
        (old.items[0].name.as_str(), old.items[0].price),
        ("นม", 1200)
    );
    assert_eq!(
        store.report("2027-01-01", "2027-01-01").unwrap().profit,
        400
    );
    // จอยังแสดงราคาเก่าอยู่ ต้องไม่บันทึกยอดที่คนขายไม่เห็น
    assert!(
        store
            .create_sale(&cart(&[(p.id, 1)]), PayMethod::Cash, 5000, 1200, at(1, 10))
            .is_err()
    );
}

#[test]
fn failed_sale_leaves_nothing_behind() {
    let (dir, mut store) = shop();
    let a = add(&mut store, "ก", 100, 200, 5);
    let b = add(&mut store, "ข", 100, 200, 5);
    let before = store.movements(None, 100).unwrap().len();
    // จำลองความผิดพลาดหลังตัดสต็อกรายการแรกไปแล้ว
    let other = rusqlite::Connection::open(dir.path().join("khaidee.db")).unwrap();
    other
        .execute_batch(&format!(
            "CREATE TRIGGER boom BEFORE INSERT ON stock_movements WHEN NEW.product_id = {}
             BEGIN SELECT RAISE(ABORT, 'boom'); END;",
            b.id
        ))
        .unwrap();
    let both = cart(&[(a.id, 1), (b.id, 1)]);
    assert!(
        store
            .create_sale(&both, PayMethod::Cash, 400, 400, at(1, 9))
            .is_err()
    );
    assert_eq!(store.product(a.id).unwrap().stock, 5 * U);
    assert_eq!(store.movements(None, 100).unwrap().len(), before);
    assert!(
        store
            .sales("2027-01-01", "2027-01-01", "")
            .unwrap()
            .is_empty()
    );
    other.execute_batch("DROP TRIGGER boom").unwrap();
    let sale = store
        .create_sale(&both, PayMethod::Cash, 400, 400, at(1, 9))
        .unwrap();
    assert_eq!(sale.receipt_no, "270101-0001");
}

#[test]
fn rejects_bad_sales() {
    let (_dir, mut store) = shop();
    let p = add(&mut store, "ปากกา", 500, 1000, 1);
    let mut sell = |c: &Cart, received, total| {
        store
            .create_sale(c, PayMethod::Cash, received, total, at(1, 9))
            .is_err()
    };
    assert!(sell(&cart(&[]), 0, 0));
    assert!(sell(&cart(&[(p.id, 1)]), 999, 1000));
    assert!(sell(&cart(&[(p.id, 0)]), 0, 0));
    assert!(sell(&cart(&[(p.id, -1)]), 0, -1000));
    assert!(sell(&cart(&[(999, 1)]), 1000, 1000));
    let mut half = cart(&[(p.id, 1)]);
    half.items[0].qty = 500;
    assert!(sell(&half, 500, 500));
    store.set_product_active(p.id, false).unwrap();
    assert!(store.quote(&cart(&[(p.id, 1)])).is_err());
}

#[test]
fn selling_more_than_stock_warns_but_works() {
    let (_dir, mut store) = shop();
    let p = add(&mut store, "ไข่", 300, 400, 1);
    assert!(!store.quote(&cart(&[(p.id, 1)])).unwrap().lines[0].short);
    assert!(store.quote(&cart(&[(p.id, 2)])).unwrap().lines[0].short);
    store
        .create_sale(&cart(&[(p.id, 2)]), PayMethod::Cash, 800, 800, at(1, 9))
        .unwrap();
    assert_eq!(store.product(p.id).unwrap().stock, -U);
}

#[test]
fn weighed_goods() {
    let (_dir, mut store) = shop();
    let pork = ProductInput {
        fractional: true,
        unit: "กก.".into(),
        ..input("หมู", 12_000, 16_500)
    };
    let pork = store.create_product(pork, 2500, at(1, 8)).unwrap();
    let c = Cart {
        items: vec![CartItem {
            product_id: pork.id,
            qty: 755,
            discount: 0,
        }],
        discount: 0,
    };
    let sale = store
        .create_sale(&c, PayMethod::Cash, 20_000, 12_458, at(1, 9))
        .unwrap();
    assert_eq!(sale.change, 7542);
    assert_eq!(store.product(pork.id).unwrap().stock, 1745);
}

#[test]
fn adjusting_and_barcodes() {
    let (_dir, mut store) = shop();
    let p = add(&mut store, "ถุง", 100, 200, 5);
    assert!(store.adjust_stock(p.id, 3 * U, " ", at(1, 9)).is_err());
    assert!(store.adjust_stock(p.id, 5 * U, "นับ", at(1, 9)).is_err());
    assert_eq!(
        store
            .adjust_stock(p.id, 3 * U, "ของเสีย", at(1, 9))
            .unwrap()
            .stock,
        3 * U
    );

    let coded = |name: &str| ProductInput {
        barcode: Some(" 885001 ".into()),
        ..input(name, 1, 2)
    };
    let first = store.create_product(coded("เอ"), 0, at(1, 9)).unwrap();
    assert_eq!(first.barcode.as_deref(), Some("885001"));
    let error = store
        .create_product(coded("บี"), 0, at(1, 9))
        .unwrap_err()
        .to_string();
    assert!(error.contains("เอ"), "{error}");
    assert!(store.update_product(first.id, coded("เอ2")).is_ok());
}

#[test]
fn settings_are_validated() {
    let (_dir, mut store) = shop();
    let base = store.settings().unwrap();
    assert_eq!(base, Settings::default());
    let vat = Settings {
        vat_mode: VatMode::Included,
        ..base.clone()
    };
    assert!(store.save_settings(vat.clone()).is_err());
    let ok = Settings {
        tax_id: "0-1055-51234-56-7".into(),
        promptpay_id: "081-234-5678".into(),
        ..vat
    };
    let saved = store.save_settings(ok).unwrap();
    assert_eq!(
        (saved.tax_id.as_str(), saved.promptpay_id.as_str()),
        ("0105551234567", "0812345678")
    );
    assert_eq!(store.settings().unwrap(), saved);
    assert!(
        store
            .save_settings(Settings {
                promptpay_id: "123".into(),
                ..base
            })
            .is_err()
    );
}

#[test]
fn report_fills_empty_days_and_ranks_products() {
    let (_dir, mut store) = shop();
    let a = add(&mut store, "ถูก", 100, 200, 100);
    let b = add(&mut store, "แพง", 5000, 9000, 100);
    store
        .create_sale(
            &cart(&[(a.id, 5), (b.id, 1)]),
            PayMethod::Cash,
            10_000,
            10_000,
            at(1, 9),
        )
        .unwrap();
    store
        .create_sale(&cart(&[(a.id, 1)]), PayMethod::Cash, 200, 200, at(3, 23))
        .unwrap();
    let r = store.report("2027-01-01", "2027-01-04").unwrap();
    let days: Vec<_> = r.days.iter().map(|d| d.sales).collect();
    assert_eq!(days, [10_000, 0, 200, 0]);
    let top: Vec<_> = r.top.iter().map(|t| (t.name.as_str(), t.qty)).collect();
    assert_eq!(top, [("แพง", U), ("ถูก", 6 * U)]);
    assert!(store.report("2027-01-02", "2027-01-01").is_err());
}

#[test]
fn backup_and_restore() {
    let (dir, mut store) = shop();
    let p = add(&mut store, "เดิม", 100, 200, 5);
    let file = dir.path().join("usb").join("สำรอง.db");
    store.backup_to(&file).unwrap();
    assert_eq!(
        std::fs::read_dir(file.parent().unwrap()).unwrap().count(),
        1
    );

    store
        .create_sale(&cart(&[(p.id, 2)]), PayMethod::Cash, 400, 400, at(1, 9))
        .unwrap();
    let safety = store.restore_from(&file, at(1, 10)).unwrap();
    assert_eq!(store.product(p.id).unwrap().stock, 5 * U);
    assert!(
        store
            .sales("2027-01-01", "2027-01-01", "")
            .unwrap()
            .is_empty()
    );

    // ย้อนกลับได้จากไฟล์ที่เก็บไว้ก่อนกู้คืน
    store.restore_from(&safety, at(1, 11)).unwrap();
    assert_eq!(store.product(p.id).unwrap().stock, 3 * U);
    drop(store);
    assert_eq!(
        Store::open(dir.path())
            .unwrap()
            .product(p.id)
            .unwrap()
            .stock,
        3 * U
    );
}

#[test]
fn restore_refuses_foreign_files() {
    let (dir, mut store) = shop();
    let p = add(&mut store, "อยู่", 100, 200, 5);
    let text = dir.path().join("note.db");
    std::fs::write(&text, "ไม่ใช่ฐานข้อมูล").unwrap();
    let foreign = dir.path().join("foreign.db");
    rusqlite::Connection::open(&foreign)
        .unwrap()
        .execute_batch("CREATE TABLE t (x)")
        .unwrap();
    for bad in [text, foreign, dir.path().join("missing.db")] {
        assert!(store.restore_from(&bad, at(1, 9)).is_err(), "{bad:?}");
    }
    assert_eq!(store.product(p.id).unwrap().stock, 5 * U);
}

#[test]
fn daily_backup_keeps_fourteen() {
    let (_dir, store) = shop();
    for day in 1..=20 {
        assert!(store.auto_backup(at(day, 9)).unwrap());
        assert!(!store.auto_backup(at(day, 18)).unwrap());
    }
    let mut names: Vec<_> = std::fs::read_dir(store.backup_dir())
        .unwrap()
        .map(|f| f.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    assert_eq!(names.len(), 14);
    assert_eq!(names[0], "khaidee-2027-01-07.db");
}

#[test]
fn promptpay_matches_reference_library() {
    let vectors = include_str!("promptpay_vectors.txt");
    let mut count = 0;
    for line in vectors.lines() {
        let parts: Vec<_> = line.split('\t').collect();
        assert_eq!(
            promptpay::payload(parts[0], parts[1].parse().unwrap()).unwrap(),
            parts[2]
        );
        count += 1;
    }
    assert_eq!(count, 6);
}
