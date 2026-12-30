use chrono::{NaiveDate, NaiveDateTime};
use pos_core::credit::EntryKind;
use pos_core::products::{Pack, Product, ProductInput};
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
        pack: None,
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
                product_id: Some(product_id),
                qty: n * U,
                ..Default::default()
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
        .receive_stock(water.id, 10 * U, 500, false, "", at(1, 9))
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
        .receive_stock(p.id, 30 * U, 1400, false, "", at(2, 9))
        .unwrap();
    assert_eq!((p.stock, p.cost), (40 * U, 1300));
    // ของติดลบแล้วรับเข้า ใช้ทุนล็อตใหม่
    let q = add(&mut store, "แชมพู", 1000, 2000, 1);
    store
        .create_sale(&cart(&[(q.id, 3)]), PayMethod::Cash, 6000, 6000, at(2, 10))
        .unwrap();
    let q = store
        .receive_stock(q.id, 5 * U, 1500, false, "", at(2, 11))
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
            product_id: Some(pork.id),
            qty: 755,
            ..Default::default()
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

fn open_item(name: &str, price: i64, n: i64) -> CartItem {
    CartItem {
        name: name.into(),
        price,
        qty: n * U,
        ..Default::default()
    }
}

#[test]
fn open_price_items_sell_without_touching_stock() {
    let (_dir, mut store) = shop();
    let water = add(&mut store, "น้ำดื่ม", 500, 1000, 10);
    let mut mixed = cart(&[(water.id, 1)]);
    mixed.items.push(open_item("", 500, 3));
    mixed.items.push(open_item(" น้ำแข็ง ", 1000, 1));

    let quote = store.quote(&mixed).unwrap();
    assert_eq!(quote.total, 1000 + 1500 + 1000);
    assert!(quote.lines.iter().all(|l| !l.short));
    let sale = store
        .create_sale(&mixed, PayMethod::Cash, 5000, 3500, at(1, 9))
        .unwrap();
    let names: Vec<_> = sale.items.iter().map(|i| i.name.as_str()).collect();
    assert_eq!(names, ["น้ำดื่ม", "สินค้าทั่วไป", "น้ำแข็ง"]);
    assert_eq!(sale.items[1].product_id, None);
    assert_eq!(store.movements(None, 10).unwrap().len(), 2);

    let report = store.report("2027-01-01", "2027-01-01").unwrap();
    assert_eq!(
        (report.sales, report.cost, report.no_cost),
        (3500, 500, 2500)
    );
    let top: Vec<_> = report
        .top
        .iter()
        .map(|t| (t.name.as_str(), t.amount))
        .collect();
    assert_eq!(top.len(), 3);
    assert_eq!(top[0], ("สินค้าทั่วไป", 1500));

    store.void_sale(sale.id, "คืนของ", at(1, 10)).unwrap();
    assert_eq!(store.product(water.id).unwrap().stock, 10 * U);
    let report = store.report("2027-01-01", "2027-01-01").unwrap();
    assert_eq!((report.sales, report.no_cost), (0, 0));
}

#[test]
fn open_price_items_need_a_sane_price_and_quantity() {
    let (_dir, store) = shop();
    let quote = |item| {
        store.quote(&Cart {
            items: vec![item],
            discount: 0,
        })
    };
    assert!(quote(open_item("", 0, 1)).is_err());
    assert!(quote(open_item("", -500, 1)).is_err());
    assert!(quote(open_item("", 500, 0)).is_err());
    let mut half = open_item("", 500, 1);
    half.qty = 500;
    assert!(quote(half).is_err());
    // ราคาที่แนบมากับสินค้าที่ลงทะเบียนต้องไม่มีผล
    let (_dir, mut store) = shop();
    let water = add(&mut store, "น้ำดื่ม", 500, 1000, 10);
    let mut cheat = cart(&[(water.id, 1)]);
    cheat.items[0].price = 1;
    assert_eq!(store.quote(&cheat).unwrap().total, 1000);
}

#[test]
fn data_from_the_first_version_is_upgraded_intact() {
    let dir = TempDir::new().unwrap();
    let old = rusqlite::Connection::open(dir.path().join("khaidee.db")).unwrap();
    old.execute_batch(include_str!("../migrations/001_init.sql"))
        .unwrap();
    old.execute_batch(
        "INSERT INTO products (id, name, unit, cost, price, stock, created_at)
             VALUES (7, 'น้ำดื่ม', 'ขวด', 500, 1000, 8000, '2027-01-01 08:00:00');
         INSERT INTO sales VALUES (3, '2027-01-01', 1, '270101-0001', '2027-01-01 09:00:00',
             2000, 0, 'none', 0, 0, 2000, 1000, 'cash', 2000, 0, NULL, NULL);
         INSERT INTO sale_items VALUES (5, 3, 7, 'น้ำดื่ม', 'ขวด', 2000, 1000, 500, 0, 2000);
         PRAGMA application_id = 1262768177; PRAGMA user_version = 1;",
    )
    .unwrap();
    drop(old);

    let mut store = Store::open(dir.path()).unwrap();
    let sale = store.sale(3).unwrap();
    assert_eq!(sale.items.len(), 1);
    assert_eq!(
        (sale.items[0].product_id, sale.items[0].line_total),
        (Some(7), 2000)
    );
    store.void_sale(3, "ทดสอบ", at(1, 10)).unwrap();
    assert_eq!(store.product(7).unwrap().stock, 10 * U);
    let next = Cart {
        items: vec![open_item("น้ำแข็ง", 500, 1)],
        discount: 0,
    };
    store
        .create_sale(&next, PayMethod::Cash, 500, 500, at(1, 11))
        .unwrap();
}

