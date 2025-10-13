'use client'

import { useEffect, useState } from 'react'
import { motion } from 'framer-motion'
import Link from 'next/link'
import { Users, ShieldCheck, Bell, AlertTriangle, Activity } from 'lucide-react'
import GlassCard from '@/components/GlassCard'
import { useAuth, useNotifications } from '@/state/hooks'

export default function AdminDashboardPage() {
  const { user } = useAuth()
  const { showError } = useNotifications()
  const [stats, setStats] = useState({
    users: 0,
    aletheians: 0,
    pending_escalations: 0,
    warnings_today: 0,
  })

  useEffect(() => {
    // TODO: wire to admin canister once available
    setStats({ users: 1200, aletheians: 73, pending_escalations: 2, warnings_today: 1 })
  }, [])

  return (
    <div>
      <motion.div
        className="mb-8"
        initial={{ opacity: 0, y: 20 }}
        animate={{ opacity: 1, y: 0 }}
        transition={{ duration: 0.6 }}
      >
        <h2 className="text-3xl font-bold text-gray-900 mb-2">Admin Dashboard</h2>
        <p className="text-gray-600">Monitor platform status and manage Aletheians</p>
      </motion.div>

      <div className="grid md:grid-cols-4 gap-6 mb-8">
        <GlassCard className="p-6 text-center">
          <div className="mx-auto mb-2 w-10 h-10 rounded-full bg-blue-100 flex items-center justify-center">
            <Users className="h-5 w-5 text-blue-600" />
          </div>
          <div className="text-2xl font-bold text-gray-900">{stats.users}</div>
          <div className="text-sm text-gray-600">Total Users</div>
        </GlassCard>
        <GlassCard className="p-6 text-center">
          <div className="mx-auto mb-2 w-10 h-10 rounded-full bg-purple-100 flex items-center justify-center">
            <ShieldCheck className="h-5 w-5 text-purple-600" />
          </div>
          <div className="text-2xl font-bold text-gray-900">{stats.aletheians}</div>
          <div className="text-sm text-gray-600">Aletheians</div>
        </GlassCard>
        <GlassCard className="p-6 text-center">
          <div className="mx-auto mb-2 w-10 h-10 rounded-full bg-yellow-100 flex items-center justify-center">
            <AlertTriangle className="h-5 w-5 text-yellow-600" />
          </div>
          <div className="text-2xl font-bold text-gray-900">{stats.pending_escalations}</div>
          <div className="text-sm text-gray-600">Pending Escalations</div>
        </GlassCard>
        <GlassCard className="p-6 text-center">
          <div className="mx-auto mb-2 w-10 h-10 rounded-full bg-red-100 flex items-center justify-center">
            <Bell className="h-5 w-5 text-red-600" />
          </div>
          <div className="text-2xl font-bold text-gray-900">{stats.warnings_today}</div>
          <div className="text-sm text-gray-600">Warnings Today</div>
        </GlassCard>
      </div>

      <div className="grid lg:grid-cols-2 gap-8">
        <GlassCard className="p-6">
          <div className="flex items-center justify-between mb-4">
            <h3 className="text-lg font-semibold text-gray-900">Aletheian Management</h3>
            <Link href="#" className="text-primary-600 hover:text-primary-700 text-sm">View All</Link>
          </div>
          <div className="text-sm text-gray-600">
            Promote/demote ranks, grant badges, suspend accounts beyond 5 warnings.
          </div>
        </GlassCard>

        <GlassCard className="p-6">
          <div className="flex items-center justify-between mb-4">
            <h3 className="text-lg font-semibold text-gray-900">Escalations</h3>
            <Link href="#" className="text-primary-600 hover:text-primary-700 text-sm">Review</Link>
          </div>
          <div className="text-sm text-gray-600">
            Resolve mini/major escalations; timer pauses resume per backend.
          </div>
        </GlassCard>
      </div>
    </div>
  )
}


