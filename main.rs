// src/main.rs — Payroll Engine · Rust Backend
// Production-grade SQLite pipeline with FTS5, multi-tenant, PDF generation

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod db;
mod models;
mod commands;
mod pdf;
mod backup;
mod error;

use std::sync::Mutex;
use tauri::Manager;
use db::AppDb;

pub struct AppState {
    pub db: Mutex<AppDb>,
}

fn main() {
    env_logger::init();

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .setup(|app| {
            let app_dir = app.path().app_data_dir()
                .expect("Failed to get app data dir");
            std::fs::create_dir_all(&app_dir)?;

            let db = AppDb::new(&app_dir).expect("Failed to initialize database");
            app.manage(AppState { db: Mutex::new(db) });

            log::info!("Payroll Engine initialized. Data dir: {:?}", app_dir);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // Company
            commands::company::create_company,
            commands::company::list_companies,
            commands::company::get_company,
            commands::company::update_company,
            commands::company::delete_company,
            commands::company::switch_company,
            // Employee
            commands::employee::create_employee,
            commands::employee::list_employees,
            commands::employee::get_employee,
            commands::employee::update_employee,
            commands::employee::delete_employee,
            commands::employee::bulk_import_employees,
            // Payroll
            commands::payroll::run_payroll,
            commands::payroll::get_payroll_summary,
            commands::payroll::list_payroll_months,
            commands::payroll::get_employee_payroll,
            // Search
            commands::search::universal_search,
            commands::search::search_employees,
            // PDF
            commands::pdf::generate_salary_slip,
            commands::pdf::generate_challan,
            commands::pdf::generate_bulk_salary_slips,
            // Settings
            commands::settings::get_settings,
            commands::settings::update_settings,
            commands::settings::upload_company_logo,
            // Backup
            commands::backup::create_backup,
            commands::backup::list_backups,
            commands::backup::restore_backup,
            // Portal
            commands::portal::open_pf_portal,
            commands::portal::open_esic_portal,
        ])
        .run(tauri::generate_context!())
        .expect("Error running Payroll Engine");
}
