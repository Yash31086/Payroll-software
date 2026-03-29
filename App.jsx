// src/App.jsx — Root Application Shell
import React, { useState, useEffect, createContext, useContext } from 'react'
import { invoke } from '@tauri-apps/api/core'
import Dashboard from './pages/Dashboard'
import Employees from './pages/Employees'
import Payroll from './pages/Payroll'
import Reports from './pages/Reports'
import Settings from './pages/Settings'
import CompanySelector from './components/CompanySelector'
import UniversalSearch from './components/UniversalSearch'
import Sidebar from './components/Sidebar'

// ─── Global App Context ───────────────────────────────────────────────────
export const AppContext = createContext(null)
export const useApp = () => useContext(AppContext)

export default function App() {
  const [activeCompany, setActiveCompany] = useState(null)
  const [companies, setCompanies] = useState([])
  const [activePage, setActivePage] = useState('dashboard')
  const [searchOpen, setSearchOpen] = useState(false)
  const [notification, setNotification] = useState(null)

  useEffect(() => {
    loadCompanies()
    // Global keyboard shortcut: Cmd/Ctrl+K → Search
    const handler = (e) => {
      if ((e.metaKey || e.ctrlKey) && e.key === 'k') {
        e.preventDefault()
        setSearchOpen(true)
      }
    }
    window.addEventListener('keydown', handler)
    return () => window.removeEventListener('keydown', handler)
  }, [])

  const loadCompanies = async () => {
    try {
      const list = await invoke('list_companies')
      setCompanies(list)
      if (list.length > 0 && !activeCompany) {
        await switchCompany(list[0])
      }
    } catch (e) {
      console.error('Failed to load companies:', e)
    }
  }

  const switchCompany = async (company) => {
    await invoke('switch_company', { companyId: company.id })
    setActiveCompany(company)
  }

  const notify = (msg, type = 'success') => {
    setNotification({ msg, type })
    setTimeout(() => setNotification(null), 3500)
  }

  const pages = { dashboard: Dashboard, employees: Employees, payroll: Payroll, reports: Reports, settings: Settings }
  const PageComponent = pages[activePage] || Dashboard

  return (
    <AppContext.Provider value={{ activeCompany, companies, switchCompany, loadCompanies, notify }}>
      <div className="app-shell">
        {/* Notification Toast */}
        {notification && (
          <div className={`toast toast--${notification.type}`}>
            <span className="toast-icon">{notification.type === 'success' ? '✓' : '⚠'}</span>
            {notification.msg}
          </div>
        )}

        {/* Universal Search Modal */}
        {searchOpen && <UniversalSearch onClose={() => setSearchOpen(false)} />}

        {/* Sidebar Navigation */}
        <Sidebar activePage={activePage} onNavigate={setActivePage} />

        {/* Main Content Area */}
        <div className="main-area">
          {/* Top Bar */}
          <header className="topbar">
            <CompanySelector />
            <button className="search-trigger" onClick={() => setSearchOpen(true)}>
              <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
                <circle cx="11" cy="11" r="8"/><path d="m21 21-4.35-4.35"/>
              </svg>
              <span>Search anything...</span>
              <kbd>⌘K</kbd>
            </button>
            <div className="topbar-actions">
              <button className="btn-portal" onClick={() => invoke('open_pf_portal')}>
                PF Portal ↗
              </button>
              <button className="btn-portal" onClick={() => invoke('open_esic_portal')}>
                ESIC Portal ↗
              </button>
            </div>
          </header>

          {/* Page Content */}
          <main className="page-content">
            {activeCompany ? (
              <PageComponent />
            ) : (
              <div className="no-company">
                <div className="no-company-icon">🏢</div>
                <h2>No Company Selected</h2>
                <p>Create or select a company to begin.</p>
                <button className="btn-primary" onClick={() => setActivePage('settings')}>
                  Add Company
                </button>
              </div>
            )}
          </main>
        </div>
      </div>
    </AppContext.Provider>
  )
}
