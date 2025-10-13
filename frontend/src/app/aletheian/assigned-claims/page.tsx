'use client'

import { useState, useEffect } from 'react'
import { motion } from 'framer-motion'
import Link from 'next/link'
import { ArrowLeft, ListFilter as Filter, Search, Clock, Target, CircleCheck as CheckCircle } from 'lucide-react'
import GlassCard from '@/components/GlassCard'
import ClaimRecord from '@/components/ClaimRecord'
import ClaimStatus from '@/components/ClaimStatus'
import { useAuth, useNotifications } from '@/state/hooks'
import { claimClient } from '@/services/claim'
import { formatDate } from '@/utils/formatters'
import TimerBadge from '@/components/TimerBadge'

export default function AssignedClaimsPage() {
  const { user } = useAuth()
  const { showError } = useNotifications()
  const [claims, setClaims] = useState<any[]>([])
  const [filteredClaims, setFilteredClaims] = useState<any[]>([])
  const [isLoading, setIsLoading] = useState(true)
  const [searchTerm, setSearchTerm] = useState('')
  const [statusFilter, setStatusFilter] = useState('all')
  const [categoryFilter, setCategoryFilter] = useState('all')

  useEffect(() => {
    if (user) {
      loadAssignedClaims()
    }
  }, [user])

  useEffect(() => {
    filterClaims()
  }, [claims, searchTerm, statusFilter, categoryFilter])

  const loadAssignedClaims = async () => {
    if (!user) return

    try {
      setIsLoading(true)
      // Mock data for now - replace with actual canister calls
      const mockClaims = [
        {
          id: 'claim_assigned_1',
          user_id: 'user_123',
          content: 'Electric vehicles are better for the environment than gas cars',
          category: 'Environment',
          status: 'Assigned',
          created_at: BigInt(Date.now() * 1000000),
          assigned_aletheian: user.id,
          flagged: false,
          version: 1,
          media_urls: [],
        },
        {
          id: 'claim_assigned_2',
          user_id: 'user_456',
          content: 'Artificial intelligence will replace most jobs by 2030',
          category: 'Technology',
          status: 'InProgress',
          created_at: BigInt((Date.now() - 86400000) * 1000000),
          assigned_aletheian: user.id,
          flagged: false,
          version: 1,
          media_urls: [],
        }
      ]
      const assignedClaims = mockClaims
      setClaims(assignedClaims)
    } catch (error) {
      console.error('Failed to load assigned claims:', error)
      showError('Error', 'Failed to load assigned claims')
    } finally {
      setIsLoading(false)
    }
  }

  const filterClaims = () => {
    let filtered = [...claims]

    // Search filter
    if (searchTerm) {
      filtered = filtered.filter(claim =>
        claim.content.toLowerCase().includes(searchTerm.toLowerCase()) ||
        claim.category.toLowerCase().includes(searchTerm.toLowerCase())
      )
    }

    // Status filter
    if (statusFilter !== 'all') {
      filtered = filtered.filter(claim => claim.status === statusFilter)
    }

    // Category filter
    if (categoryFilter !== 'all') {
      filtered = filtered.filter(claim => claim.category === categoryFilter)
    }

    setFilteredClaims(filtered)
  }

  const getStatusCounts = () => {
    return {
      all: claims.length,
      Assigned: claims.filter(c => c.status === 'Assigned').length,
      InProgress: claims.filter(c => c.status === 'InProgress').length,
      Completed: claims.filter(c => c.status === 'Completed').length,
    }
  }

  const statusCounts = getStatusCounts()
  const categories = [...new Set(claims.map(c => c.category))]

  if (!user || user.role !== 'Aletheian') {
    return (
      <div className="min-h-screen flex items-center justify-center">
        <div className="text-center">
          <h1 className="text-2xl font-bold text-gray-900 mb-4">Access Denied</h1>
          <p className="text-gray-600 mb-4">This page is only available to Aletheians.</p>
          <Link href="/login" className="btn-primary">
            Login
          </Link>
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
          <Link 
            href="/aletheian/dashboard"
            className="inline-flex items-center text-primary-600 hover:text-primary-700 mb-4"
          >
            <ArrowLeft className="h-4 w-4 mr-2" />
            Back to Dashboard
          </Link>
          
          <h1 className="text-4xl font-bold text-gray-900 mb-2">
            Assigned Claims
          </h1>
          <p className="text-gray-600">
            Manage and work on your assigned fact-checking tasks
          </p>
        </motion.div>

        {/* Stats Overview */}
        <motion.div
          className="mb-8"
          initial={{ opacity: 0, y: 20 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.6, delay: 0.1 }}
        >
          <GlassCard className="p-6">
            <div className="grid md:grid-cols-4 gap-6">
              <div className="text-center">
                <div className="text-3xl font-bold text-primary-600 mb-2">
                  {statusCounts.all}
                </div>
                <div className="text-sm text-gray-600">Total Assigned</div>
              </div>
              
              <div className="text-center">
                <div className="text-3xl font-bold text-yellow-600 mb-2">
                  {statusCounts.Assigned}
                </div>
                <div className="text-sm text-gray-600">Pending Start</div>
              </div>
              
              <div className="text-center">
                <div className="text-3xl font-bold text-blue-600 mb-2">
                  {statusCounts.InProgress}
                </div>
                <div className="text-sm text-gray-600">In Progress</div>
              </div>
              
              <div className="text-center">
                <div className="text-3xl font-bold text-green-600 mb-2">
                  {statusCounts.Completed}
                </div>
                <div className="text-sm text-gray-600">Completed</div>
              </div>
            </div>
          </GlassCard>
        </motion.div>

        {/* Filters */}
        <motion.div
          className="mb-8"
          initial={{ opacity: 0, y: 20 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.6, delay: 0.2 }}
        >
          <GlassCard className="p-6">
            <div className="flex flex-col lg:flex-row gap-4">
              {/* Search */}
              <div className="flex-1">
                <div className="relative">
                  <Search className="absolute left-3 top-1/2 transform -translate-y-1/2 h-5 w-5 text-gray-400" />
                  <input
                    type="text"
                    placeholder="Search claims..."
                    value={searchTerm}
                    onChange={(e) => setSearchTerm(e.target.value)}
                    className="input-field pl-10"
                  />
                </div>
              </div>

              {/* Status Filter */}
              <div className="lg:w-48">
                <select
                  value={statusFilter}
                  onChange={(e) => setStatusFilter(e.target.value)}
                  className="input-field"
                >
                  <option value="all">All Statuses</option>
                  <option value="Assigned">Assigned</option>
                  <option value="InProgress">In Progress</option>
                  <option value="Completed">Completed</option>
                </select>
              </div>

              {/* Category Filter */}
              <div className="lg:w-48">
                <select
                  value={categoryFilter}
                  onChange={(e) => setCategoryFilter(e.target.value)}
                  className="input-field"
                >
                  <option value="all">All Categories</option>
                  {categories.map(category => (
                    <option key={category} value={category}>{category}</option>
                  ))}
                </select>
              </div>
            </div>
          </GlassCard>
        </motion.div>

        {/* Claims List */}
        <motion.div
          initial={{ opacity: 0, y: 20 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.6, delay: 0.3 }}
        >
          <GlassCard className="p-6">
            <div className="flex items-center justify-between mb-6">
              <h2 className="text-xl font-semibold text-gray-900">
                Claims ({filteredClaims.length})
              </h2>
              <div className="flex items-center space-x-2 text-sm text-gray-600">
                <Filter className="h-4 w-4" />
                <span>Filtered Results</span>
              </div>
            </div>

            {isLoading ? (
              <div className="space-y-4">
                {[...Array(5)].map((_, i) => (
                  <div key={i} className="animate-pulse">
                    <div className="h-32 bg-gray-200 rounded-lg"></div>
                  </div>
                ))}
              </div>
            ) : filteredClaims.length > 0 ? (
              <div className="space-y-6">
                {filteredClaims.map((claim) => (
                  <motion.div
                    key={claim.id}
                    className="border border-gray-200 rounded-xl p-6 hover:border-primary-300 transition-colors cursor-pointer"
                    onClick={() => window.location.href = `/aletheian/current-claim?id=${claim.id}`}
                    whileHover={{ scale: 1.01 }}
                    transition={{ duration: 0.2 }}
                  >
                    <div className="flex items-start justify-between mb-4">
                      <div className="flex-1">
                        <div className="flex items-center gap-3 mb-2">
                          <ClaimStatus status={claim.status} />
                          <span className="px-3 py-1 bg-blue-100 text-blue-800 rounded-full text-sm font-medium">
                            {claim.category}
                          </span>
                        </div>
                        
                        <h3 className="text-lg font-semibold text-gray-900 mb-2">
                          {claim.content}
                        </h3>
                        
                        <div className="flex items-center space-x-4 text-sm text-gray-600">
                          <span className="flex items-center">
                            <Clock className="h-4 w-4 mr-1" />
                            Assigned {formatDate(claim.created_at)}
                          </span>
                          <TimerBadge startedAtNs={claim.created_at} totalSeconds={600} />
                          {claim.source && (
                            <span className="flex items-center">
                              <Target className="h-4 w-4 mr-1" />
                              Source provided
                            </span>
                          )}
                          {claim.media_urls.length > 0 && (
                            <span className="text-purple-600">
                              {claim.media_urls.length} media file{claim.media_urls.length > 1 ? 's' : ''}
                            </span>
                          )}
                        </div>
                      </div>
                      
                      <div className="ml-4 flex-shrink-0">
                        {claim.status === 'Completed' ? (
                          <CheckCircle className="h-6 w-6 text-green-500" />
                        ) : claim.status === 'InProgress' ? (
                          <Clock className="h-6 w-6 text-blue-500" />
                        ) : (
                          <Target className="h-6 w-6 text-yellow-500" />
                        )}
                      </div>
                    </div>

                    {claim.context && (
                      <div className="mb-4 p-3 bg-gray-50 rounded-lg">
                        <p className="text-sm text-gray-700">
                          <strong>Context:</strong> {claim.context}
                        </p>
                      </div>
                    )}

                    {claim.verdict && (
                      <div className="mb-4 p-3 bg-green-50 rounded-lg">
                        <div className="flex items-center justify-between mb-2">
                          <span className="text-sm font-medium text-gray-700">Your Verdict</span>
                          <span className="text-sm px-2 py-1 bg-green-200 text-green-800 rounded-full">
                            {claim.verdict.category}
                          </span>
                        </div>
                        <p className="text-sm text-gray-700">
                          {claim.verdict.summary}
                        </p>
                        <div className="mt-2 text-xs text-gray-500">
                          Confidence: {Math.round(claim.verdict.confidence_score * 100)}%
                        </div>
                      </div>
                    )}

                    <div className="flex items-center justify-between pt-4 border-t border-gray-200">
                      <div className="flex items-center space-x-4">
                        {claim.status === 'Assigned' && (
                          <button
                            className="text-primary-600 hover:text-primary-700 text-sm font-medium"
                            onClick={(e) => {
                              e.stopPropagation()
                              window.location.href = `/aletheian/current-claim?id=${claim.id}`
                            }}
                          >
                            Start Verification
                          </button>
                        )}
                        
                        {claim.status === 'InProgress' && (
                          <button
                            className="text-blue-600 hover:text-blue-700 text-sm font-medium"
                            onClick={(e) => {
                              e.stopPropagation()
                              window.location.href = `/aletheian/current-claim?id=${claim.id}`
                            }}
                          >
                            Continue Work
                          </button>
                        )}
                        
                        {claim.status === 'Completed' && (
                          <button
                            className="text-green-600 hover:text-green-700 text-sm font-medium"
                            onClick={(e) => {
                              e.stopPropagation()
                              window.location.href = `/aletheian/current-claim?id=${claim.id}`
                            }}
                          >
                            View Details
                          </button>
                        )}
                      </div>
                      
                      <div className="text-xs text-gray-500">
                        ID: {claim.id.slice(-8)}
                      </div>
                    </div>
                  </motion.div>
                ))}
              </div>
            ) : (
              <div className="text-center py-12">
                <div className="text-gray-400 mb-4">
                  <Target className="h-16 w-16 mx-auto" />
                </div>
                <h3 className="text-xl font-medium text-gray-900 mb-2">
                  No claims found
                </h3>
                <p className="text-gray-600 mb-6">
                  {searchTerm || statusFilter !== 'all' || categoryFilter !== 'all'
                    ? 'Try adjusting your filters to see more results.'
                    : 'You don\'t have any assigned claims yet. Check available claims to start fact-checking.'
                  }
                </p>
                <Link href="/aletheian/dashboard">
                  <button className="btn-primary">
                    Back to Dashboard
                  </button>
                </Link>
              </div>
            )}
          </GlassCard>
        </motion.div>
      </div>
    </div>
  )
}