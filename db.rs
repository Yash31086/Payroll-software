// src/db.rs — Database Layer
// Multi-tenant SQLite with FTS5 Universal Search

use rusqlite::{Connection, Result, params};
use std::path::{Path, PathBuf};
use chrono::Utc;
use uuid::Uuid;

/// Central DB manager. Each company gets its own .db file.
/// A master.db tracks the list of companies and global settings.
pub struct AppDb {
    pub master: Connection,
    pub active_company_id: Option<String>,
    pub data_dir: PathBuf,
}

impl AppDb {
    pub fn new(data_dir: &Path) -> Result<Self> {
        let master_path = data_dir.join("master.db");
        let master = Connection::open(&master_path)?;

        // WAL mode for concurrent read performance
        master.execute_batch("PRAGMA journal_mode=WAL; PRAGMA synchronous=NORMAL;")?;
        Self::init_master_schema(&master)?;

        Ok(AppDb {
            master,
            active_company_id: None,
            data_dir: data_dir.to_path_buf(),
        })
    }

    fn init_master_schema(conn: &Connection) -> Result<()> {
        conn.execute_batch("
            CREATE TABLE IF NOT EXISTS companies (
                id          TEXT PRIMARY KEY,
                name        TEXT NOT NULL,
                reg_number  TEXT,
                pf_code     TEXT,
                esic_code   TEXT,
                address     TEXT,
                logo_path   TEXT,
                letterhead_path TEXT,
                created_at  TEXT NOT NULL,
                updated_at  TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS settings (
                key         TEXT PRIMARY KEY,
                value       TEXT NOT NULL,
                updated_at  TEXT NOT NULL
            );
        ")?;
        Ok(())
    }

    /// Get or open a company-specific SQLite connection
    pub fn company_conn(&self, company_id: &str) -> Result<Connection> {
        let db_path = self.data_dir.join(format!("company_{}.db", company_id));
        let conn = Connection::open(&db_path)?;

        // Performance pragmas
        conn.execute_batch("
            PRAGMA journal_mode=WAL;
            PRAGMA synchronous=NORMAL;
            PRAGMA cache_size=-64000;
            PRAGMA temp_store=MEMORY;
            PRAGMA mmap_size=268435456;
        ")?;

        Self::init_company_schema(&conn)?;
        Ok(conn)
    }

    fn init_company_schema(conn: &Connection) -> Result<()> {
        conn.execute_batch("
            -- ─── EMPLOYEES ────────────────────────────────────────────
            CREATE TABLE IF NOT EXISTS employees (
                id              TEXT PRIMARY KEY,
                emp_code        TEXT UNIQUE NOT NULL,
                name            TEXT NOT NULL,
                department      TEXT,
                designation     TEXT,
                date_of_joining TEXT,
                date_of_birth   TEXT,
                gender          TEXT,
                mobile          TEXT,
                email           TEXT,

                -- Compliance Fields
                aadhar_number   TEXT,
                pan_number      TEXT,
                uan_number      TEXT,        -- PF Universal Account Number
                pf_number       TEXT,
                esic_ip_number  TEXT,

                -- Bank Details
                bank_account    TEXT,
                bank_ifsc       TEXT,
                bank_name       TEXT,

                -- Salary Structure
                basic_salary    REAL DEFAULT 0,
                hra             REAL DEFAULT 0,
                special_allowance REAL DEFAULT 0,
                other_allowance REAL DEFAULT 0,

                -- PF/ESIC Eligibility
                pf_applicable   INTEGER DEFAULT 1,
                esic_applicable INTEGER DEFAULT 1,

                is_active       INTEGER DEFAULT 1,
                created_at      TEXT NOT NULL,
                updated_at      TEXT NOT NULL
            );

            -- ─── FTS5 VIRTUAL TABLE (Universal Search) ────────────────
            CREATE VIRTUAL TABLE IF NOT EXISTS employees_fts USING fts5(
                id UNINDEXED,
                name,
                emp_code,
                department,
                designation,
                aadhar_number,
                uan_number,
                pan_number,
                mobile,
                email,
                content='employees',
                content_rowid='rowid',
                tokenize='unicode61 remove_diacritics 2'
            );

            -- FTS5 sync triggers
            CREATE TRIGGER IF NOT EXISTS employees_ai AFTER INSERT ON employees BEGIN
                INSERT INTO employees_fts(rowid, id, name, emp_code, department, designation,
                    aadhar_number, uan_number, pan_number, mobile, email)
                VALUES (new.rowid, new.id, new.name, new.emp_code, new.department,
                    new.designation, new.aadhar_number, new.uan_number, new.pan_number,
                    new.mobile, new.email);
            END;

            CREATE TRIGGER IF NOT EXISTS employees_ad AFTER DELETE ON employees BEGIN
                INSERT INTO employees_fts(employees_fts, rowid, id, name, emp_code, department,
                    designation, aadhar_number, uan_number, pan_number, mobile, email)
                VALUES ('delete', old.rowid, old.id, old.name, old.emp_code, old.department,
                    old.designation, old.aadhar_number, old.uan_number, old.pan_number,
                    old.mobile, old.email);
            END;

            CREATE TRIGGER IF NOT EXISTS employees_au AFTER UPDATE ON employees BEGIN
                INSERT INTO employees_fts(employees_fts, rowid, id, name, emp_code, department,
                    designation, aadhar_number, uan_number, pan_number, mobile, email)
                VALUES ('delete', old.rowid, old.id, old.name, old.emp_code, old.department,
                    old.designation, old.aadhar_number, old.uan_number, old.pan_number,
                    old.mobile, old.email);
                INSERT INTO employees_fts(rowid, id, name, emp_code, department, designation,
                    aadhar_number, uan_number, pan_number, mobile, email)
                VALUES (new.rowid, new.id, new.name, new.emp_code, new.department,
                    new.designation, new.aadhar_number, new.uan_number, new.pan_number,
                    new.mobile, new.email);
            END;

            -- ─── PAYROLL RUNS ──────────────────────────────────────────
            CREATE TABLE IF NOT EXISTS payroll_runs (
                id              TEXT PRIMARY KEY,
                month           TEXT NOT NULL,   -- 'YYYY-MM'
                year            INTEGER NOT NULL,
                status          TEXT DEFAULT 'draft',  -- draft | processed | locked
                processed_at    TEXT,
                created_at      TEXT NOT NULL,
                updated_at      TEXT NOT NULL
            );

            -- ─── PAYROLL DETAILS (per employee per month) ──────────────
            CREATE TABLE IF NOT EXISTS payroll_details (
                id              TEXT PRIMARY KEY,
                run_id          TEXT NOT NULL REFERENCES payroll_runs(id),
                employee_id     TEXT NOT NULL REFERENCES employees(id),
                month           TEXT NOT NULL,

                -- Gross Components
                basic           REAL DEFAULT 0,
                hra             REAL DEFAULT 0,
                special_allowance REAL DEFAULT 0,
                other_allowance REAL DEFAULT 0,
                gross_salary    REAL DEFAULT 0,

                -- Attendance
                working_days    INTEGER DEFAULT 26,
                present_days    INTEGER DEFAULT 26,
                paid_days       INTEGER DEFAULT 26,
                lop_days        INTEGER DEFAULT 0,

                -- Deductions
                pf_employee     REAL DEFAULT 0,   -- 12% of Basic
                pf_employer     REAL DEFAULT 0,   -- 12% of Basic (employer share)
                esic_employee   REAL DEFAULT 0,   -- 0.75% of Gross
                esic_employer   REAL DEFAULT 0,   -- 3.25% of Gross
                pt              REAL DEFAULT 0,   -- Professional Tax
                tds             REAL DEFAULT 0,
                loan_deduction  REAL DEFAULT 0,
                other_deduction REAL DEFAULT 0,
                total_deductions REAL DEFAULT 0,

                -- Net
                net_salary      REAL DEFAULT 0,

                created_at      TEXT NOT NULL,
                updated_at      TEXT NOT NULL,

                UNIQUE(run_id, employee_id)
            );

            -- ─── INDEXES ───────────────────────────────────────────────
            CREATE INDEX IF NOT EXISTS idx_employees_active ON employees(is_active);
            CREATE INDEX IF NOT EXISTS idx_employees_dept ON employees(department);
            CREATE INDEX IF NOT EXISTS idx_payroll_month ON payroll_details(month);
            CREATE INDEX IF NOT EXISTS idx_payroll_run ON payroll_details(run_id);
        ")?;
        Ok(())
    }

    pub fn active_conn(&self) -> anyhow::Result<Connection> {
        let company_id = self.active_company_id.as_ref()
            .ok_or_else(|| anyhow::anyhow!("No active company selected"))?;
        Ok(self.company_conn(company_id)?)
    }

    pub fn set_active_company(&mut self, company_id: String) {
        self.active_company_id = Some(company_id);
    }
}

// ─── Payroll Calculation Engine ─────────────────────────────────────────────

pub struct PayrollCalculator;

impl PayrollCalculator {
    /// Core payroll computation following Indian statutory rules
    pub fn calculate(
        basic: f64,
        hra: f64,
        special: f64,
        other: f64,
        working_days: i64,
        present_days: i64,
        pf_applicable: bool,
        esic_applicable: bool,
    ) -> PayrollResult {
        let paid_days = present_days;
        let lop_days = working_days - present_days;

        // Pro-rata calculation
        let ratio = if working_days > 0 {
            paid_days as f64 / working_days as f64
        } else {
            1.0
        };

        let basic_paid   = (basic * ratio * 100.0).round() / 100.0;
        let hra_paid     = (hra * ratio * 100.0).round() / 100.0;
        let special_paid = (special * ratio * 100.0).round() / 100.0;
        let other_paid   = (other * ratio * 100.0).round() / 100.0;
        let gross        = basic_paid + hra_paid + special_paid + other_paid;

        // ─── PF (Provident Fund) ──────────────────────────────────
        // PF calculated on basic capped at ₹15,000
        let pf_basic = basic_paid.min(15000.0);
        let pf_employee = if pf_applicable {
            (pf_basic * 0.12 * 100.0).round() / 100.0
        } else { 0.0 };
        let pf_employer = if pf_applicable {
            (pf_basic * 0.12 * 100.0).round() / 100.0
        } else { 0.0 };

        // ─── ESIC ─────────────────────────────────────────────────
        // ESIC applicable if gross ≤ ₹21,000
        let esic_employee = if esic_applicable && gross <= 21000.0 {
            (gross * 0.0075 * 100.0).round() / 100.0
        } else { 0.0 };
        let esic_employer = if esic_applicable && gross <= 21000.0 {
            (gross * 0.0325 * 100.0).round() / 100.0
        } else { 0.0 };

        // ─── Professional Tax (Maharashtra slab — customize per state)
        let pt = Self::calc_professional_tax(gross);

        let total_deductions = pf_employee + esic_employee + pt;
        let net_salary = (gross - total_deductions).max(0.0);

        PayrollResult {
            basic: basic_paid,
            hra: hra_paid,
            special_allowance: special_paid,
            other_allowance: other_paid,
            gross_salary: gross,
            paid_days,
            lop_days,
            pf_employee,
            pf_employer,
            esic_employee,
            esic_employer,
            pt,
            tds: 0.0,
            total_deductions,
            net_salary,
        }
    }

    fn calc_professional_tax(gross: f64) -> f64 {
        // Maharashtra PT slabs
        match gross as u64 {
            0..=7499   => 0.0,
            7500..=9999  => 175.0,
            _ => 200.0, // ₹200/month (₹2400/year cap, Feb = ₹300)
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PayrollResult {
    pub basic: f64,
    pub hra: f64,
    pub special_allowance: f64,
    pub other_allowance: f64,
    pub gross_salary: f64,
    pub paid_days: i64,
    pub lop_days: i64,
    pub pf_employee: f64,
    pub pf_employer: f64,
    pub esic_employee: f64,
    pub esic_employer: f64,
    pub pt: f64,
    pub tds: f64,
    pub total_deductions: f64,
    pub net_salary: f64,
}