#[test]
fn credit_bills_are_owed_until_paid_oldest_first() {
    let (_dir, mut store) = shop();
    let p = add(&mut store, "ข้าวสาร", 6000, 10_000, 20);
    let chai = store.create_customer(" ลุงชัย ", "081", at(1, 8)).unwrap();
    assert_eq!((chai.name.as_str(), chai.balance), ("ลุงชัย", 0));
    assert!(store.create_customer("ลุงชัย", "", at(1, 8)).is_err());

    let owe = PayMethod::Credit(chai.id);
    let first = store
        .create_sale(&cart(&[(p.id, 1)]), owe, 0, 10_000, at(1, 9))
        .unwrap();
    assert_eq!((first.received, first.change), (0, 0));
    assert_eq!(first.customer_name.as_deref(), Some("ลุงชัย"));
    store
        .create_sale(&cart(&[(p.id, 2)]), owe, 0, 20_000, at(2, 9))
        .unwrap();
    assert_eq!(store.product(p.id).unwrap().stock, 17 * U);
    assert_eq!(store.customers().unwrap()[0].balance, 30_000);

    assert!(
        store
            .pay_debt(chai.id, 30_001, PayMethod::Cash, at(3, 9))
            .is_err()
    );
    assert!(
        store
            .pay_debt(chai.id, 0, PayMethod::Cash, at(3, 9))
            .is_err()
    );
    assert!(store.pay_debt(chai.id, 100, owe, at(3, 9)).is_err());
    let after = store
        .pay_debt(chai.id, 12_000, PayMethod::Cash, at(3, 9))
        .unwrap();
    assert_eq!(after.balance, 18_000);
    let ledger = store.ledger(chai.id).unwrap();
    let view: Vec<_> = ledger.iter().map(|e| (e.kind, e.amount, e.due)).collect();
    assert_eq!(
        view,
        [
            (EntryKind::Payment, 12_000, 0),
            (EntryKind::Sale, 20_000, 18_000),
            (EntryKind::Sale, 10_000, 0)
        ]
    );
    assert!(store.remove_customer(chai.id).is_err());

    // เงินที่มาจ่ายหนี้ไม่ใช่ยอดขายใหม่
    let sold = store.report("2027-01-01", "2027-01-02").unwrap();
    assert_eq!((sold.sales, sold.credit, sold.cash), (30_000, 30_000, 0));
    let paid = store.report("2027-01-03", "2027-01-03").unwrap();
    assert_eq!((paid.sales, paid.repaid_cash), (0, 12_000));

    store.void_payment(ledger[0].id, at(3, 10)).unwrap();
    assert!(store.void_payment(ledger[0].id, at(3, 10)).is_err());
    assert_eq!(store.customers().unwrap()[0].balance, 30_000);
    store
        .pay_debt(chai.id, 30_000, PayMethod::Promptpay, at(3, 11))
        .unwrap();
    store.remove_customer(chai.id).unwrap();
    assert!(store.customers().unwrap().is_empty());
    assert!(
        store
            .create_sale(&cart(&[(p.id, 1)]), owe, 0, 10_000, at(3, 12))
            .is_err()
    );

    // ยกเลิกบิลที่จ่ายแล้ว ร้านค้างลูกค้า ต้องกลับมาเห็นในรายชื่อ
    store.void_sale(first.id, "คืนของ", at(3, 13)).unwrap();
    assert_eq!(store.customers().unwrap()[0].balance, -10_000);
    assert_eq!(store.product(p.id).unwrap().stock, 18 * U);
}

#[test]
fn credit_needs_a_real_customer() {
    let (_dir, mut store) = shop();
    let p = add(&mut store, "ขนม", 100, 500, 5);
    let sale = store.create_sale(&cart(&[(p.id, 1)]), PayMethod::Credit(99), 0, 500, at(1, 9));
    assert!(sale.is_err());
    assert_eq!(store.product(p.id).unwrap().stock, 5 * U);
    assert!(store.create_customer("  ", "", at(1, 9)).is_err());
}

fn boxed(size: i64, price: Option<i64>, barcode: Option<&str>) -> Option<Pack> {
    Some(Pack {
        unit: "กล่อง".into(),
        size,
        price,
        barcode: barcode.map(Into::into),
    })
}

