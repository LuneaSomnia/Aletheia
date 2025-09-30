'use client'

import { useState, useEffect } from 'react'
import { motion } from 'framer-motion'
import Link from 'next/link'
import { Plus, Clock, CircleCheck as CheckCircle, TriangleAlert as AlertTriangle, TrendingUp, Award, Target, BookOpen, Zap, Star } from 'lucide-react'
import GlassCard from '@/components/GlassCard'
import GoldButton from '@/components/GoldButton'
import ClaimRecord from '@/components/ClaimRecord'
import ProgressBar from '@/components/ProgressBar'
import { useAuth, useProfile, useNotifications } from '@/state/hooks'
import { claimClient } from '@/services/claim'
import { formatXP, getXPForNextLevel } from '@/utils/formatters'

export default function UserDashboard() {
  const { user } = useAuth()
  const { userProgress } = useProfile()
  const { showError } = useNotifications()
  const [recentClaims, setRecentClaims] = useState<any[]>([])
  const [stats, setStats] = useState({
    totalClaims: 0,
    pendingClaims: 0,
    completedClaims: 0,
    escalatedClaims: 0
  })
  const [isLoading, setIsLoading] = useState(true)

  useEffect(() => {
    if (user) {
      loadDashboardData()
    }
  }, [user])

  const loadDashboardData = async () => {
    if (!user) return

    try {
      setIsLoading(true)
      
      // Mock data for now - replace with actual canister calls
      const mockClaims = [
        {
          id: 'claim_1',
          user_id: user.id,
          content: 'Climate change is primarily caused by human activities',
          category: 'Environment',
          status: 'Completed',
          created_at: BigInt(Date.now() * 1000000),
          flagged: false,
          version: 1,
          media_urls: [],
          verdict: {
            id: 'verdict_1',
            claim_id: 'claim_1',
            aletheian_id: 'aletheian_1',
            category: 'True',
            confidence_score: 0.92,
            evidence: [],
            summary: 'Scientific consensus confirms human activities are the primary driver of climate change.'
            ,
            reasoning: 'Multiple peer-reviewed studies confirm this.',
            created_at: BigInt(Date.now() * 1000000),
            version: 1,
            flagged: false
          }
        },
        {
          id: 'claim_2',
          user_id: user.id,
          content: 'Vaccines cause autism in children',
          category: 'Health',
          status: 'InProgress',
          created_at: BigInt((Date.now() - 86400000) * 1000000),
          flagged: false,
          version: 1,
          media_urls: [],
        },
        {
          id: 'claim_3',
          user_id: user.id,
          content: 'The Earth is flat according to recent studies',
          category: 'Science',
          status: 'Assigned',
          created_at: BigInt((Date.now() - 172800000) * 1000000),
          flagged: false,
          version: 1,
          media_urls: [],
        }
      ]
      
      setRecentClaims(mockClaims)
      
      // Calculate stats
      const stats = {
        totalClaims: mockClaims.length,
        pendingClaims: mockClaims.filter(c => ['Submitted', 'Assigned', 'InProgress'].includes(c.status)).length,
        completedClaims: mockClaims.filter(c => c.status === 'Completed').length,
        escalatedClaims: mockClaims.filter(c => c.status === 'Escalated').length
      }
      setStats(stats)
      
    } catch (error) {
      console.error('Failed to load dashboard data:', error)
      showError('Error', 'Failed to load dashboard data')
    } finally {
      setIsLoading(false)
    }
  }

  const nextLevelXP = getXPForNextLevel(userProgress?.total_xp || 0)
  const currentLevelProgress = userProgress ? 
    ((userProgress.total_xp % 1000) / 1000) * 100 : 0

  return (
    <div className="min-h-screen bg-gradient-to-br from-slate-50 to-blue-50 p-6">
      <div className="max-w-7xl mx-auto">
        {/* Header */}
        <motion.div
          className="mb-8"
          initial={{ opacity: 0, y: 20 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.6 }}
        >
          <h1 className="text-4xl font-bold text-gray-900 mb-2">
            Welcome back, {user?.email.split('@')[0]}!
          </h1>
          <p className="text-gray-600">
            Track your fact-checking journey and submit new claims for verification.
          </p>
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
              <Link href="/user/submit-claim">
                <GoldButton className="flex items-center">
                  <Plus className="h-4 w-4 mr-2" />
                  Submit New Claim
                </GoldButton>
              </Link>
              
              <Link href="/user/gamified-learning-gym">
                <button className="btn-secondary flex items-center">
                  <BookOpen className="h-4 w-4 mr-2" />
                  Learning Gym
                </button>
              </Link>
              
              <Link href="/user/ongoing-claims">
                <button className="bg-white border border-gray-300 text-gray-700 hover:bg-gray-50 font-semibold py-2 px-4 rounded-lg transition-colors flex items-center">
                  <Clock className="h-4 w-4 mr-2" />
                  View All Claims
                </button>
              </Link>
            </div>
          </GlassCard>
        </motion.div>

        <div className="grid lg:grid-cols-3 gap-8">
          {/* Main Content */}
          <div className="lg:col-span-2 space-y-8">
            {/* Stats Overview */}
            <motion.div
              initial={{ opacity: 0, y: 20 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.6, delay: 0.2 }}
            >
              <GlassCard className="p-6">
                <h2 className="text-xl font-semibold text-gray-900 mb-6">Your Statistics</h2>
                <div className="grid md:grid-cols-4 gap-6">
                  <div className="text-center">
                    <div className="text-3xl font-bold text-primary-600 mb-2">
                      {stats.totalClaims}
                    </div>
                    <div className="text-sm text-gray-600">Total Claims</div>
                  </div>
                  
                  <div className="text-center">
                    <div className="text-3xl font-bold text-yellow-600 mb-2">
                      {stats.pendingClaims}
                    </div>
                    <div className="text-sm text-gray-600">Pending</div>
                  </div>
                  
                  <div className="text-center">
                    <div className="text-3xl font-bold text-green-600 mb-2">
                      {stats.completedClaims}
                    </div>
                    <div className="text-sm text-gray-600">Completed</div>
                  </div>
                  
                  <div className="text-center">
                    <div className="text-3xl font-bold text-red-600 mb-2">
                      {stats.escalatedClaims}
                    </div>
                    <div className="text-sm text-gray-600">Escalated</div>
                  </div>
                </div>
              </GlassCard>
            </motion.div>

            {/* Recent Claims */}
            <motion.div
              initial={{ opacity: 0, y: 20 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.6, delay: 0.3 }}
            >
              <GlassCard className="p-6">
                <div className="flex items-center justify-between mb-6">
                  <h2 className="text-xl font-semibold text-gray-900">Recent Claims</h2>
                  <Link 
                    href="/user/ongoing-claims"
                    className="text-primary-600 hover:text-primary-700 text-sm font-medium"
                  >
                    View All
                  </Link>
                </div>
                
                {isLoading ? (
                  <div className="space-y-4">
                    {[...Array(3)].map((_, i) => (
                      <div key={i} className="animate-pulse">
                        <div className="h-24 bg-gray-200 rounded-lg"></div>
                      </div>
                    ))}
                  </div>
                ) : recentClaims.length > 0 ? (
                  <div className="space-y-4">
                    {recentClaims.map((claim) => (
                      <ClaimRecord
                        key={claim.id}
                        claim={claim}
                        compact={true}
                        onClick={() => {
                          window.location.href = `/user/claim-details/${claim.id}`
                        }}
                      />
                    ))}
                  </div>
                ) : (
                  <div className="text-center py-8">
                    <div className="text-gray-400 mb-4">
                      <Target className="h-12 w-12 mx-auto" />
                    </div>
                    <h3 className="text-lg font-medium text-gray-900 mb-2">
                      No claims yet
                    </h3>
                    <p className="text-gray-600 mb-4">
                      Submit your first claim to get started with fact-checking.
                    </p>
                    <Link href="/user/submit-claim">
                      <GoldButton>
                        <Plus className="h-4 w-4 mr-2" />
                        Submit Your First Claim
                      </GoldButton>
                    </Link>
                  </div>
                )}
              </GlassCard>
            </motion.div>
          </div>

          {/* Sidebar */}
          <div className="space-y-8">
            {/* Learning Progress */}
            <motion.div
              initial={{ opacity: 0, x: 20 }}
              animate={{ opacity: 1, x: 0 }}
              transition={{ duration: 0.6, delay: 0.4 }}
            >
              <GlassCard className="p-6">
                <div className="flex items-center mb-4">
                  <Award className="h-5 w-5 text-primary-600 mr-2" />
                  <h3 className="text-lg font-semibold text-gray-900">Learning Progress</h3>
                </div>
                
                <div className="space-y-4">
                  <div>
                    <div className="flex justify-between items-center mb-2">
                      <span className="text-sm font-medium text-gray-700">Level {userProgress?.level || 1}</span>
                      <span className="text-sm text-gray-600">{formatXP(userProgress?.total_xp || 0)}</span>
                    </div>
                    <ProgressBar
                      current={currentLevelProgress}
                      max={100}
                      showPercentage={false}
                      size="sm"
                    />
                    <div className="text-xs text-gray-500 mt-1">
                      {nextLevelXP > 0 ? `${nextLevelXP} XP to next level` : 'Max level reached!'}
                    </div>
                  </div>
                  
                  <div className="grid grid-cols-2 gap-4 text-center">
                    <div>
                      <div className="text-2xl font-bold text-secondary-600">
                        {userProgress?.completed_scenarios.length || 0}
                      </div>
                      <div className="text-xs text-gray-600">Scenarios</div>
                    </div>
                    <div>
                      <div className="text-2xl font-bold text-green-600">
                        {userProgress?.current_streak || 0}
                      </div>
                      <div className="text-xs text-gray-600">Streak</div>
                    </div>
                  </div>
                </div>
                
                <Link href="/user/gamified-learning-gym" className="block mt-4">
                  <button className="w-full btn-secondary text-sm">
                    Continue Learning
                  </button>
                </Link>
              </GlassCard>
            </motion.div>

            {/* Recent Activity */}
            <motion.div
              initial={{ opacity: 0, x: 20 }}
              animate={{ opacity: 1, x: 0 }}
              transition={{ duration: 0.6, delay: 0.5 }}
            >
              <GlassCard className="p-6">
                <div className="flex items-center mb-4">
                  <TrendingUp className="h-5 w-5 text-primary-600 mr-2" />
                  <h3 className="text-lg font-semibold text-gray-900">Recent Activity</h3>
                </div>
                
                <div className="space-y-3">
                  {recentClaims.slice(0, 3).map((claim, index) => (
                    <div key={claim.id} className="flex items-center text-sm">
                      <div className="flex-shrink-0 mr-3">
                        {claim.status === 'Completed' ? (
                          <CheckCircle className="h-4 w-4 text-green-500" />
                        ) : claim.status === 'Escalated' ? (
                          <AlertTriangle className="h-4 w-4 text-red-500" />
                        ) : (
                          <Clock className="h-4 w-4 text-yellow-500" />
                        )}
                      </div>
                      <div className="flex-1">
                        <p className="text-gray-900 truncate">
                          {claim.content.substring(0, 40)}...
                        </p>
                        <p className="text-gray-500 text-xs">
                          {claim.status} • {new Date(Number(claim.created_at) / 1000000).toLocaleDateString()}
                        </p>
                      </div>
                    </div>
                  ))}
                  
                  {recentClaims.length === 0 && (
                    <p className="text-gray-500 text-sm text-center py-4">
                      No recent activity
                    </p>
                  )}
                </div>
              </GlassCard>
            </motion.div>

            {/* Quick Tips */}
            <motion.div
              initial={{ opacity: 0, x: 20 }}
              animate={{ opacity: 1, x: 0 }}
              transition={{ duration: 0.6, delay: 0.6 }}
            >
              <GlassCard className="p-6">
                <div className="flex items-center mb-4">
                  <Zap className="h-5 w-5 text-primary-600 mr-2" />
                  <h3 className="text-lg font-semibold text-gray-900">Quick Tips</h3>
                </div>
                
                <div className="space-y-3 text-sm">
                  <div className="flex items-start">
                    <Star className="h-4 w-4 text-yellow-500 mr-2 mt-0.5 flex-shrink-0" />
                    <p className="text-gray-700">
                      Include sources when submitting claims for faster verification
                    </p>
                  </div>
                  <div className="flex items-start">
                    <Star className="h-4 w-4 text-yellow-500 mr-2 mt-0.5 flex-shrink-0" />
                    <p className="text-gray-700">
                      Practice in the Learning Gym to improve your fact-checking skills
                    </p>
                  </div>
                  <div className="flex items-start">
                    <Star className="h-4 w-4 text-yellow-500 mr-2 mt-0.5 flex-shrink-0" />
                    <p className="text-gray-700">
                      Check your claim status regularly for updates
                    </p>
                  </div>
                </div>
              </GlassCard>
            </motion.div>
          </div>
        </div>
      </div>
    </div>
  )
}