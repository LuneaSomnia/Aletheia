'use client'

import { useState, useEffect } from 'react'
import { motion } from 'framer-motion'
import Link from 'next/link'
import { ArrowLeft, ListFilter as Filter, Search, Clock, Target, Plus } from 'lucide-react'
import GlassCard from '@/components/GlassCard'
import ClaimRecord from '@/components/ClaimRecord'
import GoldButton from '@/components/GoldButton'
import { useAuth, useNotifications } from '@/state/hooks'
import { claimClient } from '@/services/claim'

export default function OngoingClaimsPage() {
  const { user } = useAuth()
  const { showError } = useNotifications()
  const [claims, setClaims] = useState<any[]>([])
  const [filteredClaims, setFilteredClaims] = useState<any[]>([])
  const [isLoading, setIsLoading] = useState(true)
  const [searchTerm, setSearchTerm] = useState('')
  const [statusFilter, setStatusFilter] = useState('ongoing')
  const [categoryFilter, setCategoryFilter] = useState('all')

  useEffect(() => {
    if (user) {
      loadUserClaims()
    }
  }, [user])

  useEffect(() => {
    filterClaims()
  }, [claims, searchTerm, statusFilter, categoryFilter])

  const loadUserClaims = async () => {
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
            summary: 'Scientific consensus confirms human activities are the primary driver of climate change.',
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
      const userClaims = mockClaims
      setClaims(userClaims)
    } catch (error) {
      console.error('Failed to load claims:', error)
      showError('Error', 'Failed to load your claims')
    } finally {
      setIsLoading(false)
    }
  }

  const filterClaims = () => {
    let filtered = [...claims]

    // Status filter
    if (statusFilter === 'ongoing') {
      filtered = filtered.filter(claim => 
        ['Submitted', 'Assigned', 'InProgress'].includes(claim.status)
      )
    } else if (statusFilter !== 'all') {
      filtered = filtered.filter(claim => claim.status === statusFilter)
    }

    // Search filter
    if (searchTerm) {
      filtered = filtered.filter(claim =>
        claim.content.toLowerCase().includes(searchTerm.toLowerCase()) ||
        claim.category.toLowerCase().includes(searchTerm.toLowerCase())
      )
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
      ongoing: claims.filter(c => ['Submitted', 'Assigned', 'InProgress'].includes(c.status)).length,
      Submitted: claims.filter(c => c.status === 'Submitted').length,
      Assigned: claims.filter(c => c.status === 'Assigned').length,
      InProgress: claims.filter(c => c.status === 'InProgress').length,
      Completed: claims.filter(c => c.status === 'Completed').length,
    }
  }

  const statusCounts = getStatusCounts()
  const categories = [...new Set(claims.map(c => c.category))]

  if (!user) {
    return (
      <div className="min-h-screen flex items-center justify-center">
        <div className="text-center">
          <h1 className="text-2xl font-bold text-gray-900 mb-4">Access Denied</h1>
          <p className="text-gray-600 mb-4">Please log in to view your claims.</p>
          <Link href="/login" className="btn-primary">
            Login
          </Link>
        </div>
      </div>
    )
  }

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
          <Link 
            href="/user/dashboard"
            className="inline-flex items-center text-primary-600 hover:text-primary-700 mb-4"
          >
            <ArrowLeft className="h-4 w-4 mr-2" />
            Back to Dashboard
          </Link>
          
          <div className="flex items-center justify-between">
            <div>
              <h1 className="text-4xl font-bold text-gray-900 mb-2">
                Your Claims
              </h1>
              <p className="text-gray-600">
                Track the progress of your submitted claims
              </p>
            </div>
            <Link href="/user/submit-claim">
              <GoldButton className="flex items-center">
                <Plus className="h-4 w-4 mr-2" />
                Submit New Claim
              </GoldButton>
            </Link>
          </div>
        </motion.div>

        {/* Stats Overview */}
        <motion.div
          className="mb-8"
          initial={{ opacity: 0, y: 20 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.6, delay: 0.1 }}
        >
          <GlassCard className="p-6">
            <div className="grid md:grid-cols-5 gap-6">
              <div className="text-center">
                <div className="text-3xl font-bold text-primary-600 mb-2">
                  {statusCounts.all}
                </div>
                <div className="text-sm text-gray-600">Total Claims</div>
              </div>
              
              <div className="text-center">
                <div className="text-3xl font-bold text-blue-600 mb-2">
                  {statusCounts.ongoing}
                </div>
                <div className="text-sm text-gray-600">Ongoing</div>
              </div>
              
              <div className="text-center">
                <div className="text-3xl font-bold text-yellow-600 mb-2">
                  {statusCounts.Submitted}
                </div>
                <div className="text-sm text-gray-600">Submitted</div>
              </div>
              
              <div className="text-center">
                <div className="text-3xl font-bold text-purple-600 mb-2">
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
                    placeholder="Search your claims..."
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
                  <option value="ongoing">Ongoing Claims</option>
                  <option value="all">All Statuses</option>
                  <option value="Submitted">Submitted</option>
                  <option value="Assigned">Assigned</option>
                  <option value="InProgress">In Progress</option>
                  <option value="Completed">Completed</option>
                  <option value="Escalated">Escalated</option>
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
                  <ClaimRecord
                    key={claim.id}
                    claim={claim}
                    onClick={() => window.location.href = `/user/claim-details/${claim.id}`}
                  />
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
                  {searchTerm || statusFilter !== 'ongoing' || categoryFilter !== 'all'
                    ? 'Try adjusting your filters to see more results.'
                    : 'You haven\'t submitted any claims yet. Start by submitting your first claim for verification.'
                  }
                </p>
                <Link href="/user/submit-claim">
                  <GoldButton className="flex items-center">
                    <Plus className="h-4 w-4 mr-2" />
                    Submit Your First Claim
                  </GoldButton>
                </Link>
              </div>
            )}
          </GlassCard>
        </motion.div>
      </div>
    </div>
  )
}