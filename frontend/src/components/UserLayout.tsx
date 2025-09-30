'use client'

import { ReactNode } from 'react'
import Navigation from './Navigation'
import { useAuth, useAutoLoadUserData, useSessionValidation } from '@/state/hooks'

interface UserLayoutProps {
  children: ReactNode
}

export default function UserLayout({ children }: UserLayoutProps) {
  const { user, isAuthenticated } = useAuth()
  
  // Auto-load user data and validate session
  useAutoLoadUserData()
  useSessionValidation()

  if (!isAuthenticated || !user) {
    return (
      <div className="min-h-screen flex items-center justify-center">
        <div className="animate-spin rounded-full h-12 w-12 border-b-2 border-primary-600"></div>
      </div>
    )
  }

  return (
    <div className="min-h-screen">
      <Navigation userType="user" />
      <main className="pt-20">
        {children}
      </main>
    </div>
  )
}