// src/commands/mod.rs
pub mod company;
pub mod employee;
pub mod payroll;
pub mod search;
pub mod pdf;
pub mod settings;
pub mod backup;
pub mod portal;

// ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
// src/commands/company.rs
// ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

/*
use tauri::State;
use crate::AppState;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::Utc;

#[derive(Serialize, Deserialize)]
pub struct Company {
    pub id: String,
    pub name: String,
    pub reg_number: Option<String>,
    pub pf_code: Option<String>,
    pub esic_code: Option<String>,
    pub address: Option<String>,
    pub logo_path: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Deserialize)]
pub struct CreateCompanyInput {
    pub name: String,
    pub reg_number: Option<String>,
    pub pf_code: Option<String>,
    pub esic_code: Option<String>,
    pub address: Option<String>,
}

#[tauri::command]
pub async fn create_company(
    state: State<'_, AppState>,
    input: CreateCompanyInput,
) -> Result<Company, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();

    db.master.execute(
        "INSERT INTO companies (id, name, reg_number, pf_code, esic_code, address, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        rusqlite::params![id, input.name, input.reg_number, input.pf_code,
            input.esic_code, input.address, now, now],
    ).map_err(|e| e.to_string())?;

    Ok(Company {
        id,
        name: input.name,
        reg_number: input.reg_number,
        pf_code: input.pf_code,
        esic_code: input.esic_code,
        address: input.address,
        logo_path: None,
        created_at: now.clone(),
        updated_at: now,
    })
}

#[tauri::command]
pub async fn list_companies(state: State<'_, AppState>) -> Result<Vec<Company>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let mut stmt = db.master.prepare(
        "SELECT id, name, reg_number, pf_code, esic_code, address, logo_path, created_at, updated_at
         FROM companies ORDER BY name"
    ).map_err(|e| e.to_string())?;

    let companies = stmt.query_map([], |row| {
        Ok(Company {
            id: row.get(0)?,
            name: row.get(1)?,
            reg_number: row.get(2)?,
            pf_code: row.get(3)?,
            esic_code: row.get(4)?,
            address: row.get(5)?,
            logo_path: row.get(6)?,
            created_at: row.get(7)?,
            updated_at: row.get(8)?,
        })
    }).map_err(|e| e.to_string())?
    .collect::<Result<Vec<_>, _>>()
    .map_err(|e| e.to_string())?;

    Ok(companies)
}

#[tauri::command]
pub async fn switch_company(
    state: State<'_, AppState>,
    company_id: String,
) -> Result<(), String> {
    let mut db = state.db.lock().map_err(|e| e.to_string())?;
    db.set_active_company(company_id);
    Ok(())
}

// ... get_company, update_company, delete_company follow same pattern
*/

// ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
// src/commands/search.rs — FTS5 Universal Search
// ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

/*
#[derive(Serialize)]
pub struct SearchResult {
    pub id: String,
    pub kind: String,       // "employee" | "company" | "payroll"
    pub title: String,
    pub subtitle: String,
    pub meta: String,
    pub rank: f64,
}

#[tauri::command]
pub async fn universal_search(
    state: State<'_, AppState>,
    query: String,
) -> Result<Vec<SearchResult>, String> {
    if query.trim().is_empty() {
        return Ok(vec![]);
    }

    // FTS5 match syntax: append * for prefix search
    let fts_query = format!("{}*", query.trim().replace('"', ""));

    let db = state.db.lock().map_err(|e| e.to_string())?;
    let conn = db.active_conn().map_err(|e| e.to_string())?;

    let mut stmt = conn.prepare("
        SELECT e.id, e.name, e.emp_code, e.department, e.designation,
               e.mobile, e.uan_number,
               bm25(employees_fts) as rank
        FROM employees_fts
        JOIN employees e ON employees_fts.id = e.id
        WHERE employees_fts MATCH ?1
          AND e.is_active = 1
        ORDER BY rank
        LIMIT 20
    ").map_err(|e| e.to_string())?;

    let results = stmt.query_map([&fts_query], |row| {
        Ok(SearchResult {
            id: row.get(0)?,
            kind: "employee".to_string(),
            title: row.get(1)?,
            subtitle: format!("{} · {}", row.get::<_, String>(2)?, row.get::<_, Option<String>>(3)?.unwrap_or_default()),
            meta: row.get::<_, Option<String>>(6)?.unwrap_or_else(|| row.get(5).unwrap_or_default()),
            rank: row.get(7)?,
        })
    }).map_err(|e| e.to_string())?
    .collect::<Result<Vec<_>, _>>()
    .map_err(|e| e.to_string())?;

    Ok(results)
}
*/

// ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
// src/commands/payroll.rs — Payroll Run Engine
// ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

/*
#[derive(Deserialize)]
pub struct RunPayrollInput {
    pub month: String,       // "YYYY-MM"
    pub working_days: i64,
    pub attendance_overrides: Vec<AttendanceOverride>,
}

#[derive(Deserialize)]
pub struct AttendanceOverride {
    pub employee_id: String,
    pub present_days: i64,
}

#[tauri::command]
pub async fn run_payroll(
    state: State<'_, AppState>,
    input: RunPayrollInput,
) -> Result<serde_json::Value, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let conn = db.active_conn().map_err(|e| e.to_string())?;

    let run_id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();
    let year: i64 = input.month[..4].parse().unwrap_or(2024);

    // Create payroll run
    conn.execute(
        "INSERT INTO payroll_runs (id, month, year, status, created_at, updated_at)
         VALUES (?1, ?2, ?3, 'processing', ?4, ?5)",
        rusqlite::params![run_id, input.month, year, now, now],
    ).map_err(|e| e.to_string())?;

    // Fetch all active employees
    let mut stmt = conn.prepare("
        SELECT id, basic_salary, hra, special_allowance, other_allowance,
               pf_applicable, esic_applicable
        FROM employees WHERE is_active = 1
    ").map_err(|e| e.to_string())?;

    let employees: Vec<(String, f64, f64, f64, f64, bool, bool)> = stmt.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, f64>(1)?,
            row.get::<_, f64>(2)?,
            row.get::<_, f64>(3)?,
            row.get::<_, f64>(4)?,
            row.get::<_, bool>(5)?,
            row.get::<_, bool>(6)?,
        ))
    }).map_err(|e| e.to_string())?
    .collect::<Result<Vec<_>, _>>()
    .map_err(|e| e.to_string())?;

    let mut total_gross = 0.0f64;
    let mut total_net = 0.0f64;
    let mut total_pf = 0.0f64;

    for (emp_id, basic, hra, special, other, pf_app, esic_app) in &employees {
        // Find attendance override if any
        let present_days = input.attendance_overrides.iter()
            .find(|o| &o.employee_id == emp_id)
            .map(|o| o.present_days)
            .unwrap_or(input.working_days);

        let result = crate::db::PayrollCalculator::calculate(
            *basic, *hra, *special, *other,
            input.working_days, present_days,
            *pf_app, *esic_app,
        );

        let detail_id = Uuid::new_v4().to_string();
        conn.execute("
            INSERT OR REPLACE INTO payroll_details
            (id, run_id, employee_id, month, basic, hra, special_allowance, other_allowance,
             gross_salary, working_days, present_days, paid_days, lop_days,
             pf_employee, pf_employer, esic_employee, esic_employer, pt, tds,
             total_deductions, net_salary, created_at, updated_at)
            VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19,?20,?21,?22,?23)",
            rusqlite::params![
                detail_id, run_id, emp_id, input.month,
                result.basic, result.hra, result.special_allowance, result.other_allowance,
                result.gross_salary, input.working_days, present_days, result.paid_days, result.lop_days,
                result.pf_employee, result.pf_employer, result.esic_employee, result.esic_employer,
                result.pt, result.tds, result.total_deductions, result.net_salary,
                now, now
            ],
        ).map_err(|e| e.to_string())?;

        total_gross += result.gross_salary;
        total_net += result.net_salary;
        total_pf += result.pf_employee + result.pf_employer;
    }

    // Mark run as processed
    conn.execute(
        "UPDATE payroll_runs SET status='processed', processed_at=?1, updated_at=?2 WHERE id=?3",
        rusqlite::params![now, now, run_id],
    ).map_err(|e| e.to_string())?;

    Ok(serde_json::json!({
        "run_id": run_id,
        "month": input.month,
        "employee_count": employees.len(),
        "total_gross": total_gross,
        "total_net": total_net,
        "total_pf_liability": total_pf,
        "status": "processed"
    }))
}
*/

// ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
// src/commands/pdf.rs — Salary Slip & Challan PDF Generation
// ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

/*
#[tauri::command]
pub async fn generate_salary_slip(
    state: State<'_, AppState>,
    employee_id: String,
    month: String,
    output_path: String,
) -> Result<String, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let conn = db.active_conn().map_err(|e| e.to_string())?;

    // Fetch employee + payroll data
    let row = conn.query_row("
        SELECT e.name, e.emp_code, e.designation, e.department,
               e.bank_account, e.bank_name, e.uan_number, e.esic_ip_number,
               pd.basic, pd.hra, pd.special_allowance, pd.other_allowance,
               pd.gross_salary, pd.pf_employee, pd.esic_employee, pd.pt,
               pd.total_deductions, pd.net_salary, pd.paid_days, pd.lop_days
        FROM employees e
        JOIN payroll_details pd ON pd.employee_id = e.id
        WHERE e.id = ?1 AND pd.month = ?2
    ", rusqlite::params![employee_id, month], |row| {
        Ok(serde_json::json!({
            "name": row.get::<_, String>(0)?,
            "emp_code": row.get::<_, String>(1)?,
            "designation": row.get::<_, Option<String>>(2)?,
            "department": row.get::<_, Option<String>>(3)?,
            "bank_account": row.get::<_, Option<String>>(4)?,
            "bank_name": row.get::<_, Option<String>>(5)?,
            "uan": row.get::<_, Option<String>>(6)?,
            "esic": row.get::<_, Option<String>>(7)?,
            "basic": row.get::<_, f64>(8)?,
            "hra": row.get::<_, f64>(9)?,
            "special": row.get::<_, f64>(10)?,
            "other": row.get::<_, f64>(11)?,
            "gross": row.get::<_, f64>(12)?,
            "pf": row.get::<_, f64>(13)?,
            "esic_deduction": row.get::<_, f64>(14)?,
            "pt": row.get::<_, f64>(15)?,
            "total_deductions": row.get::<_, f64>(16)?,
            "net": row.get::<_, f64>(17)?,
            "paid_days": row.get::<_, i64>(18)?,
            "lop_days": row.get::<_, i64>(19)?,
            "month": month,
        }))
    }).map_err(|e| e.to_string())?;

    // Generate HTML → PDF using the template engine
    let html = crate::pdf::render_salary_slip_html(&row);
    let pdf_bytes = crate::pdf::html_to_pdf(&html).map_err(|e| e.to_string())?;

    std::fs::write(&output_path, pdf_bytes).map_err(|e| e.to_string())?;
    Ok(output_path)
}
*/

// ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
// src/commands/portal.rs — HR Portal Deep-links
// ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

/*
#[tauri::command]
pub async fn open_pf_portal(app: tauri::AppHandle) -> Result<(), String> {
    tauri_plugin_shell::open(&app.shell(), "https://unifiedportal-mem.epfindia.gov.in/", None)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn open_esic_portal(app: tauri::AppHandle) -> Result<(), String> {
    tauri_plugin_shell::open(&app.shell(), "https://www.esic.in/", None)
        .map_err(|e| e.to_string())
}
*/
