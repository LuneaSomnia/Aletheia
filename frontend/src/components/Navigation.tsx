'use client'

import { useState } from 'react'
import { motion, AnimatePresence } from 'framer-motion'
import Link from 'next/link'
import { usePathname } from 'next/navigation'
import { Shield, Menu, X, Hop as Home, User, FileText, Clock, Archive, Settings, LogOut, Award, Target, BookOpen, DollarSign, TriangleAlert as AlertTriangle, Users } from 'lucide-react'
import { useAuth, useSidebar } from '@/state/hooks'

interface NavigationProps {
  userType?: 'user' | 'aletheian' | 'admin'
}

export default function Navigation({ userType = 'user' }: NavigationProps) {
  const { user, logout } = useAuth()
  const { sidebarOpen, toggleSidebar, closeSidebar } = useSidebar()
  const pathname = usePathname()

  const userNavItems = [
    { href: '/user/dashboard', label: 'Dashboard', icon: Home },
    { href: '/user/submit-claim', label: 'Submit Claim', icon: FileText },
    { href: '/user/ongoing-claims', label: 'Ongoing Claims', icon: Clock },
    { href: '/user/past-claims', label: 'Past Claims', icon: Archive },
    { href: '/user/gamified-learning-gym', label: 'Learning Gym', icon: BookOpen },
    { href: '/user/profile', label: 'Profile', icon: User },
    { href: '/user/settings', label: 'Settings', icon: Settings },
  ]

  const aletheianNavItems = [
    { href: '/aletheian/dashboard', label: 'Dashboard', icon: Home },
    { href: '/aletheian/assigned-claims', label: 'Assigned Claims', icon: Target },
    { href: '/aletheian/current-claim', label: 'Current Work', icon: FileText },
    { href: '/aletheian/escalation', label: 'Escalations', icon: AlertTriangle },
    { href: '/aletheian/finance', label: 'Earnings', icon: DollarSign },
    { href: '/aletheian/profile', label: 'Profile', icon: User },
    { href: '/aletheian/settings', label: 'Settings', icon: Settings },
  ]

  const adminNavItems = [
    { href: '/admin/dashboard', label: 'Dashboard', icon: Home },
    { href: '/admin/users', label: 'Users', icon: Users },
    { href: '/admin/aletheians', label: 'Aletheians', icon: Award },
    { href: '/admin/claims', label: 'Claims', icon: FileText },
    { href: '/admin/escalations', label: 'Escalations', icon: AlertTriangle },
    { href: '/admin/settings', label: 'Settings', icon: Settings },
  ]

  const getNavItems = () => {
    switch (userType) {
      case 'aletheian':
        return aletheianNavItems
      case 'admin':
        return adminNavItems
      default:
        return userNavItems
    }
  }

  const navItems = getNavItems()

  const handleLogout = async () => {
    await logout()
    window.location.href = '/'
  }

  return (
    <>
      {/* Desktop Navigation */}
      <nav className="hidden lg:flex liquid-glass fixed top-0 left-0 right-0 z-50 px-6 py-4">
        <div className="max-w-7xl mx-auto w-full flex items-center justify-between">
          <Link href="/" className="flex items-center space-x-2">
            <Shield className="h-8 w-8 text-primary-600" />
            <span className="text-2xl font-bold gradient-text">Aletheia</span>
          </Link>
          
          <div className="flex items-center space-x-6">
            {navItems.slice(0, 4).map((item) => (
              <Link
                key={item.href}
                href={item.href}
                className={`flex items-center space-x-2 px-3 py-2 rounded-lg transition-colors ${
                  pathname === item.href
                    ? 'bg-primary-100 text-primary-700'
                    : 'text-gray-700 hover:text-primary-600'
                }`}
              >
                <item.icon className="h-4 w-4" />
                <span className="text-sm font-medium">{item.label}</span>
              </Link>
            ))}
          </div>

          <div className="flex items-center space-x-4">
            <Link href={`/${userType}/profile`} className="text-gray-700 hover:text-primary-600">
              <User className="h-5 w-5" />
            </Link>
            <button
              onClick={handleLogout}
              className="text-gray-700 hover:text-red-600 transition-colors"
            >
              <LogOut className="h-5 w-5" />
            </button>
          </div>
        </div>
      </nav>

      {/* Mobile Navigation */}
      <div className="lg:hidden">
        {/* Mobile Header */}
        <nav className="liquid-glass fixed top-0 left-0 right-0 z-50 px-6 py-4">
          <div className="flex items-center justify-between">
            <Link href="/" className="flex items-center space-x-2">
              <Shield className="h-8 w-8 text-primary-600" />
              <span className="text-2xl font-bold gradient-text">Aletheia</span>
            </Link>
            
            <button
              onClick={toggleSidebar}
              className="p-2 text-gray-700 hover:text-primary-600"
            >
              <Menu className="h-6 w-6" />
            </button>
          </div>
        </nav>

        {/* Mobile Sidebar */}
        <AnimatePresence>
          {sidebarOpen && (
            <>
              <motion.div
                className="fixed inset-0 bg-black bg-opacity-50 z-40"
                initial={{ opacity: 0 }}
                animate={{ opacity: 1 }}
                exit={{ opacity: 0 }}
                onClick={closeSidebar}
              />
              <motion.div
                className="fixed top-0 right-0 h-full w-80 liquid-glass z-50 p-6"
                initial={{ x: '100%' }}
                animate={{ x: 0 }}
                exit={{ x: '100%' }}
                transition={{ type: 'spring', damping: 20 }}
              >
                <div className="flex items-center justify-between mb-8">
                  <div className="flex items-center space-x-2">
                    <Shield className="h-6 w-6 text-primary-600" />
                    <span className="text-xl font-bold gradient-text">Aletheia</span>
                  </div>
                  <button
                    onClick={closeSidebar}
                    className="p-2 text-gray-700 hover:text-primary-600"
                  >
                    <X className="h-6 w-6" />
                  </button>
                </div>

                <div className="space-y-2">
                  {navItems.map((item) => (
                    <Link
                      key={item.href}
                      href={item.href}
                      onClick={closeSidebar}
                      className={`flex items-center space-x-3 px-4 py-3 rounded-lg transition-colors ${
                        pathname === item.href
                          ? 'bg-primary-100 text-primary-700'
                          : 'text-gray-700 hover:bg-gray-100'
                      }`}
                    >
                      <item.icon className="h-5 w-5" />
                      <span className="font-medium">{item.label}</span>
                    </Link>
                  ))}
                </div>

                <div className="absolute bottom-6 left-6 right-6">
                  <button
                    onClick={handleLogout}
                    className="w-full flex items-center justify-center space-x-2 px-4 py-3 bg-red-50 text-red-600 rounded-lg hover:bg-red-100 transition-colors"
                  >
                    <LogOut className="h-5 w-5" />
                    <span className="font-medium">Logout</span>
                  </button>
                </div>
              </motion.div>
            </>
          )}
        </AnimatePresence>
      </div>
    </>
  )
}