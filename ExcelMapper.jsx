// src/components/ExcelMapper.jsx
// Dynamic Excel Upload → Column Mapping → SQLite Import Pipeline

import React, { useState, useCallback, useRef } from 'react'
import * as XLSX from 'xlsx'
import { invoke } from '@tauri-apps/api/core'
import { useApp } from '../App'

// ─── Known DB Fields (mapping targets) ────────────────────────────────────
const DB_FIELDS = [
  { key: 'skip', label: '— Skip Column —', required: false },
  { key: 'emp_code', label: 'Employee Code', required: true },
  { key: 'name', label: 'Full Name', required: true },
  { key: 'department', label: 'Department' },
  { key: 'designation', label: 'Designation' },
  { key: 'date_of_joining', label: 'Date of Joining' },
  { key: 'date_of_birth', label: 'Date of Birth' },
  { key: 'gender', label: 'Gender' },
  { key: 'mobile', label: 'Mobile Number' },
  { key: 'email', label: 'Email Address' },
  { key: 'aadhar_number', label: 'Aadhar Number' },
  { key: 'pan_number', label: 'PAN Number' },
  { key: 'uan_number', label: 'PF UAN Number' },
  { key: 'pf_number', label: 'PF Number' },
  { key: 'esic_ip_number', label: 'ESIC IP Number' },
  { key: 'bank_account', label: 'Bank Account No.' },
  { key: 'bank_ifsc', label: 'Bank IFSC Code' },
  { key: 'bank_name', label: 'Bank Name' },
  { key: 'basic_salary', label: 'Basic Salary (₹)' },
  { key: 'hra', label: 'HRA (₹)' },
  { key: 'special_allowance', label: 'Special Allowance (₹)' },
  { key: 'other_allowance', label: 'Other Allowance (₹)' },
]

// Auto-detect field mappings from column headers
function autoDetectMapping(headers) {
  const patterns = {
    emp_code: /emp.*code|employee.*id|staff.*id|emp.*no/i,
    name: /^name$|full.*name|employee.*name/i,
    department: /dept|department/i,
    designation: /designation|position|role/i,
    date_of_joining: /doj|joining|date.*join/i,
    date_of_birth: /dob|birth|birthday/i,
    mobile: /mobile|phone|contact/i,
    email: /email|mail/i,
    aadhar_number: /aadhar|aadhaar|uid/i,
    pan_number: /^pan$|pan.*no|pan.*number/i,
    uan_number: /uan|universal.*account/i,
    pf_number: /^pf.*no|pf.*number|provident/i,
    esic_ip_number: /esic|ip.*no/i,
    bank_account: /account.*no|bank.*acc/i,
    bank_ifsc: /ifsc/i,
    bank_name: /bank.*name/i,
    basic_salary: /basic/i,
    hra: /^hra$/i,
    special_allowance: /special/i,
    other_allowance: /other.*allow/i,
  }

  return headers.map(h => {
    for (const [field, pattern] of Object.entries(patterns)) {
      if (pattern.test(h)) return field
    }
    return 'skip'
  })
}

