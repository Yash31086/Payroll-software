// tailwind.config.js
/** @type {import('tailwindcss').Config} */
export default {
  content: ['./src/**/*.{js,jsx,ts,tsx}', './index.html'],
  theme: {
    extend: {
      colors: {
        // Payroll Engine Design Tokens
        bg: {
          base:     '#0c0e14',
          surface:  '#111420',
          elevated: '#161928',
          border:   '#1e2235',
          hover:    '#1a1f33',
        },
        accent: {
          DEFAULT: '#6366f1',
          hover:   '#818cf8',
          dim:     'rgba(99,102,241,0.15)',
        },
        success: '#22c55e',
        warning: '#f59e0b',
        danger:  '#ef4444',
        teal:    '#14b8a6',
        purple:  '#a855f7',
      },
      fontFamily: {
        ui:   ['DM Sans', 'system-ui', 'sans-serif'],
        mono: ['Space Mono', 'monospace'],
      },
      borderRadius: {
        sm: '4px',
        md: '8px',
        lg: '12px',
        xl: '16px',
        '2xl': '20px',
      },
      animation: {
        'slide-down': 'slideDown 0.15s ease-out',
        'slide-up':   'slideUp 0.2s ease-out',
        'spin-fast':  'spin 0.7s linear infinite',
      },
    },
  },
  plugins: [],
}
