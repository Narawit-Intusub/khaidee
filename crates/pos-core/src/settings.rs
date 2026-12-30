use crate::db::Store;
use crate::error::{Error, Result, invalid};
use crate::promptpay;
use crate::vat::VatMode;
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub shop_name: String,
    pub address: String,
    pub phone: String,
    pub tax_id: String,
    pub receipt_footer: String,
    pub vat_mode: VatMode,
    pub promptpay_id: String,
    pub paper_mm: u32,
    /// `system`, `light` หรือ `dark`
    pub theme: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            shop_name: "ร้านของฉัน".into(),
            address: String::new(),
            phone: String::new(),
            tax_id: String::new(),
            receipt_footer: "ขอบคุณที่อุดหนุน".into(),
            vat_mode: VatMode::None,
            promptpay_id: String::new(),
            paper_mm: 80,
            theme: "light".into(),
        }
    }
}

pub(crate) fn load(conn: &Connection) -> Result<Settings> {
    let mut stmt = conn.prepare("SELECT value FROM settings WHERE key = 'shop'")?;
    let mut rows = stmt.query([])?;
    match rows.next()? {
        Some(row) => serde_json::from_str(&row.get::<_, String>(0)?)
            .map_err(|e| Error::Invalid(format!("อ่านการตั้งค่าไม่ได้: {e}"))),
        None => Ok(Settings::default()),
    }
}

impl Store {
    pub fn settings(&self) -> Result<Settings> {
        load(&self.conn)
    }

    pub fn save_settings(&mut self, input: Settings) -> Result<Settings> {
        let mut s = Settings {
            shop_name: input.shop_name.trim().to_owned(),
            address: input.address.trim().to_owned(),
            phone: input.phone.trim().to_owned(),
            tax_id: input
                .tax_id
                .chars()
                .filter(|c| !matches!(c, '-' | ' '))
                .collect(),
            receipt_footer: input.receipt_footer.trim().to_owned(),
            ..input
        };
        if s.shop_name.is_empty() {
            return invalid("กรุณาใส่ชื่อร้าน");
        }
        if !s.tax_id.is_empty()
            && (s.tax_id.len() != 13 || !s.tax_id.bytes().all(|b| b.is_ascii_digit()))
        {
            return invalid("เลขประจำตัวผู้เสียภาษีต้องเป็นตัวเลข 13 หลัก");
        }
        if s.vat_mode != VatMode::None && s.tax_id.is_empty() {
            return invalid("ต้องใส่เลขประจำตัวผู้เสียภาษีก่อนเปิดใช้ VAT");
        }
        s.promptpay_id = match s.promptpay_id.trim() {
            "" => String::new(),
            id => promptpay::normalize_id(id)?,
        };
        if !matches!(s.paper_mm, 58 | 80) {
            return invalid("ขนาดกระดาษต้องเป็น 58 หรือ 80 มม.");
        }
        if !matches!(s.theme.as_str(), "system" | "light" | "dark") {
            s.theme = "system".into();
        }
        let json = serde_json::to_string(&s).map_err(|e| Error::Invalid(e.to_string()))?;
        self.conn.execute(
            "INSERT INTO settings (key, value) VALUES ('shop', ?1)
             ON CONFLICT (key) DO UPDATE SET value = excluded.value",
            params![json],
        )?;
        Ok(s)
    }
}
