use crate::db::{APPLICATION_ID, Store, prepare, schema_version, supported_version};
use crate::error::{Error, Result, invalid};
use chrono::NaiveDateTime;
use rusqlite::{Connection, OpenFlags, backup::Backup};
use std::path::{Path, PathBuf};
use std::time::Duration;

const DAILY_PREFIX: &str = "khaidee-";
const RESTORE_PREFIX: &str = "before-restore-";
const KEEP_DAILY: usize = 14;
const KEEP_RESTORE: usize = 5;

fn copy(from: &Connection, to: &mut Connection) -> Result<()> {
    Backup::new(from, to)?.run_to_completion(1000, Duration::ZERO, None)?;
    Ok(())
}

/// ลบไฟล์เก่าของชุดเดียวกัน ชื่อไฟล์เรียงตามวันที่อยู่แล้ว
fn prune(dir: &Path, prefix: &str, keep: usize) -> Result<()> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)?
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|path| {
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or_default();
            name.starts_with(prefix) && name.ends_with(".db")
        })
        .collect();
    files.sort();
    let extra = files.len().saturating_sub(keep);
    for file in &files[..extra] {
        std::fs::remove_file(file)?;
    }
    Ok(())
}

impl Store {
    pub fn backup_dir(&self) -> PathBuf {
        self.data_dir().join("backups")
    }

    /// สำรองลงไฟล์ชั่วคราวก่อนแล้วค่อยเปลี่ยนชื่อ จะได้ไม่มีไฟล์ครึ่ง ๆ กลาง ๆ
    pub fn backup_to(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut partial = path.as_os_str().to_owned();
        partial.push(".partial");
        let partial = PathBuf::from(partial);
        if partial.exists() {
            std::fs::remove_file(&partial)?;
        }
        let mut target = Connection::open(&partial)?;
        copy(&self.conn, &mut target)?;
        // ให้ไฟล์สำรองเป็นไฟล์เดียวจบ ไม่มี -wal ตามมา
        target.execute_batch("PRAGMA journal_mode = DELETE;")?;
        target.close().map_err(|(_, e)| Error::Db(e))?;
        std::fs::rename(&partial, path)?;
        Ok(())
    }

    /// สำรองวันละครั้ง คืน `true` เมื่อเพิ่งสำรอง
    pub fn auto_backup(&self, now: NaiveDateTime) -> Result<bool> {
        let dir = self.backup_dir();
        let path = dir.join(format!("{DAILY_PREFIX}{}.db", now.format("%Y-%m-%d")));
        if path.exists() {
            return Ok(false);
        }
        self.backup_to(&path)?;
        prune(&dir, DAILY_PREFIX, KEEP_DAILY)?;
        Ok(true)
    }

    /// วันที่ (YYYY-MM-DD) ของชุดสำรองอัตโนมัติล่าสุด
    pub fn last_backup(&self) -> Option<String> {
        std::fs::read_dir(self.backup_dir())
            .ok()?
            .filter_map(|entry| {
                let name = entry.ok()?.file_name().into_string().ok()?;
                Some(
                    name.strip_prefix(DAILY_PREFIX)?
                        .strip_suffix(".db")?
                        .to_owned(),
                )
            })
            .max()
    }

    /// แทนที่ข้อมูลปัจจุบันด้วยไฟล์สำรอง โดยเก็บข้อมูลปัจจุบันไว้ก่อน คืนที่อยู่ของไฟล์ที่เก็บไว้
    pub fn restore_from(&mut self, path: &Path, now: NaiveDateTime) -> Result<PathBuf> {
        let source = match Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY) {
            Ok(source) if is_ours(&source) => source,
            _ => return invalid("ไฟล์นี้ไม่ใช่ไฟล์สำรองของโปรแกรมขายดี หรือไฟล์เสียหาย"),
        };
        if schema_version(&source)? > supported_version() {
            return invalid("ไฟล์นี้มาจากโปรแกรมรุ่นใหม่กว่า กรุณาอัปเดตโปรแกรมก่อน");
        }
        let safety = self.backup_dir().join(format!(
            "{RESTORE_PREFIX}{}.db",
            now.format("%Y-%m-%d-%H%M%S")
        ));
        self.backup_to(&safety)?;
        copy(&source, &mut self.conn)?;
        prepare(&mut self.conn)?;
        prune(&self.backup_dir(), RESTORE_PREFIX, KEEP_RESTORE)?;
        Ok(safety)
    }
}

fn is_ours(conn: &Connection) -> bool {
    let id = conn.query_row("PRAGMA application_id", [], |r| r.get::<_, i64>(0));
    let check = conn.query_row("PRAGMA integrity_check", [], |r| r.get::<_, String>(0));
    id.is_ok_and(|id| id == APPLICATION_ID) && check.is_ok_and(|text| text == "ok")
}
