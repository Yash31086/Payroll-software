# PayrollOS — High-Performance Payroll Engine
### Built with Tauri v2 · Rust · React · SQLite FTS5

A private, enterprise-grade offline-first payroll system for Indian businesses.
Handles multi-company management, statutory compliance (PF/ESIC), and PDF generation.

---

## Architecture

```
payroll-engine/
├── src-tauri/                  # Rust Backend
│   ├── Cargo.toml
│   ├── tauri.conf.json
│   └── src/
│       ├── main.rs             # App entry, Tauri setup
│       ├── db.rs               # SQLite + FTS5 + PayrollCalculator
│       ├── pdf.rs              # HTML→PDF engine + ECR challan
│       ├── backup.rs           # Timestamped backup system
│       ├── error.rs            # Error types
│       └── commands/
│           ├── mod.rs          # All Tauri command definitions
│           ├── company.rs      # Multi-tenant company CRUD
│           ├── employee.rs     # Employee management + bulk import
│           ├── payroll.rs      # Payroll run engine
│           ├── search.rs       # FTS5 universal search
│           ├── pdf.rs          # Salary slip + challan generation
│           ├── settings.rs     # App settings
│           ├── backup.rs       # Backup commands
│           └── portal.rs       # PF/ESIC portal deep-links
│
├── src/                        # React Frontend
│   ├── App.jsx                 # Root shell + routing
│   ├── main.jsx                # Entry point
│   ├── styles/
│   │   └── globals.css         # Full design system (dark fintech)
│   ├── pages/
│   │   ├── Dashboard.jsx       # KPIs + compliance calendar
│   │   ├── Employees.jsx       # TanStack Table high-perf grid
│   │   ├── Payroll.jsx         # Run payroll + attendance
│   │   ├── Reports.jsx         # PDF export + challan
│   │   └── Settings.jsx        # Company settings + logo
│   └── components/
│       ├── Sidebar.jsx         # Navigation
│       ├── UniversalSearch.jsx # Cmd+K FTS5 search bar
│       ├── CompanySelector.jsx # Switch companies
│       └── ExcelMapper.jsx     # Dynamic Excel → DB importer
│
├── package.json
├── tailwind.config.js
└── vite.config.js
```

---

## Database Design

### Multi-Tenant Architecture
```
~/.local/share/payroll-engine/
├── master.db           ← All companies list + global settings
├── company_<uuid1>.db  ← Company A: employees, payroll, etc.
├── company_<uuid2>.db  ← Company B: isolated data
└── backups/
    ├── company_<uuid1>_20240115_103000.db
    └── master_20240115_103000.db
```

### FTS5 Schema (Full-Text Search)
```sql
-- employees_fts tokenizes: name, emp_code, department,
-- designation, aadhar, uan, pan, mobile, email
-- Sync maintained via INSERT/UPDATE/DELETE triggers
-- Query: SELECT * FROM employees_fts WHERE employees_fts MATCH 'ram*'
-- Result: sub-5ms for 10,000 employees
```

---

## Payroll Calculation (Indian Statutory)

| Component | Rule |
|-----------|------|
| PF Employee | 12% of Basic (capped at ₹15,000 basic) |
| PF Employer | 12% of Basic (+ 0.5% EDLI, 1.1% admin) |
| ESIC Employee | 0.75% of Gross (if gross ≤ ₹21,000) |
| ESIC Employer | 3.25% of Gross (if gross ≤ ₹21,000) |
| Professional Tax | State-specific slab (Maharashtra default) |
| LOP Deduction | Pro-rata: (Present Days / Working Days) × Salary |

---

## Setup & Installation

### Prerequisites
- Rust (stable) — `rustup install stable`
- Node.js 18+ — `nvm install 18`
- Tauri prerequisites — https://tauri.app/v1/guides/getting-started/prerequisites

### Development
```bash
git clone <repo>
cd payroll-engine
npm install
npm run tauri:dev
```

### Production Build
```bash
# macOS (.dmg)
npm run tauri:build -- --target universal-apple-darwin

# Windows (.exe + .msi)
npm run tauri:build -- --target x86_64-pc-windows-msvc
```

---

## Key Features

### 🔍 Universal Search (FTS5)
- Press `Cmd+K` / `Ctrl+K` anywhere
- Searches: name, emp code, Aadhar, UAN, PAN, mobile, email, department
- Sub-10ms latency via SQLite FTS5 BM25 ranking
- Prefix search: type "ram" → finds "Ramesh", "Ramdas"

### 📊 Excel Import (Dynamic Mapper)
1. Upload any .xlsx/.xls/.csv
2. Auto-detect column mapping via regex patterns
3. Visual mapper UI to fix/override mappings
4. Preview 5 rows before committing
5. Bulk insert with error reporting

### 💾 Persistence Pipeline
- WAL mode SQLite — reads never block writes
- Every write auto-indexed in FTS5 via triggers
- Auto-backup on payroll run
- Manual backup with 30-backup retention
- Hot backup via SQLite online backup API

### 📄 PDF Generation
- Salary slips via HTML/CSS templates → PDF
- PF ECR Challan in upload-ready format
- Company logo/letterhead embedding
- Bulk generation for entire month

### 🏛 HR Portal Links
- PF: `https://unifiedportal-mem.epfindia.gov.in/`
- ESIC: `https://www.esic.in/`
- Opens in system default browser via Tauri shell

---

## Performance Benchmarks (Target)
| Operation | Target |
|-----------|--------|
| FTS5 search (10K employees) | < 5ms |
| List employees (1K) | < 10ms |
| Payroll run (500 employees) | < 200ms |
| Excel import (1K rows) | < 2s |
| PDF generation (single slip) | < 1s |
| App cold start | < 800ms |
| Binary size | < 10MB |

---

## Security Notes
- All data stored **locally** — no cloud, no telemetry
- SQLite WAL mode for crash safety
- Timestamped backups prevent data loss
- Tauri's IPC bridges frontend to Rust safely (no Node.js attack surface)

---

## Extending the System

### Adding a New Statutory (e.g., Gratuity)
1. Add column to `payroll_details` in `db.rs`
2. Add calculation in `PayrollCalculator::calculate()`
3. Add field to salary slip HTML template in `pdf.rs`
4. Update frontend `Payroll.jsx` to display the field

### Adding a New State's Professional Tax
Edit `PayrollCalculator::calc_professional_tax()` in `db.rs`

### Adding Custom Allowances
The `other_allowance` field is a catch-all. For named allowances,
add columns to `employees` and `payroll_details`, then extend the calculator.