export default function ExcelMapper({ onClose }) {
  const { notify } = useApp()
  const [step, setStep] = useState('upload') // upload | map | preview | importing | done
  const [fileName, setFileName] = useState('')
  const [headers, setHeaders] = useState([])
  const [rows, setRows] = useState([])
  const [mapping, setMapping] = useState([])
  const [preview, setPreview] = useState([])
  const [importProgress, setImportProgress] = useState(0)
  const [importResult, setImportResult] = useState(null)
  const [errors, setErrors] = useState([])
  const dropRef = useRef(null)

  // ─── File Processing ────────────────────────────────────────────────────
  const processFile = useCallback((file) => {
    if (!file) return
    setFileName(file.name)

    const reader = new FileReader()
    reader.onload = (e) => {
      const wb = XLSX.read(e.target.result, { type: 'array', cellDates: true })
      const sheet = wb.Sheets[wb.SheetNames[0]]
      const data = XLSX.utils.sheet_to_json(sheet, { header: 1, defval: '' })

      if (data.length < 2) { notify('File appears empty', 'error'); return }

      const hdrs = data[0].map(h => String(h).trim())
      const rawRows = data.slice(1).filter(r => r.some(c => c !== ''))

      setHeaders(hdrs)
      setRows(rawRows)
      setMapping(autoDetectMapping(hdrs))
      setStep('map')
    }
    reader.readAsArrayBuffer(file)
  }, [notify])

  const handleDrop = (e) => {
    e.preventDefault()
    const file = e.dataTransfer.files[0]
    if (file?.name.match(/\.(xlsx|xls|csv)$/i)) processFile(file)
    else notify('Please upload an Excel (.xlsx, .xls) or CSV file', 'error')
  }

  const handleFileInput = (e) => processFile(e.target.files[0])

  // ─── Mapping Step ────────────────────────────────────────────────────────
  const setFieldMapping = (colIdx, field) => {
    setMapping(prev => {
      const next = [...prev]
      next[colIdx] = field
      return next
    })
  }

  // ─── Build Preview ───────────────────────────────────────────────────────
  const buildPreview = () => {
    const errs = []
    const hasMappedCode = mapping.includes('emp_code')
    const hasMappedName = mapping.includes('name')
    if (!hasMappedCode) errs.push('Employee Code column is required')
    if (!hasMappedName) errs.push('Full Name column is required')

    if (errs.length) { setErrors(errs); return }

    const previewRows = rows.slice(0, 5).map(row => {
      const obj = {}
      mapping.forEach((field, i) => {
        if (field !== 'skip') obj[field] = String(row[i] ?? '').trim()
      })
      return obj
    })

    setPreview(previewRows)
    setErrors([])
    setStep('preview')
  }

  // ─── Import ─────────────────────────────────────────────────────────────
  const runImport = async () => {
    setStep('importing')
    setImportProgress(0)

    // Build structured records
    const records = rows.map(row => {
      const obj = {}
      mapping.forEach((field, i) => {
        if (field !== 'skip') obj[field] = String(row[i] ?? '').trim()
      })
      return obj
    }).filter(r => r.emp_code || r.name)

    try {
      const result = await invoke('bulk_import_employees', { records })
      setImportResult(result)
      setImportProgress(100)
      setStep('done')
      notify(`Imported ${result.success} employees successfully!`)
    } catch (e) {
      notify(`Import failed: ${e}`, 'error')
      setStep('preview')
    }
  }

  // ─── Render ─────────────────────────────────────────────────────────────
  return (
    <div className="page">
      <div className="page-header">
        <div>
          <h1 className="page-title">Excel Import</h1>
          <p className="page-subtitle">Upload and map your employee Excel sheet to the database</p>
        </div>
        <button className="btn-ghost" onClick={onClose}>← Back to Employees</button>
      </div>

      {/* Step Indicator */}
      <div className="step-indicator">
        {['Upload', 'Map Columns', 'Preview', 'Import'].map((s, i) => {
          const stepKeys = ['upload', 'map', 'preview', 'importing']
          const active = stepKeys.indexOf(step) >= i
          return (
            <React.Fragment key={s}>
              <div className={`step ${active ? 'active' : ''}`}>
                <div className="step-num">{i + 1}</div>
                <div className="step-name">{s}</div>
              </div>
              {i < 3 && <div className={`step-line ${active ? 'active' : ''}`} />}
            </React.Fragment>
          )
        })}
      </div>

      {/* ── UPLOAD ── */}
      {step === 'upload' && (
        <div
          ref={dropRef}
          className="drop-zone"
          onDrop={handleDrop}
          onDragOver={e => e.preventDefault()}
          onClick={() => document.getElementById('file-input').click()}
        >
          <input id="file-input" type="file" accept=".xlsx,.xls,.csv" hidden onChange={handleFileInput} />
          <div className="drop-zone-icon">📊</div>
          <div className="drop-zone-title">Drop your Excel file here</div>
          <div className="drop-zone-sub">Supports .xlsx, .xls, .csv · Click to browse</div>
          <div className="drop-zone-hint">
            <strong>Tip:</strong> Your file can have columns in any order — you'll map them in the next step.
          </div>
        </div>
      )}

      {/* ── MAP COLUMNS ── */}
      {step === 'map' && (
        <div>
          <div className="mapper-info">
            <strong>📁 {fileName}</strong> · {rows.length} rows · {headers.length} columns detected
            <button className="btn-ghost btn--sm" onClick={() => setStep('upload')} style={{ marginLeft: 'auto' }}>
              Change File
            </button>
          </div>

          <div className="mapper-hint">
            We've auto-detected some column mappings. Review and adjust below, then click <strong>Preview →</strong>
          </div>

          <div className="mapper-table-wrap">
            <table className="mapper-table">
              <thead>
                <tr>
                  <th>Excel Column</th>
                  <th>Sample Data</th>
                  <th>Map to Field</th>
                </tr>
              </thead>
              <tbody>
                {headers.map((h, i) => (
                  <tr key={i} className={mapping[i] === 'skip' ? 'row-skipped' : ''}>
                    <td>
                      <div className="col-header-label">
                        <span className="col-letter">{String.fromCharCode(65 + i)}</span>
                        {h}
                      </div>
                    </td>
                    <td className="sample-data">
                      {rows.slice(0, 2).map((r, j) => (
                        <span key={j} className="sample-chip">{String(r[i] ?? '').slice(0, 20)}</span>
                      ))}
                    </td>
                    <td>
                      <select
                        className={`field-select ${mapping[i] !== 'skip' ? 'mapped' : ''}`}
                        value={mapping[i] || 'skip'}
                        onChange={e => setFieldMapping(i, e.target.value)}
                      >
                        {DB_FIELDS.map(f => (
                          <option key={f.key} value={f.key}>{f.label}</option>
                        ))}
                      </select>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>

          {errors.length > 0 && (
            <div className="error-list">
              {errors.map((e, i) => <div key={i} className="error-item">⚠ {e}</div>)}
            </div>
          )}

          <div className="mapper-actions">
            <div className="mapped-summary">
              {mapping.filter(m => m !== 'skip').length} of {headers.length} columns mapped
            </div>
            <button className="btn-primary" onClick={buildPreview}>
              Preview → ({rows.length} records)
            </button>
          </div>
        </div>
      )}

      {/* ── PREVIEW ── */}
      {step === 'preview' && (
        <div>
          <div className="preview-header">
            <strong>Preview (first 5 rows)</strong>
            <span className="preview-count">Total: {rows.length} records will be imported</span>
          </div>
          <div className="table-container">
            <table className="data-table">
              <thead>
                <tr>
                  {Object.keys(preview[0] || {}).map(k => (
                    <th key={k}>{DB_FIELDS.find(f => f.key === k)?.label || k}</th>
                  ))}
                </tr>
              </thead>
              <tbody>
                {preview.map((row, i) => (
                  <tr key={i}>
                    {Object.values(row).map((v, j) => <td key={j}>{v || '—'}</td>)}
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
          <div className="mapper-actions">
            <button className="btn-ghost" onClick={() => setStep('map')}>← Edit Mapping</button>
            <button className="btn-primary btn--large" onClick={runImport}>
              🚀 Import {rows.length} Employees
            </button>
          </div>
        </div>
      )}

      {/* ── IMPORTING ── */}
      {step === 'importing' && (
        <div className="import-progress-screen">
          <div className="import-spinner-large" />
          <div className="import-progress-title">Importing employees...</div>
          <div className="progress-bar">
            <div className="progress-fill" style={{ width: `${importProgress}%` }} />
          </div>
          <div className="import-progress-sub">Writing to local database...</div>
        </div>
      )}

      {/* ── DONE ── */}
      {step === 'done' && importResult && (
        <div className="import-done">
          <div className="done-icon">✅</div>
          <h2>Import Complete!</h2>
          <div className="done-stats">
            <div className="done-stat">
              <strong>{importResult.success}</strong>
              <span>Imported</span>
            </div>
            <div className="done-stat done-stat--warn">
              <strong>{importResult.skipped || 0}</strong>
              <span>Skipped</span>
            </div>
            <div className="done-stat done-stat--error">
              <strong>{importResult.errors || 0}</strong>
              <span>Errors</span>
            </div>
          </div>
          {importResult.error_details?.length > 0 && (
            <div className="import-errors">
              <strong>Issues:</strong>
              {importResult.error_details.map((e, i) => <div key={i} className="error-item">{e}</div>)}
            </div>
          )}
          <button className="btn-primary" onClick={onClose}>← Return to Employees</button>
        </div>
      )}
    </div>
  )
}
