#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod demo;
mod pdf;

use pos_core::Store;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::Manager;

pub struct AppState(pub Mutex<Store>);

/// โฟลเดอร์ข้อมูลร้านจริง ใช้กลับมาหลังลองร้านตัวอย่าง
pub struct Home(pub PathBuf);

fn open_store(app: &tauri::App) -> Result<Store, Box<dyn std::error::Error>> {
    let dir = match std::env::var_os("KHAIDEE_DATA_DIR") {
        Some(dir) => PathBuf::from(dir),
        None => app.path().app_local_data_dir()?,
    };
    let store = Store::open(&dir)?;
    if let Err(error) = store.auto_backup(chrono::Local::now().naive_local()) {
        eprintln!("auto backup failed: {error}");
    }
    Ok(store)
}

fn main() {
    tauri::Builder::default()
        // เปิดซ้อนสองหน้าต่างไม่ได้ ให้เด้งหน้าต่างเดิมขึ้นมาแทน
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .manage(pdf::LastPdf::default())
        .setup(|app| match open_store(app) {
            Ok(store) => {
                app.manage(Home(store.data_dir().to_owned()));
                app.manage(AppState(Mutex::new(store)));
                Ok(())
            }
            Err(error) => {
                use tauri_plugin_dialog::DialogExt;
                app.dialog()
                    .message(format!("เปิดข้อมูลร้านไม่ได้\n\n{error}"))
                    .title("ขายดี")
                    .blocking_show();
                std::process::exit(1);
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_products,
            commands::create_product,
            commands::update_product,
            commands::set_product_active,
            commands::receive_stock,
            commands::adjust_stock,
            commands::list_movements,
            commands::stock_summary,
            commands::quote,
            commands::create_sale,
            commands::get_sale,
            commands::list_sales,
            commands::void_sale,
            commands::list_customers,
            commands::create_customer,
            commands::update_customer,
            commands::remove_customer,
            commands::customer_ledger,
            commands::pay_debt,
            commands::void_payment,
            commands::report,
            commands::promptpay_qr,
            commands::get_settings,
            commands::save_settings,
            commands::data_info,
            commands::backup_to,
            commands::restore_from,
            commands::start_demo,
            commands::leave_demo,
            pdf::save_pdf,
            pdf::open_pdf,
        ])
        .run(tauri::generate_context!())
        .expect("เปิดโปรแกรมไม่ได้");
}