#[test]
fn boxes_and_pieces_share_one_stock() {
    let (_dir, mut store) = shop();
    let water = ProductInput {
        pack: boxed(12, Some(7_500), Some("BOX1")),
        barcode: Some("ONE1".into()),
        ..input("น้ำดื่ม", 0, 700)
    };
    let water = store.create_product(water, 0, at(1, 8)).unwrap();
    // 2 กล่อง กล่องละ 60 บาท = 24 ชิ้น ชิ้นละ 5 บาท
    let water = store
        .receive_stock(water.id, 2 * U, 6_000, true, "ร้านส่ง", at(1, 9))
        .unwrap();
    assert_eq!((water.stock, water.cost), (24 * U, 500));
    let history = store.movements(Some(water.id), 1).unwrap();
    assert_eq!(
        (history[0].qty, history[0].note.as_str()),
        (24 * U, "2 กล่อง ร้านส่ง")
    );

    let line = |pack, n: i64| CartItem {
        product_id: Some(water.id),
        pack,
        qty: n * U,
        ..Default::default()
    };
    let both = Cart {
        items: vec![line(true, 1), line(false, 3)],
        discount: 0,
    };
    let sale = store
        .create_sale(&both, PayMethod::Cash, 10_000, 9_600, at(1, 10))
        .unwrap();
    assert_eq!(
        (sale.items[0].unit.as_str(), sale.items[0].price),
        ("กล่อง", 7_500)
    );
    assert_eq!(
        (sale.items[1].unit.as_str(), sale.items[1].price),
        ("ชิ้น", 700)
    );
    assert_eq!(store.product(water.id).unwrap().stock, 9 * U);
    let report = store.report("2027-01-01", "2027-01-01").unwrap();
    assert_eq!((report.cost, report.profit), (7_500, 2_100));
    assert_eq!(report.top[0].qty, 15 * U);

    // เหลือ 9 ชิ้น ขายทั้งกล่องไม่พอ แต่ยังขายได้ถ้าของจริงมี
    let more = Cart {
        items: vec![line(true, 1)],
        discount: 0,
    };
    assert!(store.quote(&more).unwrap().lines[0].short);
    assert!(!store.quote(&cart(&[(water.id, 9)])).unwrap().lines[0].short);

    // ยกเลิกบิลหลังเปลี่ยนขนาดกล่อง ต้องคืนเท่าที่ตัดไปจริง
    let resized = ProductInput {
        pack: boxed(24, Some(14_000), None),
        ..input("น้ำดื่ม", 500, 700)
    };
    store.update_product(water.id, resized).unwrap();
    store.void_sale(sale.id, "คืนของ", at(1, 11)).unwrap();
    let after = store.product(water.id).unwrap();
    assert_eq!((after.stock, after.cost), (24 * U, 500));
}

#[test]
fn boxes_reject_wrong_input() {
    let (_dir, mut store) = shop();
    let make = |pack| ProductInput {
        barcode: Some("A1".into()),
        pack,
        ..input("ขนม", 100, 500)
    };
    for bad in [
        boxed(1, Some(500), None),
        boxed(10_001, Some(500), None),
        boxed(12, Some(0), None),
        boxed(12, None, Some("B1")),
        boxed(12, Some(500), Some("A1")),
    ] {
        assert!(store.create_product(make(bad), 0, at(1, 8)).is_err());
    }
    let same_unit = Some(Pack {
        unit: " ชิ้น ".into(),
        ..boxed(12, Some(500), None).unwrap()
    });
    assert!(store.create_product(make(same_unit), 0, at(1, 8)).is_err());

    let ok = store
        .create_product(make(boxed(12, Some(500), Some("B1"))), 0, at(1, 8))
        .unwrap();
    // บาร์โค้ดของกล่องใช้ซ้ำกับชิ้นของสินค้าอื่นไม่ได้ และกลับกัน
    let clash = ProductInput {
        barcode: Some("B1".into()),
        ..input("อื่น", 1, 2)
    };
    assert!(store.create_product(clash, 0, at(1, 8)).is_err());
    let clash = ProductInput {
        pack: boxed(6, Some(500), Some("A1")),
        ..input("อื่น", 1, 2)
    };
    assert!(store.create_product(clash, 0, at(1, 8)).is_err());

    let sell = |pack, qty| Cart {
        items: vec![CartItem {
            product_id: Some(ok.id),
            pack,
            qty,
            ..Default::default()
        }],
        discount: 0,
    };
    assert!(store.quote(&sell(true, 500)).is_err());
    assert!(store.quote(&sell(true, 1_000_000 * U)).is_err());
    assert!(
        store
            .receive_stock(ok.id, 500, 1, true, "", at(1, 9))
            .is_err()
    );

    let receive_only = store
        .update_product(ok.id, make(boxed(12, None, None)))
        .unwrap();
    assert!(store.quote(&sell(true, U)).is_err());
    assert!(
        store
            .receive_stock(receive_only.id, U, 1_200, true, "", at(1, 9))
            .is_ok()
    );
    store.update_product(ok.id, make(None)).unwrap();
    assert!(
        store
            .receive_stock(ok.id, U, 1_200, true, "", at(1, 9))
            .is_err()
    );
}
