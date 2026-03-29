// src/pages/Dashboard.jsx
import React, { useState, useEffect } from 'react'
import { invoke } from '@tauri-apps/api/core'
import { useApp } from '../App'

export default function Dashboard() {
  const { activeCompany } = useApp()
  const [stats, setStats] = useState(null)
  const [recentPayroll, setRecentPayroll] = useState([])
  const [loading, setLoading] = useState(true)

  const currentMonth = new Date().toISOString().slice(0, 7)

  useEffect(() => {
    loadDashboard()
  }, [activeCompany])

  const loadDashboard = async () => {
    setLoading(true)
    try {
      const [summary, months] = await Promise.all([
        invoke('get_payroll_summary', { month: currentMonth }).catch(() => null),
        invoke('list_payroll_months').catch(() => []),
      ])
      setStats(summary)
      setRecentPayroll(months.slice(0, 5))
    } catch (e) { console.error(e) }
    finally { setLoading(false) }
  }

  const monthName = new Date().toLocaleString('en-IN', { month: 'long', year: 'numeric' })

  return (
    <div className="page">
      <div className="page-header">
        <div>
          <h1 className="page-title">Dashboard</h1>
          <p className="page-subtitle">{activeCompany?.name} · {monthName}</p>
        </div>
        <div className="page-header-actions">
          <button className="btn-primary" onClick={() => invoke('run_payroll', {
            input: { month: currentMonth, working_days: 26, attendance_overrides: [] }
          })}>
            ▶ Run Payroll for {monthName}
          </button>
        </div>
      </div>

      {/* KPI Cards */}
      <div className="kpi-grid">
        {[
          { label: 'Total Employees', value: stats?.employee_count ?? '—', icon: '👥', color: 'blue', sub: 'Active headcount' },
          { label: 'Gross Payroll', value: stats ? `₹${(stats.total_gross/100000).toFixed(1)}L` : '—', icon: '💰', color: 'green', sub: currentMonth },
          { label: 'Net Payout', value: stats ? `₹${(stats.total_net/100000).toFixed(1)}L` : '—', icon: '🏦', color: 'teal', sub: 'After deductions' },
          { label: 'PF Liability', value: stats ? `₹${Number(stats.total_pf_liability).toLocaleString('en-IN')}` : '—', icon: '🛡', color: 'amber', sub: 'Employer + Employee' },
        ].map(k => (
          <div key={k.label} className={`kpi-card kpi-card--${k.color}`}>
            <div className="kpi-icon">{k.icon}</div>
            <div className="kpi-content">
              <div className="kpi-value">{k.value}</div>
              <div className="kpi-label">{k.label}</div>
              <div className="kpi-sub">{k.sub}</div>
            </div>
          </div>
        ))}
      </div>

      {/* Two Column Layout */}
      <div className="dashboard-grid">
        {/* Recent Payroll Months */}
        <div className="dashboard-card">
          <div className="card-header">
            <h3>Payroll History</h3>
            <span className="card-badge">{recentPayroll.length} months</span>
          </div>
          {recentPayroll.length === 0 ? (
            <div className="empty-state">No payroll runs yet</div>
          ) : (
            <table className="mini-table">
              <thead><tr><th>Month</th><th>Employees</th><th>Net Pay</th><th>Status</th></tr></thead>
              <tbody>
                {recentPayroll.map(p => (
                  <tr key={p.month}>
                    <td>{p.month}</td>
                    <td>{p.employee_count}</td>
                    <td>₹{Number(p.total_net).toLocaleString('en-IN')}</td>
                    <td><span className={`status-badge ${p.status}`}>{p.status}</span></td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
        </div>

        {/* Quick Actions */}
        <div className="dashboard-card">
          <div className="card-header"><h3>Quick Actions</h3></div>
          <div className="quick-links">
            {[
              { label: 'Generate Salary Slips', icon: '📄', desc: 'PDF for all employees' },
              { label: 'PF ECR Challan', icon: '📋', desc: 'Upload-ready format' },
              { label: 'ESIC Return', icon: '🏥', desc: 'Monthly contribution' },
              { label: 'Backup Database', icon: '💾', desc: 'Timestamped backup', action: () => invoke('create_backup') },
              { label: 'PF Portal ↗', icon: '🔗', desc: 'epfindia.gov.in', action: () => invoke('open_pf_portal') },
              { label: 'ESIC Portal ↗', icon: '🔗', desc: 'esic.in', action: () => invoke('open_esic_portal') },
            ].map(qa => (
              <button key={qa.label} className="quick-link" onClick={qa.action}>
                <span className="ql-icon">{qa.icon}</span>
                <div className="ql-content">
                  <div className="ql-label">{qa.label}</div>
                  <div className="ql-desc">{qa.desc}</div>
                </div>
                <span className="ql-arrow">›</span>
              </button>
            ))}
          </div>
        </div>
      </div>

      {/* Compliance Alerts */}
      <div className="dashboard-card compliance-card">
        <div className="card-header">
          <h3>Compliance Calendar</h3>
          <span className="card-badge badge--warning">2 due soon</span>
        </div>
        <div className="compliance-list">
          {[
            { label: 'PF Challan', due: '15th of month', status: 'pending', color: 'amber' },
            { label: 'ESIC Contribution', due: '21st of month', status: 'pending', color: 'amber' },
            { label: 'Professional Tax', due: 'Last day', status: 'ok', color: 'green' },
            { label: 'TDS (24Q)', due: 'Quarterly', status: 'ok', color: 'green' },
          ].map(c => (
            <div key={c.label} className="compliance-item">
              <div className={`compliance-dot compliance-dot--${c.color}`} />
              <div className="compliance-name">{c.label}</div>
              <div className="compliance-due">Due: {c.due}</div>
              <div className={`compliance-status ${c.status}`}>{c.status === 'ok' ? '✓ Filed' : '⏳ Pending'}</div>
            </div>
          ))}
        </div>
      </div>
    </div>
  )
}
