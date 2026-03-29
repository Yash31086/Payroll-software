// src/pages/Employees.jsx
// High-performance employee grid + Excel import/mapping

import React, { useState, useEffect, useCallback, useMemo } from 'react'
import { invoke } from '@tauri-apps/api/core'
import { open } from '@tauri-apps/plugin-dialog'
import {
  useReactTable,
  getCoreRowModel,
  getSortedRowModel,
  getFilteredRowModel,
  getPaginationRowModel,
  flexRender,
  createColumnHelper,
} from '@tanstack/react-table'
import * as XLSX from 'xlsx'
import ExcelMapper from '../components/ExcelMapper'
import { useApp } from '../App'

const columnHelper = createColumnHelper()

// ─── Column Definitions ───────────────────────────────────────────────────
const COLUMNS = [
  columnHelper.accessor('emp_code', {
    header: 'Emp Code',
    size: 90,
    cell: i => <span className="mono-cell">{i.getValue()}</span>
  }),
  columnHelper.accessor('name', {
    header: 'Employee Name',
    size: 200,
    cell: i => (
      <div className="emp-name-cell">
        <div className="emp-avatar">{i.getValue()?.[0]?.toUpperCase()}</div>
        <div>
          <div className="emp-name">{i.getValue()}</div>
          <div className="emp-dept">{i.row.original.department}</div>
        </div>
      </div>
    )
  }),
  columnHelper.accessor('designation', { header: 'Designation', size: 140 }),
  columnHelper.accessor('mobile', { header: 'Mobile', size: 110,
    cell: i => <span className="mono-cell">{i.getValue()}</span> }),
  columnHelper.accessor('uan_number', { header: 'PF UAN', size: 130,
    cell: i => <span className="mono-cell tag-blue">{i.getValue() || '—'}</span> }),
  columnHelper.accessor('esic_ip_number', { header: 'ESIC IP', size: 120,
    cell: i => <span className="mono-cell tag-green">{i.getValue() || '—'}</span> }),
  columnHelper.accessor('basic_salary', {
    header: 'Basic (₹)', size: 110,
    cell: i => <span className="amount-cell">₹{Number(i.getValue()).toLocaleString('en-IN')}</span>
  }),
  columnHelper.accessor('is_active', {
    header: 'Status', size: 80,
    cell: i => <span className={`status-badge ${i.getValue() ? 'active' : 'inactive'}`}>
      {i.getValue() ? 'Active' : 'Inactive'}
    </span>
  }),
  columnHelper.display({
    id: 'actions',
    header: '',
    size: 80,
    cell: ({ row }) => (
      <div className="row-actions">
        <button className="btn-icon" title="Edit" onClick={() => {}}>✏</button>
        <button className="btn-icon btn-icon--danger" title="Delete" onClick={() => {}}>✕</button>
      </div>
    )
  }),
]

