//! สร้างข้อความ QR พร้อมเพย์ตามมาตรฐาน EMVCo

use crate::error::{Error, Result, invalid};
use qrcode::{EcLevel, QrCode, render::svg};

fn field(id: &str, value: &str) -> String {
    format!("{id}{:02}{value}", value.len())
}

fn crc16(data: &[u8]) -> u16 {
    data.iter().fold(0xFFFF, |mut crc: u16, byte| {
        crc ^= u16::from(*byte) << 8;
        for _ in 0..8 {
            crc = if crc & 0x8000 != 0 {
                (crc << 1) ^ 0x1021
            } else {
                crc << 1
            };
        }
        crc
    })
}

/// เหลือเฉพาะตัวเลข และตรวจว่าเป็นเบอร์มือถือ 10 หลักหรือเลข 13 หลัก
pub fn normalize_id(id: &str) -> Result<String> {
    let digits: String = id.chars().filter(|c| !matches!(c, '-' | ' ')).collect();
    let numeric = digits.bytes().all(|b| b.is_ascii_digit());
    if numeric && (digits.len() == 13 || (digits.len() == 10 && digits.starts_with('0'))) {
        return Ok(digits);
    }
    invalid("พร้อมเพย์ต้องเป็นเบอร์มือถือ 10 หลัก หรือเลขบัตรประชาชน/เลขผู้เสียภาษี 13 หลัก")
}

pub fn payload(id: &str, amount: i64) -> Result<String> {
    let id = normalize_id(id)?;
    if amount <= 0 {
        return invalid("ยอดเงินต้องมากกว่า 0 จึงจะสร้าง QR ได้");
    }
    let target = if id.len() == 10 {
        field("01", &format!("0066{}", &id[1..]))
    } else {
        field("02", &id)
    };
    let mut text = [
        field("00", "01"),
        field("01", "12"),
        field("29", &(field("00", "A000000677010111") + &target)),
        field("58", "TH"),
        field("53", "764"),
        field("54", &format!("{}.{:02}", amount / 100, amount % 100)),
    ]
    .concat();
    text.push_str("6304");
    let crc = crc16(text.as_bytes());
    text.push_str(&format!("{crc:04X}"));
    Ok(text)
}

pub fn qr_svg(id: &str, amount: i64) -> Result<String> {
    let code = QrCode::with_error_correction_level(payload(id, amount)?, EcLevel::M)
        .map_err(|e| Error::Invalid(format!("สร้าง QR ไม่ได้: {e}")))?;
    Ok(code
        .render::<svg::Color>()
        .min_dimensions(320, 320)
        .quiet_zone(true)
        .build())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc_check_value() {
        // ค่าตรวจสอบมาตรฐานของ CRC-16/CCITT-FALSE
        assert_eq!(crc16(b"123456789"), 0x29B1);
    }

    #[test]
    fn rejects_bad_ids() {
        for bad in ["", "12345", "1812345678", "08123456ab", "๐๘๑๒๓๔๕๖๗๘"] {
            assert!(normalize_id(bad).is_err(), "{bad}");
        }
        assert_eq!(normalize_id("081-234-5678").unwrap(), "0812345678");
        assert!(payload("0812345678", 0).is_err());
    }

    #[test]
    fn svg_is_generated() {
        assert!(qr_svg("0812345678", 12345).unwrap().contains("<svg"));
    }
}
