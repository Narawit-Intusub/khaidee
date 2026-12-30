use crate::money::div_round;
use serde::{Deserialize, Serialize};

/// 7% ในหน่วย basis point
pub const VAT_RATE_BP: i64 = 700;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum VatMode {
    #[default]
    None,
    Included,
    Excluded,
}

impl VatMode {
    pub fn as_str(self) -> &'static str {
        match self {
            VatMode::None => "none",
            VatMode::Included => "included",
            VatMode::Excluded => "excluded",
        }
    }

    pub fn parse(text: &str) -> Self {
        match text {
            "included" => VatMode::Included,
            "excluded" => VatMode::Excluded,
            _ => VatMode::None,
        }
    }
}

/// คืนค่า (ภาษี, ยอดที่ลูกค้าต้องจ่าย) จากยอดหลังหักส่วนลด
pub fn apply(mode: VatMode, net: i64) -> (i64, i64) {
    match mode {
        VatMode::None => (0, net),
        VatMode::Included => (div_round(net * VAT_RATE_BP, 10_000 + VAT_RATE_BP), net),
        VatMode::Excluded => {
            let vat = div_round(net * VAT_RATE_BP, 10_000);
            (vat, net + vat)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_modes() {
        assert_eq!(apply(VatMode::None, 10_000), (0, 10_000));
        assert_eq!(apply(VatMode::Included, 10_700), (700, 10_700));
        assert_eq!(apply(VatMode::Excluded, 10_000), (700, 10_700));
    }

    #[test]
    fn rounding() {
        // 100 บาทรวม VAT: 6.5420... บาท
        assert_eq!(apply(VatMode::Included, 10_000).0, 654);
        // 0.50 บาท x 7% = 3.5 สตางค์ ปัดขึ้นเป็น 4
        assert_eq!(apply(VatMode::Excluded, 50), (4, 54));
        assert_eq!(apply(VatMode::Excluded, 0), (0, 0));
    }
}
