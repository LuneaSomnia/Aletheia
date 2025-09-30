'use client'

import { useState, useEffect } from 'react'
import { motion } from 'framer-motion'
import Link from 'next/link'
import { useParams } from 'next/navigation'
import { ArrowLeft, Calendar, User, Tag, ExternalLink, Flag, TriangleAlert as AlertTriangle, CircleCheck as CheckCircle, Clock, FileText, Star, MessageSquare } from 'lucide-react'
import GlassCard from '@/components/GlassCard'
import ClaimStatus from '@/components/ClaimStatus'
import EvidenceReview from '@/components/EvidenceReview'
import FactCheckResult from '@/components/FactCheckResult'
import { useAuth, useNotifications } from '@/state/hooks'
import { claimClient } from '@/services/claim'
import { escalationClient } from '@/services/escalation'
import { formatDate, formatClaimCategory, formatVerdictCategory } from '@/utils/formatters'

export default function ClaimDetailsPage() {
  const { user } = useAuth()
  const { showSuccess, showError } = useNotifications()
  const params = useParams()
  const claimId = params.claimId as string
  
  const [claim, setClaim] = useState<any>(null)
  const [escalations, setEscalations] = useState<any[]>([])
  const [isLoading, setIsLoading] = useState(true)
  const [showEscalationForm, setShowEscalationForm] = useState(false)
  const [escalationReason, setEscalationReason] = useState('')
  const [escalationDescription, setEscalationDescription] = useState('')

  useEffect(() => {
    if (claimId) {
      loadClaimDetails()
    }
  }, [claimId])

  const loadClaimDetails = async () => {
    try {
      setIsLoading(true)
      
      // Mock claim data for now - replace with actual canister calls
      const mockClaim = {
        id: claimId,
        user_id: user?.id,
        content: 'Climate change is primarily caused by human activities',
        source: 'https://example.com/climate-study',
        context: 'Saw this claim in a news article',
        category: 'Environment',
        status: 'Completed',
        created_at: BigInt(Date.now() * 1000000),
        assigned_aletheian: 'aletheian_1',
        flagged: false,
        version: 1,
        media_urls: [],
        verdict: {
          id: 'verdict_1',
          claim_id: claimId,
          aletheian_id: 'aletheian_1',
          category: 'True',
          confidence_score: 0.92,
          evidence: [
            {
              source_url: 'https://climate.nasa.gov/evidence/',
              description: 'NASA evidence for climate change',
              credibility_score: 0.95,
              relevance_score: 0.9
            }
          ],
          summary: 'Scientific consensus confirms human activities are the primary driver of climate change.',
          reasoning: 'Multiple peer-reviewed studies and data from NASA confirm this claim.',
          created_at: BigInt(Date.now() * 1000000),
          version: 1,
          flagged: false
        }
      }
      const claimData = mockClaim
      setClaim(claimData)
      
      // Mock escalations data
      const claimEscalations: any[] = []
      setEscalations(claimEscalations)
      
    } catch (error) {
      console.error('Failed to load claim details:', error)
      showError('Error', 'Failed to load claim details')
    } finally {
      setIsLoading(false)
    }
  }

  const handleEscalation = async (e: React.FormEvent) => {
    e.preventDefault()
    
    if (!user || !claim) return

    try {
      await escalationClient.createEscalation(
        claim.id,
        user.id,
        escalationReason as any,
        escalationDescription
      )
      
      setShowEscalationForm(false)
      setEscalationReason('')
      setEscalationDescription('')
      showSuccess('Escalation Submitted', 'Your escalation has been submitted for review')
      
      // Reload escalations
      const updatedEscalations = await escalationClient.getClaimEscalations(claimId)
      setEscalations(updatedEscalations)
      
    } catch (error) {
      console.error('Failed to submit escalation:', error)
      showError('Escalation Failed', 'Failed to submit escalation')
    }
  }

  if (!user) {
    return (
      <div className="min-h-screen flex items-center justify-center">
        <div className="text-center">
          <h1 className="text-2xl font-bold text-gray-900 mb-4">Access Denied</h1>
          <p className="text-gray-600 mb-4">Please log in to view claim details.</p>
          <Link href="/login" className="btn-primary">
            Login
          </Link>
        </div>
      </div>
    )
  }

  if (isLoading) {
    return (
      <div className="min-h-screen bg-gradient-to-br from-slate-50 to-blue-50 p-6">
        <div className="max-w-6xl mx-auto">
          <div className="animate-pulse space-y-8">
            <div className="h-8 bg-gray-200 rounded w-1/4"></div>
            <div className="h-64 bg-gray-200 rounded-xl"></div>
            <div className="h-48 bg-gray-200 rounded-xl"></div>
          </div>
        </div>
      </div>
    )
  }

  if (!claim) {
    return (
      <div className="min-h-screen flex items-center justify-center">
        <div className="text-center">
          <h1 className="text-2xl font-bold text-gray-900 mb-4">Claim Not Found</h1>
          <p className="text-gray-600 mb-4">The claim you're looking for doesn't exist or you don't have access to it.</p>
          <Link href="/user/dashboard" className="btn-primary">
            Back to Dashboard
          </Link>
        </div>
      </div>
    )
  }

  return (
    <div className="min-h-screen bg-gradient-to-br from-slate-50 to-blue-50 p-6">
      <div className="max-w-6xl mx-auto">
        {/* Header */}
        <motion.div
          className="mb-8"
          initial={{ opacity: 0, y: 20 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.6 }}
        >
          <Link 
            href="/user/ongoing-claims"
            className="inline-flex items-center text-primary-600 hover:text-primary-700 mb-4"
          >
            <ArrowLeft className="h-4 w-4 mr-2" />
            Back to Claims
          </Link>
          
          <div className="flex items-start justify-between">
            <div>
              <h1 className="text-4xl font-bold text-gray-900 mb-2">
                Claim Details
              </h1>
              <p className="text-gray-600">
                View the complete information and verification results for your claim
              </p>
            </div>
            <div className="flex items-center space-x-3">
              <ClaimStatus status={claim.status} size="lg" />
              {claim.flagged && (
                <div className="flex items-center text-red-600 bg-red-50 px-3 py-1 rounded-full text-sm">
                  <Flag className="h-4 w-4 mr-1" />
                  Flagged
                </div>
              )}
            </div>
          </div>
        </motion.div>

        <div className="grid lg:grid-cols-3 gap-8">
          {/* Main Content */}
          <div className="lg:col-span-2 space-y-8">
            {/* Claim Information */}
            <motion.div
              initial={{ opacity: 0, y: 20 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.6, delay: 0.1 }}
            >
              <GlassCard className="p-8">
                <h2 className="text-2xl font-semibold text-gray-900 mb-6">
                  Claim Information
                </h2>

                <div className="space-y-6">
                  <div>
                    <h3 className="font-medium text-gray-900 mb-2">Claim Content</h3>
                    <div className="bg-gray-50 p-4 rounded-lg">
                      <p className="text-gray-800 leading-relaxed">"{claim.content}"</p>
                    </div>
                  </div>

                  <div className="grid md:grid-cols-2 gap-6">
                    <div>
                      <h3 className="font-medium text-gray-900 mb-2">Category</h3>
                      <div className="flex items-center">
                        <Tag className="h-4 w-4 text-gray-500 mr-2" />
                        <span className="px-3 py-1 bg-blue-100 text-blue-800 rounded-full text-sm">
                          {formatClaimCategory(claim.category)}
                        </span>
                      </div>
                    </div>

                    <div>
                      <h3 className="font-medium text-gray-900 mb-2">Submitted</h3>
                      <div className="flex items-center text-gray-600">
                        <Calendar className="h-4 w-4 mr-2" />
                        {formatDate(claim.created_at)}
                      </div>
                    </div>
                  </div>

                  {claim.source && (
                    <div>
                      <h3 className="font-medium text-gray-900 mb-2">Source</h3>
                      <a
                        href={claim.source}
                        target="_blank"
                        rel="noopener noreferrer"
                        className="flex items-center text-primary-600 hover:text-primary-700"
                      >
                        <ExternalLink className="h-4 w-4 mr-2" />
                        {claim.source}
                      </a>
                    </div>
                  )}

                  {claim.context && (
                    <div>
                      <h3 className="font-medium text-gray-900 mb-2">Context</h3>
                      <div className="bg-gray-50 p-4 rounded-lg">
                        <p className="text-gray-700">{claim.context}</p>
                      </div>
                    </div>
                  )}

                  {claim.media_urls.length > 0 && (
                    <div>
                      <h3 className="font-medium text-gray-900 mb-2">Media Files</h3>
                      <div className="space-y-2">
                        {claim.media_urls.map((url: string, index: number) => (
                          <a
                            key={index}
                            href={url}
                            target="_blank"
                            rel="noopener noreferrer"
                            className="flex items-center text-primary-600 hover:text-primary-700 text-sm"
                          >
                            <FileText className="h-4 w-4 mr-2" />
                            Media File {index + 1}
                          </a>
                        ))}
                      </div>
                    </div>
                  )}
                </div>
              </GlassCard>
            </motion.div>

            {/* Verdict */}
            {claim.verdict && (
              <motion.div
                initial={{ opacity: 0, y: 20 }}
                animate={{ opacity: 1, y: 0 }}
                transition={{ duration: 0.6, delay: 0.2 }}
              >
                <FactCheckResult verdict={claim.verdict} />
              </motion.div>
            )}

            {/* Escalations */}
            {escalations.length > 0 && (
              <motion.div
                initial={{ opacity: 0, y: 20 }}
                animate={{ opacity: 1, y: 0 }}
                transition={{ duration: 0.6, delay: 0.3 }}
              >
                <GlassCard className="p-8">
                  <h2 className="text-2xl font-semibold text-gray-900 mb-6">
                    Escalations
                  </h2>
                  
                  <div className="space-y-4">
                    {escalations.map((escalation) => (
                      <div key={escalation.id} className="border border-gray-200 rounded-lg p-4">
                        <div className="flex items-center justify-between mb-2">
                          <span className="font-medium text-gray-900">
                            {escalation.reason.replace(/([A-Z])/g, ' $1').trim()}
                          </span>
                          <span className={`px-2 py-1 rounded-full text-xs ${
                            escalation.status === 'Open' ? 'bg-yellow-100 text-yellow-800' :
                            escalation.status === 'UnderReview' ? 'bg-blue-100 text-blue-800' :
                            escalation.status === 'Resolved' ? 'bg-green-100 text-green-800' :
                            'bg-gray-100 text-gray-800'
                          }`}>
                            {escalation.status}
                          </span>
                        </div>
                        <p className="text-gray-700 text-sm mb-2">{escalation.description}</p>
                        <p className="text-gray-500 text-xs">
                          Submitted {formatDate(escalation.created_at)}
                        </p>
                        {escalation.resolution && (
                          <div className="mt-3 p-3 bg-green-50 rounded-lg">
                            <p className="text-green-800 text-sm">
                              <strong>Resolution:</strong> {escalation.resolution}
                            </p>
                          </div>
                        )}
                      </div>
                    ))}
                  </div>
                </GlassCard>
              </motion.div>
            )}
          </div>

          {/* Sidebar */}
          <div className="space-y-8">
            {/* Claim Status Timeline */}
            <motion.div
              initial={{ opacity: 0, x: 20 }}
              animate={{ opacity: 1, x: 0 }}
              transition={{ duration: 0.6, delay: 0.4 }}
            >
              <GlassCard className="p-6">
                <h3 className="text-lg font-semibold text-gray-900 mb-4">Status Timeline</h3>
                
                <div className="space-y-4">
                  <div className="flex items-center">
                    <CheckCircle className="h-5 w-5 text-green-500 mr-3" />
                    <div>
                      <div className="font-medium text-gray-900">Submitted</div>
                      <div className="text-sm text-gray-600">{formatDate(claim.created_at)}</div>
                    </div>
                  </div>
                  
                  {claim.assigned_aletheian && (
                    <div className="flex items-center">
                      <CheckCircle className="h-5 w-5 text-green-500 mr-3" />
                      <div>
                        <div className="font-medium text-gray-900">Assigned to Aletheian</div>
                        <div className="text-sm text-gray-600">Expert fact-checker assigned</div>
                      </div>
                    </div>
                  )}
                  
                  {claim.status === 'InProgress' && (
                    <div className="flex items-center">
                      <Clock className="h-5 w-5 text-blue-500 mr-3" />
                      <div>
                        <div className="font-medium text-gray-900">In Progress</div>
                        <div className="text-sm text-gray-600">Being fact-checked</div>
                      </div>
                    </div>
                  )}
                  
                  {claim.verdict && (
                    <div className="flex items-center">
                      <CheckCircle className="h-5 w-5 text-green-500 mr-3" />
                      <div>
                        <div className="font-medium text-gray-900">Completed</div>
                        <div className="text-sm text-gray-600">{formatDate(claim.verdict.created_at)}</div>
                      </div>
                    </div>
                  )}
                </div>
              </GlassCard>
            </motion.div>

            {/* Actions */}
            {claim.verdict && !claim.flagged && (
              <motion.div
                initial={{ opacity: 0, x: 20 }}
                animate={{ opacity: 1, x: 0 }}
                transition={{ duration: 0.6, delay: 0.5 }}
              >
                <GlassCard className="p-6">
                  <h3 className="text-lg font-semibold text-gray-900 mb-4">Actions</h3>
                  
                  <div className="space-y-3">
                    {!showEscalationForm ? (
                      <button
                        onClick={() => setShowEscalationForm(true)}
                        className="w-full btn-secondary flex items-center justify-center"
                      >
                        <AlertTriangle className="h-4 w-4 mr-2" />
                        Escalate Verdict
                      </button>
                    ) : (
                      <div className="space-y-4">
                        <form onSubmit={handleEscalation} className="space-y-4">
                          <div>
                            <label className="block text-sm font-medium text-gray-700 mb-2">
                              Reason for Escalation
                            </label>
                            <select
                              value={escalationReason}
                              onChange={(e) => setEscalationReason(e.target.value)}
                              className="input-field"
                              required
                            >
                              <option value="">Select a reason</option>
                              <option value="DisagreeWithVerdict">Disagree with Verdict</option>
                              <option value="InappropriateContent">Inappropriate Content</option>
                              <option value="BiasedAnalysis">Biased Analysis</option>
                              <option value="InsufficientEvidence">Insufficient Evidence</option>
                              <option value="TechnicalIssue">Technical Issue</option>
                              <option value="Other">Other</option>
                            </select>
                          </div>

                          <div>
                            <label className="block text-sm font-medium text-gray-700 mb-2">
                              Description
                            </label>
                            <textarea
                              rows={4}
                              value={escalationDescription}
                              onChange={(e) => setEscalationDescription(e.target.value)}
                              className="input-field resize-none"
                              placeholder="Please explain your concerns in detail..."
                              required
                            />
                          </div>

                          <div className="flex space-x-3">
                            <button
                              type="submit"
                              className="flex-1 bg-red-600 hover:bg-red-700 text-white font-semibold py-2 px-4 rounded-lg transition-colors"
                            >
                              Submit Escalation
                            </button>
                            <button
                              type="button"
                              onClick={() => setShowEscalationForm(false)}
                              className="flex-1 bg-gray-300 hover:bg-gray-400 text-gray-700 font-semibold py-2 px-4 rounded-lg transition-colors"
                            >
                              Cancel
                            </button>
                          </div>
                        </form>
                      </div>
                    )}
                  </div>
                </GlassCard>
              </motion.div>
            )}

            {/* Claim Metadata */}
            <motion.div
              initial={{ opacity: 0, x: 20 }}
              animate={{ opacity: 1, x: 0 }}
              transition={{ duration: 0.6, delay: 0.6 }}
            >
              <GlassCard className="p-6">
                <h3 className="text-lg font-semibold text-gray-900 mb-4">Metadata</h3>
                
                <div className="space-y-3 text-sm">
                  <div className="flex justify-between">
                    <span className="text-gray-600">Claim ID</span>
                    <span className="font-mono text-xs text-gray-900">{claim.id}</span>
                  </div>
                  <div className="flex justify-between">
                    <span className="text-gray-600">Version</span>
                    <span className="text-gray-900">{claim.version}</span>
                  </div>
                  {claim.assigned_aletheian && (
                    <div className="flex justify-between">
                      <span className="text-gray-600">Assigned Aletheian</span>
                      <span className="text-gray-900">Expert #{claim.assigned_aletheian.slice(-8)}</span>
                    </div>
                  )}
                  <div className="flex justify-between">
                    <span className="text-gray-600">Submitted By</span>
                    <span className="text-gray-900">You</span>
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