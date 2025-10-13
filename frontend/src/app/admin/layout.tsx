'use client'

import { ReactNode } from 'react'
import Link from 'next/link'
import { useAuth } from '@/state/hooks'

export default function AdminLayout({ children }: { children: ReactNode }) {
  const { user } = useAuth()

  if (!user || user.role !== 'Admin') {
    return (
      <div className="min-h-screen flex items-center justify-center">
        <div className="text-center">
          <h1 className="text-2xl font-bold text-gray-900 mb-4">Access Denied</h1>
          <p className="text-gray-600 mb-4">This area is only available to Admins.</p>
          <Link href="/login" className="btn-primary">Login</Link>
        </div>
      </div>
    )
  }

  return (
    <div className="min-h-screen bg-gradient-to-br from-slate-50 to-blue-50">
      <div className="max-w-7xl mx-auto p-6">
        <header className="mb-6 flex items-center justify-between">
          <h1 className="text-2xl font-bold text-gray-900">Aletheia Admin</h1>
          <nav className="flex gap-4 text-sm">
            <Link href="/admin/dashboard" className="text-primary-600 hover:text-primary-700">Dashboard</Link>
            <Link href="/aletheian/assigned-claims" className="text-gray-600 hover:text-gray-800">Aletheian</Link>
            <Link href="/user/dashboard" className="text-gray-600 hover:text-gray-800">User</Link>
          </nav>
        </header>
        {children}
      </div>
    </div>
  )
}


