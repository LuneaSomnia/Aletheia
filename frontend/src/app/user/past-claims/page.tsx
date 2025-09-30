'use client'

import { useState, useEffect } from 'react'
import { motion } from 'framer-motion'
import Link from 'next/link'
import { ArrowLeft, ListFilter as Filter, Search, Archive, CircleCheck as CheckCircle, TriangleAlert as AlertTriangle } from 'lucide-react'
import GlassCard from '@/components/GlassCard'
import ClaimRecord from '@/components/ClaimRecord'
import { useAuth, useNotifications } from '@/state/hooks'
import { claimClient } from '@/services/claim'

export default function PastClaimsPage() {
  const { user } = useAuth()
  const { showError } = useNotifications()
  const [claims, setClaims] = useState<any[]>([])
  const [filteredClaims, setFilteredClaims] = useState<any[]>([])
  const [isLoading, setIsLoading] = useState(true)
  const [searchTerm, setSearchTerm] = useState('')
  const [verdictFilter, setVerdictFilter] = useState('all')
  const [categoryFilter, setCategoryFilter] = useState('all')

  useEffect(() => {
    if (user) {
      loadUserClaims()
    }
  }, [user])

  useEffect(() => {
    filterClaims()
  }, [claims, searchTerm, verdictFilter, categoryFilter])

  const loadUserClaims = async () => {
    if (!user) return

    try {
      setIsLoading(true)
      // Mock data for now - replace with actual canister calls
      const mockClaims = [
        {
          id: 'claim_completed_1',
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
            claim_id: 'claim_completed_1',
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
          id: 'claim_completed_2',
          user_id: user.id,
          content: 'Vaccines cause autism in children',
          category: 'Health',
          status: 'Completed',
          created_at: BigInt((Date.now() - 86400000) * 1000000),
          flagged: false,
          version: 1,
          media_urls: [],
          verdict: {
            id: 'verdict_2',
            claim_id: 'claim_completed_2',
            aletheian_id: 'aletheian_2',
            category: 'False',
            confidence_score: 0.95,
            evidence: [],
            summary: 'No scientific evidence supports a link between vaccines and autism.',
            reasoning: 'Extensive research has debunked this claim.',
            created_at: BigInt((Date.now() - 86400000) * 1000000),
            version: 1,
            flagged: false
          }
        }
      ]
      const userClaims = mockClaims
      // Filter to only show completed or escalated claims
      const pastClaims = userClaims.filter(claim => 
        ['Completed', 'Escalated', 'Flagged'].includes(claim.status)
      )
      setClaims(pastClaims)
    } catch (error) {
      console.error('Failed to load claims:', error)
      showError('Error', 'Failed to load your past claims')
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
        claim.category.toLowerCase().includes(searchTerm.toLowerCase()) ||
        (claim.verdict?.summary || '').toLowerCase().includes(searchTerm.toLowerCase())
      )
    }

    // Verdict filter
    if (verdictFilter !== 'all') {
      filtered = filtered.filter(claim => 
        claim.verdict?.category === verdictFilter
      )
    }

    // Category filter
    if (categoryFilter !== 'all') {
      filtered = filtered.filter(claim => claim.category === categoryFilter)
    }

    setFilteredClaims(filtered)
  }

  const getVerdictCounts = () => {
    const verdicts = claims.filter(c => c.verdict).map(c => c.verdict.category)
    return {
      all: claims.length,
      True: verdicts.filter(v => v === 'True').length,
      False: verdicts.filter(v => v === 'False').length,
      PartiallyTrue: verdicts.filter(v => v === 'PartiallyTrue').length,
      Misleading: verdicts.filter(v => v === 'Misleading').length,
      Unverifiable: verdicts.filter(v => v === 'Unverifiable').length,
    }
  }

  const verdictCounts = getVerdictCounts()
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
          
          <h1 className="text-4xl font-bold text-gray-900 mb-2">
            Past Claims
          </h1>
          <p className="text-gray-600">
            Review your completed claims and their verdicts
          </p>
        </motion.div>

        {/* Verdict Stats */}
        <motion.div
          className="mb-8"
          initial={{ opacity: 0, y: 20 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.6, delay: 0.1 }}
        >
          <GlassCard className="p-6">
            <h2 className="text-xl font-semibold text-gray-900 mb-4">Verdict Summary</h2>
            <div className="grid md:grid-cols-6 gap-4">
              <div className="text-center">
                <div className="text-2xl font-bold text-gray-600 mb-1">
                  {verdictCounts.all}
                </div>
                <div className="text-xs text-gray-600">Total</div>
              </div>
              
              <div className="text-center">
                <div className="text-2xl font-bold text-green-600 mb-1">
                  {verdictCounts.True}
                </div>
                <div className="text-xs text-gray-600">True</div>
              </div>
              
              <div className="text-center">
                <div className="text-2xl font-bold text-red-600 mb-1">
                  {verdictCounts.False}
                </div>
                <div className="text-xs text-gray-600">False</div>
              </div>
              
              <div className="text-center">
                <div className="text-2xl font-bold text-yellow-600 mb-1">
                  {verdictCounts.PartiallyTrue}
                </div>
                <div className="text-xs text-gray-600">Partial</div>
              </div>
              
              <div className="text-center">
                <div className="text-2xl font-bold text-orange-600 mb-1">
                  {verdictCounts.Misleading}
                </div>
                <div className="text-xs text-gray-600">Misleading</div>
              </div>
              
              <div className="text-center">
                <div className="text-2xl font-bold text-gray-600 mb-1">
                  {verdictCounts.Unverifiable}
                </div>
                <div className="text-xs text-gray-600">Unverifiable</div>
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
                    placeholder="Search claims and verdicts..."
                    value={searchTerm}
                    onChange={(e) => setSearchTerm(e.target.value)}
                    className="input-field pl-10"
                  />
                </div>
              </div>

              {/* Verdict Filter */}
              <div className="lg:w-48">
                <select
                  value={verdictFilter}
                  onChange={(e) => setVerdictFilter(e.target.value)}
                  className="input-field"
                >
                  <option value="all">All Verdicts</option>
                  <option value="True">True</option>
                  <option value="False">False</option>
                  <option value="PartiallyTrue">Partially True</option>
                  <option value="Misleading">Misleading</option>
                  <option value="Unverifiable">Unverifiable</option>
                  <option value="SatireParody">Satire/Parody</option>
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
                Past Claims ({filteredClaims.length})
              </h2>
              <div className="flex items-center space-x-2 text-sm text-gray-600">
                <Archive className="h-4 w-4" />
                <span>Completed & Escalated</span>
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
                  <Archive className="h-16 w-16 mx-auto" />
                </div>
                <h3 className="text-xl font-medium text-gray-900 mb-2">
                  No past claims found
                </h3>
                <p className="text-gray-600 mb-6">
                  {searchTerm || verdictFilter !== 'all' || categoryFilter !== 'all'
                    ? 'Try adjusting your filters to see more results.'
                    : 'You don\'t have any completed claims yet. Submit claims to see them here once they\'re verified.'
                  }
                </p>
                <div className="flex justify-center space-x-4">
                  <Link href="/user/submit-claim">
                    <button className="btn-primary">
                      Submit New Claim
                    </button>
                  </Link>
                  <Link href="/user/ongoing-claims">
                    <button className="btn-secondary">
                      View Ongoing Claims
                    </button>
                  </Link>
                </div>
              </div>
            )}
          </GlassCard>
        </motion.div>
      </div>
    </div>
  )
}