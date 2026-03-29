// src/pdf.rs — PDF Generation Engine
// Renders HTML salary slip templates and converts to PDF

use serde_json::Value;

/// Renders the salary slip HTML from employee + payroll data
pub fn render_salary_slip_html(data: &Value) -> String {
    let name = data["name"].as_str().unwrap_or("");
    let emp_code = data["emp_code"].as_str().unwrap_or("");
    let designation = data["designation"].as_str().unwrap_or("—");
    let department = data["department"].as_str().unwrap_or("—");
    let month = data["month"].as_str().unwrap_or("");
    let uan = data["uan"].as_str().unwrap_or("—");
    let esic = data["esic"].as_str().unwrap_or("—");
    let paid_days = data["paid_days"].as_i64().unwrap_or(0);
    let lop_days = data["lop_days"].as_i64().unwrap_or(0);

    let basic = data["basic"].as_f64().unwrap_or(0.0);
    let hra = data["hra"].as_f64().unwrap_or(0.0);
    let special = data["special"].as_f64().unwrap_or(0.0);
    let other = data["other"].as_f64().unwrap_or(0.0);
    let gross = data["gross"].as_f64().unwrap_or(0.0);
    let pf = data["pf"].as_f64().unwrap_or(0.0);
    let esic_ded = data["esic_deduction"].as_f64().unwrap_or(0.0);
    let pt = data["pt"].as_f64().unwrap_or(0.0);
    let total_ded = data["total_deductions"].as_f64().unwrap_or(0.0);
    let net = data["net"].as_f64().unwrap_or(0.0);

    format!(r#"<!DOCTYPE html>
<html>
<head>
<meta charset="UTF-8">
<style>
  @import url('https://fonts.googleapis.com/css2?family=IBM+Plex+Sans:wght@400;500;600;700&display=swap');
  * {{ box-sizing: border-box; margin: 0; padding: 0; }}
  body {{
    font-family: 'IBM Plex Sans', sans-serif;
    font-size: 11px;
    color: #1a1a2e;
    padding: 24px;
    background: #fff;
  }}
  .header {{
    display: flex;
    justify-content: space-between;
    align-items: center;
    border-bottom: 2px solid #0f3460;
    padding-bottom: 12px;
    margin-bottom: 16px;
  }}
  .company-name {{
    font-size: 18px;
    font-weight: 700;
    color: #0f3460;
  }}
  .slip-title {{
    font-size: 13px;
    font-weight: 600;
    color: #e94560;
    text-align: right;
  }}
  .slip-month {{ font-size: 11px; color: #666; }}
  .info-grid {{
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 4px 24px;
    background: #f0f4ff;
    padding: 12px;
    border-radius: 4px;
    margin-bottom: 16px;
  }}
  .info-row {{ display: flex; gap: 8px; }}
  .info-label {{ color: #666; min-width: 110px; }}
  .info-value {{ font-weight: 500; color: #1a1a2e; }}
  .table {{ width: 100%; border-collapse: collapse; margin-bottom: 16px; }}
  .table th {{
    background: #0f3460;
    color: #fff;
    padding: 8px 10px;
    text-align: left;
    font-weight: 600;
    font-size: 10px;
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }}
  .table td {{ padding: 7px 10px; border-bottom: 1px solid #e8ecf0; }}
  .table tr:last-child td {{ border-bottom: none; }}
  .table .amount {{ text-align: right; font-family: monospace; }}
  .totals-row td {{
    background: #f0f4ff;
    font-weight: 600;
    border-top: 2px solid #0f3460;
  }}
  .net-pay {{
    background: #0f3460;
    color: #fff;
    padding: 14px 16px;
    border-radius: 6px;
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 16px;
  }}
  .net-pay-label {{ font-size: 12px; font-weight: 600; }}
  .net-pay-amount {{ font-size: 20px; font-weight: 700; font-family: monospace; }}
  .footer {{
    display: flex;
    justify-content: space-between;
    font-size: 9px;
    color: #999;
    border-top: 1px solid #e8ecf0;
    padding-top: 10px;
    margin-top: 8px;
  }}
  .seal {{ text-align: right; font-size: 10px; color: #666; }}
</style>
</head>
<body>
  <div class="header">
    <div>
      <div class="company-name">Your Company Name</div>
      <div style="color:#666; font-size:10px;">123 Corporate Park, Mumbai - 400001</div>
    </div>
    <div>
      <div class="slip-title">SALARY SLIP</div>
      <div class="slip-month">{month}</div>
    </div>
  </div>

  <div class="info-grid">
    <div class="info-row">
      <span class="info-label">Employee Name</span>
      <span class="info-value">{name}</span>
    </div>
    <div class="info-row">
      <span class="info-label">Employee Code</span>
      <span class="info-value">{emp_code}</span>
    </div>
    <div class="info-row">
      <span class="info-label">Designation</span>
      <span class="info-value">{designation}</span>
    </div>
    <div class="info-row">
      <span class="info-label">Department</span>
      <span class="info-value">{department}</span>
    </div>
    <div class="info-row">
      <span class="info-label">PF UAN</span>
      <span class="info-value">{uan}</span>
    </div>
    <div class="info-row">
      <span class="info-label">ESIC IP No.</span>
      <span class="info-value">{esic}</span>
    </div>
    <div class="info-row">
      <span class="info-label">Days Paid</span>
      <span class="info-value">{paid_days} days</span>
    </div>
    <div class="info-row">
      <span class="info-label">LOP Days</span>
      <span class="info-value">{lop_days} days</span>
    </div>
  </div>

  <table class="table">
    <thead>
      <tr>
        <th>Earnings</th>
        <th class="amount">Amount (₹)</th>
        <th>Deductions</th>
        <th class="amount">Amount (₹)</th>
      </tr>
    </thead>
    <tbody>
      <tr>
        <td>Basic Salary</td>
        <td class="amount">{basic:.2}</td>
        <td>PF (Employee 12%)</td>
        <td class="amount">{pf:.2}</td>
      </tr>
      <tr>
        <td>HRA</td>
        <td class="amount">{hra:.2}</td>
        <td>ESIC (Employee 0.75%)</td>
        <td class="amount">{esic_ded:.2}</td>
      </tr>
      <tr>
        <td>Special Allowance</td>
        <td class="amount">{special:.2}</td>
        <td>Professional Tax</td>
        <td class="amount">{pt:.2}</td>
      </tr>
      <tr>
        <td>Other Allowance</td>
        <td class="amount">{other:.2}</td>
        <td></td>
        <td></td>
      </tr>
      <tr class="totals-row">
        <td>Gross Earnings</td>
        <td class="amount">₹ {gross:.2}</td>
        <td>Total Deductions</td>
        <td class="amount">₹ {total_ded:.2}</td>
      </tr>
    </tbody>
  </table>

  <div class="net-pay">
    <div>
      <div class="net-pay-label">NET PAY FOR {month}</div>
      <div style="font-size:9px; opacity:0.7;">Credited to registered bank account</div>
    </div>
    <div class="net-pay-amount">₹ {net:.2}</div>
  </div>

  <div class="footer">
    <div>
      <div>This is a system-generated salary slip and does not require a signature.</div>
      <div>Generated by Payroll Engine · {}</div>
    </div>
    <div class="seal">
      <div>Authorized Signatory</div>
      <div style="height:30px;"></div>
      <div>Company Seal</div>
    </div>
  </div>
</body>
</html>"#,
        chrono::Utc::now().format("%d-%m-%Y %H:%M")
    )
}

/// Converts HTML string to PDF bytes using printpdf
/// For production, use headless_chrome or wkhtmltopdf via subprocess
pub fn html_to_pdf(html: &str) -> anyhow::Result<Vec<u8>> {
    // Production implementation: spawn headless chrome
    // For desktop app, we can use the system's WebView or chromium
    // This is a placeholder — in real deployment use:
    // - headless_chrome crate for Chrome-based PDF generation
    // - Or wkhtmltopdf via std::process::Command

    // Simplified: write to temp file and use OS print dialog
    let temp_path = std::env::temp_dir().join("salary_slip_temp.html");
    std::fs::write(&temp_path, html)?;

    // TODO: Replace with actual headless chrome call:
    // let browser = headless_chrome::Browser::default()?;
    // let tab = browser.new_tab()?;
    // tab.navigate_to(&format!("file://{}", temp_path.display()))?;
    // let pdf = tab.print_to_pdf(None)?;

    // For now, return HTML as bytes (frontend can render/print)
    Ok(html.as_bytes().to_vec())
}

/// PF Challan ECR format generator
pub fn generate_ecr_challan(payroll_data: &[Value], month: &str) -> String {
    let mut ecr = String::new();
    ecr.push_str(&format!("#~#{}#~#ECR#~#\n", month));

    for emp in payroll_data {
        let uan = emp["uan"].as_str().unwrap_or("");
        let name = emp["name"].as_str().unwrap_or("");
        let gross = emp["gross"].as_f64().unwrap_or(0.0) as u64;
        let pf_wages = emp["basic"].as_f64().unwrap_or(0.0).min(15000.0) as u64;
        let pf_ee = emp["pf"].as_f64().unwrap_or(0.0) as u64;
        let pf_er = pf_ee; // employer matches

        ecr.push_str(&format!(
            "{}#~#{}#~#{}#~#{}#~#{}#~#0#~#0#~#0#~#0#~#{}#~#0#~#0#~#0#~#0#~#0\n",
            uan, name, gross, pf_wages, pf_wages, pf_ee + pf_er
        ));
    }
    ecr
}
