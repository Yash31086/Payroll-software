// src/components/Sidebar.jsx
import React from 'react'

const NAV = [
  { id: 'dashboard', icon: '◈', label: 'Dashboard' },
  { id: 'employees', icon: '◉', label: 'Employees' },
  { id: 'payroll', icon: '◆', label: 'Payroll' },
  { id: 'reports', icon: '▤', label: 'Reports' },
]

const NAV_BOTTOM = [
  { id: 'settings', icon: '⊙', label: 'Settings' },
]

export default function Sidebar({ activePage, onNavigate }) {
  return (
    <aside className="sidebar">
      {/* Logo */}
      <div className="sidebar-logo">
        <div className="sidebar-logo-mark">₹</div>
        <div>
          <div className="sidebar-logo-text">PayrollOS</div>
          <div className="sidebar-logo-sub">Enterprise Edition</div>
        </div>
      </div>

      {/* Navigation */}
      <nav className="sidebar-nav">
        <div className="nav-section-label">Workspace</div>
        {NAV.map(n => (
          <button
            key={n.id}
            className={`nav-item ${activePage === n.id ? 'active' : ''}`}
            onClick={() => onNavigate(n.id)}
          >
            <span className="nav-icon">{n.icon}</span>
            {n.label}
          </button>
        ))}
      </nav>

      {/* Footer */}
      <div className="sidebar-footer">
        {NAV_BOTTOM.map(n => (
          <button
            key={n.id}
            className={`nav-item ${activePage === n.id ? 'active' : ''}`}
            onClick={() => onNavigate(n.id)}
          >
            <span className="nav-icon">{n.icon}</span>
            {n.label}
          </button>
        ))}
        <div style={{ fontSize: '10px', color: 'var(--text-muted)', textAlign: 'center', marginTop: '8px', fontFamily: 'var(--font-mono)' }}>
          v1.0.0 · SQLite FTS5
        </div>
      </div>
    </aside>
  )
}
