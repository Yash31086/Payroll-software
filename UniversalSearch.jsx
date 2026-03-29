// src/components/UniversalSearch.jsx
// Command-bar powered by SQLite FTS5 — sub-10ms search latency

import React, { useState, useEffect, useRef, useCallback } from 'react'
import { invoke } from '@tauri-apps/api/core'

const CATEGORY_ICONS = {
  employee: '👤',
  company: '🏢',
  payroll: '💰',
  document: '📄',
}

export default function UniversalSearch({ onClose }) {
  const [query, setQuery] = useState('')
  const [results, setResults] = useState([])
  const [loading, setLoading] = useState(false)
  const [selectedIdx, setSelectedIdx] = useState(0)
  const inputRef = useRef(null)
  const debounceRef = useRef(null)

  useEffect(() => {
    inputRef.current?.focus()
  }, [])

  // Debounced FTS5 search — 80ms debounce for real-time feel
  const search = useCallback(async (q) => {
    if (!q.trim()) { setResults([]); return }
    setLoading(true)
    try {
      const hits = await invoke('universal_search', { query: q })
      setResults(hits)
      setSelectedIdx(0)
    } catch (e) {
      console.error('Search error:', e)
    } finally {
      setLoading(false)
    }
  }, [])

  const handleInput = (e) => {
    const q = e.target.value
    setQuery(q)
    clearTimeout(debounceRef.current)
    debounceRef.current = setTimeout(() => search(q), 80)
  }

  const handleKeyDown = (e) => {
    if (e.key === 'Escape') { onClose(); return }
    if (e.key === 'ArrowDown') { e.preventDefault(); setSelectedIdx(i => Math.min(i + 1, results.length - 1)) }
    if (e.key === 'ArrowUp') { e.preventDefault(); setSelectedIdx(i => Math.max(i - 1, 0)) }
    if (e.key === 'Enter' && results[selectedIdx]) { handleSelect(results[selectedIdx]) }
  }

  const handleSelect = (result) => {
    // Navigate to the relevant page
    console.log('Selected:', result)
    onClose()
  }

  // Quick-action shortcuts
  const quickActions = [
    { label: 'New Employee', icon: '➕', action: () => {} },
    { label: 'Run Payroll', icon: '▶', action: () => {} },
    { label: 'PF Portal', icon: '🔗', action: () => invoke('open_pf_portal') },
    { label: 'ESIC Portal', icon: '🔗', action: () => invoke('open_esic_portal') },
  ]

  return (
    <div className="search-overlay" onClick={(e) => e.target === e.currentTarget && onClose()}>
      <div className="search-modal">
        {/* Input */}
        <div className="search-input-row">
          <svg className="search-icon" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
            <circle cx="11" cy="11" r="8"/><path d="m21 21-4.35-4.35"/>
          </svg>
          <input
            ref={inputRef}
            className="search-input"
            placeholder="Search employees, UAN, Aadhar, department..."
            value={query}
            onChange={handleInput}
            onKeyDown={handleKeyDown}
            spellCheck={false}
          />
          {loading && <div className="search-spinner" />}
          <kbd className="search-esc" onClick={onClose}>ESC</kbd>
        </div>

        <div className="search-body">
          {/* Results */}
          {results.length > 0 ? (
            <div className="search-results">
              <div className="search-section-label">Results ({results.length})</div>
              {results.map((r, i) => (
                <div
                  key={r.id}
                  className={`search-result-item ${i === selectedIdx ? 'selected' : ''}`}
                  onClick={() => handleSelect(r)}
                  onMouseEnter={() => setSelectedIdx(i)}
                >
                  <div className="result-icon">{CATEGORY_ICONS[r.kind] || '🔍'}</div>
                  <div className="result-content">
                    <div className="result-title" dangerouslySetInnerHTML={{
                      __html: highlightMatch(r.title, query)
                    }} />
                    <div className="result-subtitle">{r.subtitle}</div>
                  </div>
                  <div className="result-meta">{r.meta}</div>
                  <div className="result-arrow">→</div>
                </div>
              ))}
            </div>
          ) : query.trim() ? (
            <div className="search-empty">
              <div className="search-empty-icon">🔍</div>
              <div>No results for "<strong>{query}</strong>"</div>
              <div className="search-empty-sub">Try searching by name, UAN, Aadhar, or employee code</div>
            </div>
          ) : (
            /* Quick Actions — shown when no query */
            <div className="search-quick">
              <div className="search-section-label">Quick Actions</div>
              <div className="quick-actions-grid">
                {quickActions.map((qa, i) => (
                  <button key={i} className="quick-action" onClick={qa.action}>
                    <span className="quick-icon">{qa.icon}</span>
                    <span>{qa.label}</span>
                  </button>
                ))}
              </div>
              <div className="search-section-label" style={{ marginTop: 16 }}>Search Tips</div>
              <div className="search-tips">
                <span className="tip">Search by <strong>name</strong> or <strong>emp code</strong></span>
                <span className="tip">Use <strong>UAN number</strong> for PF queries</span>
                <span className="tip">Search <strong>Aadhar</strong> or <strong>PAN</strong></span>
              </div>
            </div>
          )}
        </div>

        {/* Footer */}
        <div className="search-footer">
          <span><kbd>↑</kbd><kbd>↓</kbd> Navigate</span>
          <span><kbd>↵</kbd> Select</span>
          <span><kbd>ESC</kbd> Close</span>
          <span className="search-powered">Powered by FTS5</span>
        </div>
      </div>
    </div>
  )
}

// Highlight matched characters
function highlightMatch(text, query) {
  if (!query.trim()) return text
  const regex = new RegExp(`(${query.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')})`, 'gi')
  return text.replace(regex, '<mark>$1</mark>')
}
