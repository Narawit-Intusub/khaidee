use crate::error::{Result, invalid};
use chrono::NaiveDateTime;
use rusqlite::Connection;
use std::path::{Path, PathBuf};

/// ใช้แยกว่าไฟล์ฐานข้อมูลเป็นของโปรแกรมนี้
pub const APPLICATION_ID: i64 = 0x4B44_5031;
const MIGRATIONS: &[&str] = &[
    include_str!("../migrations/001_init.sql"),
    include_str!("../migrations/002_open_items.sql"),
    include_str!("../migrations/003_credit.sql"),
    include_str!("../migrations/004_packs.sql"),
];

pub struct Store {
    pub(crate) conn: Connection,
    data_dir: PathBuf,
}

impl Store {
    pub fn open(data_dir: &Path) -> Result<Self> {
        std::fs::create_dir_all(data_dir)?;
        let mut conn = Connection::open(data_dir.join("khaidee.db"))?;
        prepare(&mut conn)?;
        Ok(Self {
            conn,
            data_dir: data_dir.to_owned(),
        })
    }

    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }
}

pub(crate) fn prepare(conn: &mut Connection) -> Result<()> {
    // FULL: ไฟดับแล้วบิลที่บันทึกสำเร็จต้องไม่หาย
    conn.execute_batch("PRAGMA journal_mode = WAL; PRAGMA synchronous = FULL;")?;
    // การสร้างตารางใหม่แทนตารางเดิมทำได้เมื่อปิด foreign key ไว้ และเปิดปิดกลาง transaction ไม่ได้
    conn.execute_batch("PRAGMA foreign_keys = OFF;")?;
    let migrated = migrate(conn);
    conn.execute_batch("PRAGMA foreign_keys = ON;")?;
    migrated
}

fn migrate(conn: &mut Connection) -> Result<()> {
    let version = schema_version(conn)?;
    if version > MIGRATIONS.len() {
        return invalid("ข้อมูลนี้มาจากโปรแกรมรุ่นใหม่กว่า กรุณาอัปเดตโปรแกรมก่อน");
    }
    for (index, sql) in MIGRATIONS.iter().enumerate().skip(version) {
        let tx = conn.transaction()?;
        tx.execute_batch(sql)?;
        if tx.prepare("PRAGMA foreign_key_check")?.exists([])? {
            return invalid("อัปเกรดข้อมูลไม่สำเร็จ ข้อมูลเดิมยังอยู่ครบ");
        }
        tx.pragma_update(None, "application_id", APPLICATION_ID)?;
        tx.pragma_update(None, "user_version", (index + 1) as i64)?;
        tx.commit()?;
    }
    Ok(())
}

pub(crate) fn schema_version(conn: &Connection) -> Result<usize> {
    let version: i64 = conn.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    Ok(usize::try_from(version).unwrap_or(usize::MAX))
}

pub(crate) fn supported_version() -> usize {
    MIGRATIONS.len()
}

pub(crate) fn timestamp(now: NaiveDateTime) -> String {
    now.format("%Y-%m-%d %H:%M:%S").to_string()
}
