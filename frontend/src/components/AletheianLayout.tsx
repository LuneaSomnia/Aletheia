'use client'

import { ReactNode } from 'react'
import Navigation from './Navigation'
import { useAuth, useAutoLoadUserData, useSessionValidation } from '@/state/hooks'

interface AletheianLayoutProps {
  children: ReactNode
}

export default function AletheianLayout({ children }: AletheianLayoutProps) {
  const { user, isAuthenticated } = useAuth()
  
  // Auto-load user data and validate session
  useAutoLoadUserData()
  useSessionValidation()

  if (!isAuthenticated || !user) {
    return (
      <div className="min-h-screen flex items-center justify-center">
        <div className="animate-spin rounded-full h-12 w-12 border-b-2 border-secondary-600"></div>
      </div>
    )
  }

  if (user.role !== 'Aletheian') {
    return (
      <div className="min-h-screen flex items-center justify-center">
        <div className="text-center">
          <h1 className="text-2xl font-bold text-gray-900 mb-4">Access Denied</h1>
          <p className="text-gray-600 mb-4">This area is only accessible to Aletheians.</p>
        </div>
      </div>
    )
  }

  return (
    <div className="min-h-screen bg-gradient-to-br from-indigo-50 to-purple-50">
      <Navigation userType="aletheian" />
      <main className="pt-20">
        {children}
      </main>
    </div>
  )
}