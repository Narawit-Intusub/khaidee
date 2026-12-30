//! บันทึกหน้าที่เตรียมไว้พิมพ์เป็นไฟล์ PDF โดยไม่ต้องผ่านหน้าต่างพิมพ์ของ Windows

use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;
use std::sync::mpsc::{Sender, channel};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;
use tauri::webview::PlatformWebview;
use tauri::{State, WebviewWindow};
use webview2_com::Microsoft::Web::WebView2::Win32::{ICoreWebView2_7, ICoreWebView2Environment6};
use webview2_com::PrintToPdfCompletedHandler;
use windows_core::{HSTRING, Interface};

/// ไฟล์ล่าสุดที่บันทึก หน้าจอสั่งเปิดได้เฉพาะไฟล์นี้
#[derive(Default)]
pub struct LastPdf(Mutex<Option<PathBuf>>);

const FAILED: &str = "บันทึก PDF ไม่ได้ ถ้าไฟล์ชื่อนี้เปิดอยู่ให้ปิดก่อน แล้วลองใหม่";

/// กระดาษ A4 แนวตั้ง หน่วยเป็นนิ้ว ระยะขอบอยู่ในหน้าเอกสารแล้ว
fn print(view: &PlatformWebview, path: &str, done: Sender<bool>) -> windows_core::Result<()> {
    unsafe {
        let settings = view
            .environment()
            .cast::<ICoreWebView2Environment6>()?
            .CreatePrintSettings()?;
        settings.SetPageWidth(8.27)?;
        settings.SetPageHeight(11.69)?;
        settings.SetMarginTop(0.0)?;
        settings.SetMarginBottom(0.0)?;
        settings.SetMarginLeft(0.0)?;
        settings.SetMarginRight(0.0)?;
        settings.SetShouldPrintBackgrounds(true)?;
        settings.SetShouldPrintHeaderAndFooter(false)?;
        let handler = PrintToPdfCompletedHandler::create(Box::new(move |result, saved| {
            let _ = done.send(result.is_ok() && saved);
            Ok(())
        }));
        view.controller()
            .CoreWebView2()?
            .cast::<ICoreWebView2_7>()?
            .PrintToPdf(&HSTRING::from(path), &settings, &handler)
    }
}

#[tauri::command]
pub async fn save_pdf(
    window: WebviewWindow,
    last: State<'_, LastPdf>,
    path: String,
) -> Result<(), String> {
    let (done, saved) = channel();
    let target = path.clone();
    window
        .with_webview(move |view| {
            // ถ้าเริ่มไม่สำเร็จ ตัวส่งถูกทิ้ง ฝั่งที่รออยู่จะรู้ทันที
            if let Err(error) = print(&view, &target, done) {
                eprintln!("print to pdf failed: {error}");
            }
        })
        .map_err(|error| error.to_string())?;
    let saved =
        tauri::async_runtime::spawn_blocking(move || saved.recv_timeout(Duration::from_secs(30)))
            .await;
    if !matches!(saved, Ok(Ok(true))) {
        return Err(FAILED.into());
    }
    *last.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(path.into());
    Ok(())
}

/// เปิดไฟล์ที่เพิ่งบันทึกด้วยโปรแกรมอ่าน PDF ของเครื่อง
#[tauri::command]
pub fn open_pdf(last: State<LastPdf>) -> Result<(), String> {
    let last = last.0.lock().unwrap_or_else(PoisonError::into_inner);
    let Some(path) = last.as_ref().filter(|path| path.exists()) else {
        return Err("ไม่พบไฟล์ PDF แล้ว อาจถูกย้ายหรือลบไป".into());
    };
    // ใส่เครื่องหมายคำพูดเอง เพราะ explorer แยกคำที่เครื่องหมายจุลภาคด้วย
    Command::new("explorer")
        .raw_arg(format!("\"{}\"", path.display()))
        .spawn()
        .map(|_| ())
        .map_err(|error| error.to_string())
}
