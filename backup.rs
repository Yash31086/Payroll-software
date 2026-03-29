// src/backup.rs — Auto-Save & Timestamped Backup Engine

use std::path::{Path, PathBuf};
use chrono::Utc;
use rusqlite::Connection;

pub struct BackupManager {
    pub data_dir: PathBuf,
}

impl BackupManager {
    pub fn new(data_dir: &Path) -> Self {
        Self { data_dir: data_dir.to_path_buf() }
    }

    /// Create a timestamped backup of a company DB
    pub fn backup_company(&self, company_id: &str) -> anyhow::Result<PathBuf> {
        let source = self.data_dir.join(format!("company_{}.db", company_id));
        let backup_dir = self.data_dir.join("backups");
        std::fs::create_dir_all(&backup_dir)?;

        let ts = Utc::now().format("%Y%m%d_%H%M%S");
        let dest = backup_dir.join(format!("company_{}_{}.db", company_id, ts));

        // Use SQLite online backup API for safe hot-copy
        let source_conn = Connection::open(&source)?;
        let mut dest_conn = Connection::open(&dest)?;
        let backup = rusqlite::backup::Backup::new(&source_conn, &mut dest_conn)?;
        backup.run_to_completion(100, std::time::Duration::from_millis(5), None)?;

        log::info!("Backup created: {:?}", dest);

        // Prune old backups — keep last 30
        self.prune_backups(company_id, 30)?;

        Ok(dest)
    }

    /// Backup all company DBs
    pub fn backup_all(&self, company_ids: &[String]) -> anyhow::Result<Vec<PathBuf>> {
        let mut paths = Vec::new();
        for id in company_ids {
            paths.push(self.backup_company(id)?);
        }
        // Also backup master.db
        let master_src = self.data_dir.join("master.db");
        if master_src.exists() {
            let backup_dir = self.data_dir.join("backups");
            let ts = Utc::now().format("%Y%m%d_%H%M%S");
            let dest = backup_dir.join(format!("master_{}.db", ts));
            std::fs::copy(&master_src, &dest)?;
            paths.push(dest);
        }
        Ok(paths)
    }

    /// List available backups for a company
    pub fn list_backups(&self, company_id: &str) -> anyhow::Result<Vec<BackupInfo>> {
        let backup_dir = self.data_dir.join("backups");
        if !backup_dir.exists() { return Ok(vec![]); }

        let prefix = format!("company_{}_", company_id);
        let mut backups = Vec::new();

        for entry in std::fs::read_dir(&backup_dir)? {
            let entry = entry?;
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with(&prefix) && name.ends_with(".db") {
                let meta = entry.metadata()?;
                let size_kb = meta.len() / 1024;
                backups.push(BackupInfo {
                    path: entry.path().to_string_lossy().to_string(),
                    filename: name.clone(),
                    size_kb,
                    // Parse timestamp from filename: company_<id>_YYYYMMDD_HHMMSS.db
                    timestamp: name.trim_start_matches(&prefix)
                        .trim_end_matches(".db")
                        .to_string(),
                });
            }
        }

        backups.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
        Ok(backups)
    }

    /// Restore a backup — replaces the current company DB
    pub fn restore_backup(&self, company_id: &str, backup_path: &str) -> anyhow::Result<()> {
        // First, create a safety backup of current state
        self.backup_company(company_id)?;

        let dest = self.data_dir.join(format!("company_{}.db", company_id));
        std::fs::copy(backup_path, &dest)?;
        log::info!("Restored backup {} to {:?}", backup_path, dest);
        Ok(())
    }

    /// Keep only the most recent N backups
    fn prune_backups(&self, company_id: &str, keep: usize) -> anyhow::Result<()> {
        let backups = self.list_backups(company_id)?;
        for old in backups.iter().skip(keep) {
            let _ = std::fs::remove_file(&old.path);
        }
        Ok(())
    }
}

#[derive(Debug, serde::Serialize)]
pub struct BackupInfo {
    pub path: String,
    pub filename: String,
    pub size_kb: u64,
    pub timestamp: String,
}

// ─── Tauri Commands ──────────────────────────────────────────────────────────

// These would be in commands/backup.rs:
/*
use tauri::State;
use crate::{AppState, backup::BackupManager};

#[tauri::command]
pub async fn create_backup(state: State<'_, AppState>) -> Result<String, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let company_id = db.active_company_id.as_ref()
        .ok_or("No active company")?;
    let mgr = BackupManager::new(&db.data_dir);
    let path = mgr.backup_company(company_id).map_err(|e| e.to_string())?;
    Ok(path.to_string_lossy().to_string())
}

#[tauri::command]
pub async fn list_backups(state: State<'_, AppState>) -> Result<Vec<backup::BackupInfo>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let company_id = db.active_company_id.as_ref().ok_or("No active company")?;
    let mgr = BackupManager::new(&db.data_dir);
    mgr.list_backups(company_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn restore_backup(
    state: State<'_, AppState>,
    backup_path: String,
) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let company_id = db.active_company_id.as_ref().ok_or("No active company")?;
    let mgr = BackupManager::new(&db.data_dir);
    mgr.restore_backup(company_id, &backup_path).map_err(|e| e.to_string())
}
*/
