#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// ข้อความภาษาไทยที่แสดงให้ผู้ใช้เห็นได้ทันที
    #[error("{0}")]
    Invalid(String),
    #[error("ฐานข้อมูลมีปัญหา: {0}")]
    Db(#[from] rusqlite::Error),
    #[error("อ่านหรือเขียนไฟล์ไม่ได้: {0}")]
    Io(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, Error>;

pub(crate) fn invalid<T>(message: impl Into<String>) -> Result<T> {
    Err(Error::Invalid(message.into()))
}
