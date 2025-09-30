'use client'

import { useState, useEffect } from 'react'
import { motion } from 'framer-motion'
import Link from 'next/link'
import { Award, Clock, CircleCheck as CheckCircle, TriangleAlert as AlertTriangle, TrendingUp, DollarSign, Users, Target, Star, Zap, BookOpen } from 'lucide-react'
import GlassCard from '@/components/GlassCard'
import GoldButton from '@/components/GoldButton'
import ReputationBadge from '@/components/ReputationBadge'
import ProgressBar from '@/components/ProgressBar'
import { useAuth, useProfile, useNotifications } from '@/state/hooks'
import { claimClient } from '@/services/claim'
import { financeClient } from '@/services/finance'
import { formatCurrency, formatDate } from '@/utils/formatters'

export default function AletheianDashboard() {
  const { user } = useAuth()
  const { aletheianProfile } = useProfile()
  const { showError } = useNotifications()
  const [assignedClaims, setAssignedClaims] = useState<any[]>([])
  const [availableClaims, setAvailableClaims] = useState<any[]>([])
  const [earnings, setEarnings] = useState(0)
  const [stats, setStats] = useState({
    totalProcessed: 0,
    pendingClaims: 0,
    completedThisWeek: 0,
    averageRating: 0
  })
  const [isLoading, setIsLoading] = useState(true)

  useEffect(() => {
    if (user && aletheianProfile) {
      loadDashboardData()
    }
  }, [user, aletheianProfile])

  const loadDashboardData = async () => {
    if (!user || !aletheianProfile) return

    try {
      setIsLoading(true)
      
      // Mock data for now - replace with actual canister calls
      const mockAssignedClaims = [
        {
          id: 'claim_assigned_1',
          content: 'Electric vehicles are better for the environment than gas cars',
          category: 'Environment',
          status: 'Assigned',
          created_at: BigInt(Date.now() * 1000000),
        },
        {
          id: 'claim_assigned_2',
          content: 'Artificial intelligence will replace most jobs by 2030',
          category: 'Technology',
          status: 'InProgress',
          created_at: BigInt((Date.now() - 86400000) * 1000000),
        }
      ]

      const mockAvailableClaims = [
        {
          id: 'claim_available_1',
          content: 'Drinking 8 glasses of water daily is necessary for health',
          category: 'Health',
          status: 'Submitted',
          created_at: BigInt(Date.now() * 1000000),
        },
        {
          id: 'claim_available_2',
          content: 'Bitcoin will reach $100,000 by end of 2024',
          category: 'Economics',
          status: 'Submitted',
          created_at: BigInt((Date.now() - 3600000) * 1000000),
        }
      ]
      
      setAssignedClaims(mockAssignedClaims)
      setAvailableClaims(mockAvailableClaims)
      setEarnings(2450.75) // Mock earnings
      
      // Calculate stats
      const stats = {
        totalProcessed: aletheianProfile.total_claims_processed,
        pendingClaims: mockAssignedClaims.filter(c => ['Assigned', 'InProgress'].includes(c.status)).length,
        completedThisWeek: 3, // Mock data
        averageRating: aletheianProfile.accuracy_rate
      }
      setStats(stats)
      
    } catch (error) {
      console.error('Failed to load dashboard data:', error)
      showError('Error', 'Failed to load dashboard data')
    } finally {
      setIsLoading(false)
    }
  }

  const isThisWeek = (date: Date) => {
    const now = new Date()
    const weekAgo = new Date(now.getTime() - 7 * 24 * 60 * 60 * 1000)
    return date >= weekAgo && date <= now
  }

  if (!aletheianProfile?.is_approved) {
    return (
      <div className="min-h-screen flex items-center justify-center bg-gradient-to-br from-indigo-50 to-purple-50">
        <div className="text-center">
          <motion.div
            initial={{ opacity: 0, scale: 0.9 }}
            animate={{ opacity: 1, scale: 1 }}
            transition={{ duration: 0.6 }}
          >
            <GlassCard className="p-8 max-w-md">
              <Clock className="h-16 w-16 text-yellow-500 mx-auto mb-4" />
              <h1 className="text-2xl font-bold text-gray-900 mb-4">Approval Pending</h1>
              <p className="text-gray-600 mb-6">
                Your Aletheian application is currently under review. You'll receive an email notification once approved.
              </p>
              <div className="space-y-3">
                <Link href="/aletheian/about" className="block">
                  <button className="w-full btn-secondary">
                    Learn More About Aletheians
                  </button>
                </Link>
                <Link href="/user/dashboard" className="block">
                  <button className="w-full bg-white border border-gray-300 text-gray-700 hover:bg-gray-50 font-semibold py-2 px-4 rounded-lg transition-colors">
                    Go to User Dashboard
                  </button>
                </Link>
              </div>
            </GlassCard>
          </motion.div>
        </div>
      </div>
    )
  }

  return (
    <div className="min-h-screen bg-gradient-to-br from-indigo-50 to-purple-50 p-6">
      <div className="max-w-7xl mx-auto">
        {/* Header */}
        <motion.div
          className="mb-8"
          initial={{ opacity: 0, y: 20 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.6 }}
        >
          <div className="flex items-center justify-between">
            <div>
              <h1 className="text-4xl font-bold text-gray-900 mb-2">
                Welcome back, {user?.email.split('@')[0]}!
              </h1>
              <div className="flex items-center space-x-4">
                <ReputationBadge 
                  rank={aletheianProfile.rank} 
                  score={aletheianProfile.reputation_score} 
                />
                <span className="text-gray-600">
                  {aletheianProfile.total_claims_processed} claims verified
                </span>
              </div>
            </div>
            <div className="text-right">
              <div className="text-2xl font-bold text-green-600">
                {formatCurrency(earnings)}
              </div>
              <div className="text-sm text-gray-600">Total Earnings</div>
            </div>
          </div>
        </motion.div>

        {/* Quick Actions */}
        <motion.div
          className="mb-8"
          initial={{ opacity: 0, y: 20 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.6, delay: 0.1 }}
        >
          <GlassCard className="p-6">
            <h2 className="text-xl font-semibold text-gray-900 mb-4">Quick Actions</h2>
            <div className="flex flex-wrap gap-4">
              <Link href="/aletheian/assigned-claims">
                <GoldButton className="flex items-center">
                  <Clock className="h-4 w-4 mr-2" />
                  View Assigned Claims ({assignedClaims.length})
                </GoldButton>
              </Link>
              
              <Link href="/aletheian/current-claim">
                <button className="btn-secondary flex items-center">
                  <Target className="h-4 w-4 mr-2" />
                  Continue Current Work
                </button>
              </Link>
              
              <Link href="/aletheian/finance">
                <button className="bg-white border border-gray-300 text-gray-700 hover:bg-gray-50 font-semibold py-2 px-4 rounded-lg transition-colors flex items-center">
                  <DollarSign className="h-4 w-4 mr-2" />
                  View Earnings
                </button>
              </Link>
            </div>
          </GlassCard>
        </motion.div>

        <div className="grid lg:grid-cols-3 gap-8">
          {/* Main Content */}
          <div className="lg:col-span-2 space-y-8">
            {/* Performance Overview */}
            <motion.div
              initial={{ opacity: 0, y: 20 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.6, delay: 0.2 }}
            >
              <GlassCard className="p-6">
                <h2 className="text-xl font-semibold text-gray-900 mb-6">Performance Overview</h2>
                <div className="grid md:grid-cols-4 gap-6">
                  <div className="text-center">
                    <div className="text-3xl font-bold text-primary-600 mb-2">
                      {stats.totalProcessed}
                    </div>
                    <div className="text-sm text-gray-600">Total Processed</div>
                  </div>
                  
                  <div className="text-center">
                    <div className="text-3xl font-bold text-yellow-600 mb-2">
                      {stats.pendingClaims}
                    </div>
                    <div className="text-sm text-gray-600">Pending</div>
                  </div>
                  
                  <div className="text-center">
                    <div className="text-3xl font-bold text-green-600 mb-2">
                      {stats.completedThisWeek}
                    </div>
                    <div className="text-sm text-gray-600">This Week</div>
                  </div>
                  
                  <div className="text-center">
                    <div className="text-3xl font-bold text-purple-600 mb-2">
                      {Math.round(stats.averageRating * 100)}%
                    </div>
                    <div className="text-sm text-gray-600">Accuracy</div>
                  </div>
                </div>
              </GlassCard>
            </motion.div>

            {/* Assigned Claims */}
            <motion.div
              initial={{ opacity: 0, y: 20 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.6, delay: 0.3 }}
            >
              <GlassCard className="p-6">
                <div className="flex items-center justify-between mb-6">
                  <h2 className="text-xl font-semibold text-gray-900">Current Assignments</h2>
                  <Link 
                    href="/aletheian/assigned-claims"
                    className="text-primary-600 hover:text-primary-700 text-sm font-medium"
                  >
                    View All
                  </Link>
                </div>
                
                {isLoading ? (
                  <div className="space-y-4">
                    {[...Array(3)].map((_, i) => (
                      <div key={i} className="animate-pulse">
                        <div className="h-20 bg-gray-200 rounded-lg"></div>
                      </div>
                    ))}
                  </div>
                ) : assignedClaims.length > 0 ? (
                  <div className="space-y-4">
                    {assignedClaims.map((claim) => (
                      <div
                        key={claim.id}
                        className="border border-gray-200 rounded-lg p-4 hover:border-primary-300 transition-colors cursor-pointer"
                        onClick={() => window.location.href = `/aletheian/current-claim?id=${claim.id}`}
                      >
                        <div className="flex items-start justify-between">
                          <div className="flex-1">
                            <h3 className="font-medium text-gray-900 mb-2">
                              {claim.content.substring(0, 100)}...
                            </h3>
                            <div className="flex items-center space-x-4 text-sm text-gray-600">
                              <span className="flex items-center">
                                <Clock className="h-4 w-4 mr-1" />
                                {formatDate(claim.created_at)}
                              </span>
                              <span className="px-2 py-1 bg-blue-100 text-blue-800 rounded-full text-xs">
                                {claim.category}
                              </span>
                              <span className={`px-2 py-1 rounded-full text-xs ${
                                claim.status === 'Assigned' ? 'bg-yellow-100 text-yellow-800' :
                                claim.status === 'InProgress' ? 'bg-blue-100 text-blue-800' :
                                'bg-green-100 text-green-800'
                              }`}>
                                {claim.status}
                              </span>
                            </div>
                          </div>
                        </div>
                      </div>
                    ))}
                  </div>
                ) : (
                  <div className="text-center py-8">
                    <div className="text-gray-400 mb-4">
                      <Target className="h-12 w-12 mx-auto" />
                    </div>
                    <h3 className="text-lg font-medium text-gray-900 mb-2">
                      No assigned claims
                    </h3>
                    <p className="text-gray-600 mb-4">
                      Check available claims to start fact-checking.
                    </p>
                  </div>
                )}
              </GlassCard>
            </motion.div>
          </div>

          {/* Sidebar */}
          <div className="space-y-8">
            {/* Reputation Progress */}
            <motion.div
              initial={{ opacity: 0, x: 20 }}
              animate={{ opacity: 1, x: 0 }}
              transition={{ duration: 0.6, delay: 0.4 }}
            >
              <GlassCard className="p-6">
                <div className="flex items-center mb-4">
                  <Star className="h-5 w-5 text-primary-600 mr-2" />
                  <h3 className="text-lg font-semibold text-gray-900">Reputation Progress</h3>
                </div>
                
                <div className="space-y-4">
                  <div>
                    <div className="flex justify-between items-center mb-2">
                      <span className="text-sm font-medium text-gray-700">Current Rank</span>
                      <span className="text-sm text-gray-600">{aletheianProfile.reputation_score.toFixed(1)} pts</span>
                    </div>
                    <ProgressBar
                      current={aletheianProfile.reputation_score % 200}
                      max={200}
                      showPercentage={false}
                      size="sm"
                      color="secondary"
                    />
                    <div className="text-xs text-gray-500 mt-1">
                      Next rank in {200 - (aletheianProfile.reputation_score % 200)} points
                    </div>
                  </div>
                  
                  <div className="grid grid-cols-2 gap-4 text-center">
                    <div>
                      <div className="text-2xl font-bold text-secondary-600">
                        {aletheianProfile.badges.length}
                      </div>
                      <div className="text-xs text-gray-600">Badges</div>
                    </div>
                    <div>
                      <div className="text-2xl font-bold text-green-600">
                        {aletheianProfile.warnings}
                      </div>
                      <div className="text-xs text-gray-600">Warnings</div>
                    </div>
                  </div>
                </div>
              </GlassCard>
            </motion.div>

            {/* Available Claims */}
            <motion.div
              initial={{ opacity: 0, x: 20 }}
              animate={{ opacity: 1, x: 0 }}
              transition={{ duration: 0.6, delay: 0.5 }}
            >
              <GlassCard className="p-6">
                <div className="flex items-center mb-4">
                  <Zap className="h-5 w-5 text-primary-600 mr-2" />
                  <h3 className="text-lg font-semibold text-gray-900">Available Claims</h3>
                </div>
                
                <div className="space-y-3">
                  {availableClaims.slice(0, 5).map((claim) => (
                    <div
                      key={claim.id}
                      className="p-3 border border-gray-200 rounded-lg hover:border-primary-300 transition-colors cursor-pointer"
                      onClick={() => window.location.href = `/aletheian/claim-details/${claim.id}`}
                    >
                      <p className="text-sm text-gray-900 mb-1">
                        {claim.content.substring(0, 60)}...
                      </p>
                      <div className="flex items-center justify-between text-xs text-gray-500">
                        <span>{claim.category}</span>
                        <span>{formatDate(claim.created_at)}</span>
                      </div>
                    </div>
                  ))}
                </div>
                
                <Link href="/aletheian/assigned-claims" className="block mt-4">
                  <button className="w-full btn-secondary text-sm">
                    View All Available Claims
                  </button>
                </Link>
              </GlassCard>
            </motion.div>

            {/* Recent Activity */}
            <motion.div
              initial={{ opacity: 0, x: 20 }}
              animate={{ opacity: 1, x: 0 }}
              transition={{ duration: 0.6, delay: 0.6 }}
            >
              <GlassCard className="p-6">
                <div className="flex items-center mb-4">
                  <TrendingUp className="h-5 w-5 text-primary-600 mr-2" />
                  <h3 className="text-lg font-semibold text-gray-900">Recent Activity</h3>
                </div>
                
                <div className="space-y-3">
                  {assignedClaims.slice(0, 3).map((claim, index) => (
                    <div key={claim.id} className="flex items-center text-sm">
                      <div className="flex-shrink-0 mr-3">
                        {claim.status === 'Completed' ? (
                          <CheckCircle className="h-4 w-4 text-green-500" />
                        ) : claim.status === 'InProgress' ? (
                          <Clock className="h-4 w-4 text-blue-500" />
                        ) : (
                          <AlertTriangle className="h-4 w-4 text-yellow-500" />
                        )}
                      </div>
                      <div className="flex-1">
                        <p className="text-gray-900 truncate">
                          {claim.content.substring(0, 40)}...
                        </p>
                        <p className="text-gray-500 text-xs">
                          {claim.status} • {formatDate(claim.created_at)}
                        </p>
                      </div>
                    </div>
                  ))}
                  
                  {assignedClaims.length === 0 && (
                    <p className="text-gray-500 text-sm text-center py-4">
                      No recent activity
                    </p>
                  )}
                </div>
              </GlassCard>
            </motion.div>
          </div>
        </div>
      </div>
    </div>
  )
}