export default function Employees() {
  const { notify } = useApp()
  const [employees, setEmployees] = useState([])
  const [loading, setLoading] = useState(true)
  const [globalFilter, setGlobalFilter] = useState('')
  const [sorting, setSorting] = useState([])
  const [showImporter, setShowImporter] = useState(false)
  const [showAddForm, setShowAddForm] = useState(false)
  const [pagination, setPagination] = useState({ pageIndex: 0, pageSize: 50 })

  useEffect(() => { loadEmployees() }, [])

  const loadEmployees = async () => {
    setLoading(true)
    try {
      const data = await invoke('list_employees')
      setEmployees(data)
    } catch (e) { notify('Failed to load employees', 'error') }
    finally { setLoading(false) }
  }

  const table = useReactTable({
    data: employees,
    columns: COLUMNS,
    state: { globalFilter, sorting, pagination },
    onSortingChange: setSorting,
    onGlobalFilterChange: setGlobalFilter,
    onPaginationChange: setPagination,
    getCoreRowModel: getCoreRowModel(),
    getSortedRowModel: getSortedRowModel(),
    getFilteredRowModel: getFilteredRowModel(),
    getPaginationRowModel: getPaginationRowModel(),
  })

  const stats = useMemo(() => ({
    total: employees.length,
    active: employees.filter(e => e.is_active).length,
    pfEligible: employees.filter(e => e.pf_applicable).length,
    esicEligible: employees.filter(e => e.esic_applicable).length,
  }), [employees])

  if (showImporter) {
    return <ExcelMapper onClose={() => { setShowImporter(false); loadEmployees() }} />
  }

  return (
    <div className="page">
      {/* Page Header */}
      <div className="page-header">
        <div>
          <h1 className="page-title">Employees</h1>
          <p className="page-subtitle">Manage workforce, compliance IDs, and salary structures</p>
        </div>
        <div className="page-header-actions">
          <button className="btn-secondary" onClick={() => setShowImporter(true)}>
            📥 Import Excel
          </button>
          <button className="btn-primary" onClick={() => setShowAddForm(true)}>
            + Add Employee
          </button>
        </div>
      </div>

      {/* Stats Strip */}
      <div className="stats-strip">
        {[
          { label: 'Total', value: stats.total, color: 'blue' },
          { label: 'Active', value: stats.active, color: 'green' },
          { label: 'PF Members', value: stats.pfEligible, color: 'amber' },
          { label: 'ESIC Members', value: stats.esicEligible, color: 'purple' },
        ].map(s => (
          <div key={s.label} className={`stat-card stat-card--${s.color}`}>
            <div className="stat-value">{s.value}</div>
            <div className="stat-label">{s.label}</div>
          </div>
        ))}
      </div>

      {/* Toolbar */}
      <div className="table-toolbar">
        <input
          className="table-filter"
          placeholder="Filter by name, code, department..."
          value={globalFilter}
          onChange={e => setGlobalFilter(e.target.value)}
        />
        <div className="table-toolbar-right">
          <span className="table-count">
            {table.getFilteredRowModel().rows.length} of {employees.length} employees
          </span>
          <button className="btn-ghost" onClick={loadEmployees}>⟳ Refresh</button>
        </div>
      </div>

      {/* High-Performance Grid */}
      <div className="table-container">
        {loading ? (
          <div className="table-loading">
            <div className="spinner" />
            <span>Loading employees...</span>
          </div>
        ) : (
          <table className="data-table">
            <thead>
              {table.getHeaderGroups().map(hg => (
                <tr key={hg.id}>
                  {hg.headers.map(h => (
                    <th
                      key={h.id}
                      style={{ width: h.getSize() }}
                      className={h.column.getCanSort() ? 'sortable' : ''}
                      onClick={h.column.getToggleSortingHandler()}
                    >
                      {flexRender(h.column.columnDef.header, h.getContext())}
                      {h.column.getIsSorted() === 'asc' ? ' ↑' : h.column.getIsSorted() === 'desc' ? ' ↓' : ''}
                    </th>
                  ))}
                </tr>
              ))}
            </thead>
            <tbody>
              {table.getRowModel().rows.map(row => (
                <tr key={row.id} className="data-row">
                  {row.getVisibleCells().map(cell => (
                    <td key={cell.id}>
                      {flexRender(cell.column.columnDef.cell, cell.getContext())}
                    </td>
                  ))}
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </div>

      {/* Pagination */}
      <div className="pagination">
        <button onClick={() => table.firstPage()} disabled={!table.getCanPreviousPage()}>«</button>
        <button onClick={() => table.previousPage()} disabled={!table.getCanPreviousPage()}>‹</button>
        <span>Page {table.getState().pagination.pageIndex + 1} of {table.getPageCount()}</span>
        <button onClick={() => table.nextPage()} disabled={!table.getCanNextPage()}>›</button>
        <button onClick={() => table.lastPage()} disabled={!table.getCanNextPage()}>»</button>
        <select
          value={table.getState().pagination.pageSize}
          onChange={e => table.setPageSize(Number(e.target.value))}
        >
          {[25, 50, 100, 250].map(s => <option key={s} value={s}>Show {s}</option>)}
        </select>
      </div>
    </div>
  )
}
