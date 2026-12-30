use crate::error::{Result, invalid};

/// จำนวนย่อยต่อ 1 หน่วยสินค้า
pub const UNIT: i64 = 1000;
/// เพดานราคาต่อหน่วย (10 ล้านบาท) และจำนวน (1 ล้านหน่วย) กันการคูณล้น `i64`
pub const MAX_MONEY: i64 = 1_000_000_000;
pub const MAX_QTY: i64 = 1_000_000 * UNIT;

/// หารแล้วปัดครึ่งขึ้น สำหรับค่าที่ไม่ติดลบ
pub fn div_round(numerator: i64, denominator: i64) -> i64 {
    (numerator + denominator / 2) / denominator
}

/// ราคาต่อหน่วย (สตางค์) x จำนวน (1/1000 หน่วย)
pub fn line_amount(unit_price: i64, qty: i64) -> i64 {
    div_round(unit_price * qty, UNIT)
}

pub fn check_money(value: i64, label: &str) -> Result<()> {
    if !(0..=MAX_MONEY).contains(&value) {
        return invalid(format!("{label}ต้องอยู่ระหว่าง 0 ถึง 10,000,000 บาท"));
    }
    Ok(())
}

/// ตรวจจำนวนที่ต้องมากกว่า 0
pub fn check_qty(qty: i64, fractional: bool) -> Result<()> {
    if qty <= 0 || qty > MAX_QTY {
        return invalid("จำนวนต้องมากกว่า 0 และไม่เกิน 1,000,000");
    }
    check_whole(qty, fractional)
}

pub fn check_whole(qty: i64, fractional: bool) -> Result<()> {
    if !fractional && qty % UNIT != 0 {
        return invalid("สินค้านี้ขายเป็นจำนวนเต็มเท่านั้น");
    }
    Ok(())
}

/// แปลงจำนวนแพ็กเป็นจำนวนชิ้น แพ็กต้องเป็นจำนวนเต็มเสมอ
pub fn pack_pieces(packs: i64, size: i64) -> Result<i64> {
    check_qty(packs, false)?;
    let pieces = packs * size;
    check_qty(pieces, true)?;
    Ok(pieces)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounds_half_up() {
        assert_eq!(div_round(5, 10), 1);
        assert_eq!(div_round(4, 10), 0);
        // 45.50 บาท/กก. x 0.333 กก. = 15.1515 บาท
        assert_eq!(line_amount(4550, 333), 1515);
        assert_eq!(line_amount(1500, 3 * UNIT), 4500);
    }

    #[test]
    fn limits_never_overflow() {
        assert!(line_amount(MAX_MONEY, MAX_QTY) > 0);
        assert!(check_money(MAX_MONEY + 1, "ราคา").is_err());
        assert!(check_qty(500, false).is_err());
        assert!(check_qty(500, true).is_ok());
    }
}
