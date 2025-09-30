'use client'

import { useState, useEffect } from 'react'
import { motion } from 'framer-motion'
import Link from 'next/link'
import { ArrowLeft, TriangleAlert as AlertTriangle, Clock, CircleCheck as CheckCircle, Circle as XCircle, MessageSquare, User, Calendar, ListFilter as Filter } from 'lucide-react'
import GlassCard from '@/components/GlassCard'
import GoldButton from '@/components/GoldButton'
import { useAuth, useNotifications } from '@/state/hooks'
import { escalationClient } from '@/services/escalation'
import { formatDate } from '@/utils/formatters'

export default function AletheianEscalationPage() {
  const { user } = useAuth()
  const { showSuccess, showError } = useNotifications()
  const [escalations, setEscalations] = useState<any[]>([])
  const [selectedEscalation, setSelectedEscalation] = useState<any>(null)
  const [response, setResponse] = useState('')
  const [isLoading, setIsLoading] = useState(true)
  const [statusFilter, setStatusFilter] = useState('all')

  useEffect(() => {
    if (user) {
      loadEscalations()
    }
  }, [user])

  const loadEscalations = async () => {
    if (!user) return

    try {
      setIsLoading(true)
      
      // Mock escalation data - replace with actual canister calls
      const mockEscalations = [
        {
          id: 'escalation_1',
          claim_id: 'claim_123',
          escalated_by: 'user_456',
          reason: 'DisagreeWithVerdict',
          description: 'I believe the verdict is incorrect based on additional evidence I found.',
          status: 'Open',
          created_at: BigInt(Date.now() * 1000000),
          claim_content: 'Vaccines cause autism in children',
          original_verdict: 'False'
        },
        {
          id: 'escalation_2',
          claim_id: 'claim_789',
          escalated_by: 'user_101',
          reason: 'BiasedAnalysis',
          description: 'The analysis seems to show political bias rather than objective fact-checking.',
          status: 'UnderReview',
          created_at: BigInt((Date.now() - 86400000) * 1000000),
          claim_content: 'Government spending has increased by 20% this year',
          original_verdict: 'PartiallyTrue'
        }
      ]
      
      setEscalations(mockEscalations)
      
    } catch (error) {
      console.error('Failed to load escalations:', error)
      showError('Error', 'Failed to load escalations')
    } finally {
      setIsLoading(false)
    }
  }

  const handleRespondToEscalation = async (escalationId: string) => {
    if (!response.trim()) {
      showError('Error', 'Please provide a response')
      return
    }

    try {
      // TODO: Implement escalation response
      await escalationClient.updateEscalationStatus(
        escalationId,
        'UnderReview',
        response
      )
      
      setSelectedEscalation(null)
      setResponse('')
      showSuccess('Response Submitted', 'Your response has been submitted for review')
      loadEscalations()
    } catch (error) {
      console.error('Failed to respond to escalation:', error)
      showError('Response Failed', 'Failed to submit your response')
    }
  }

  const getStatusIcon = (status: string) => {
    switch (status) {
      case 'Open':
        return <AlertTriangle className="h-4 w-4 text-yellow-500" />
      case 'UnderReview':
        return <Clock className="h-4 w-4 text-blue-500" />
      case 'Resolved':
        return <CheckCircle className="h-4 w-4 text-green-500" />
      case 'Dismissed':
        return <XCircle className="h-4 w-4 text-red-500" />
      default:
        return <Clock className="h-4 w-4 text-gray-500" />
    }
  }

  const getStatusColor = (status: string) => {
    switch (status) {
      case 'Open':
        return 'bg-yellow-100 text-yellow-800'
      case 'UnderReview':
        return 'bg-blue-100 text-blue-800'
      case 'Resolved':
        return 'bg-green-100 text-green-800'
      case 'Dismissed':
        return 'bg-red-100 text-red-800'
      default:
        return 'bg-gray-100 text-gray-800'
    }
  }

  const filteredEscalations = escalations.filter(escalation => {
    if (statusFilter === 'all') return true
    return escalation.status === statusFilter
  })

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
            Escalation Management
          </h1>
          <p className="text-gray-600">
            Review and respond to escalated claims and disputes
          </p>
        </motion.div>

        {/* Filters */}
        <motion.div
          className="mb-8"
          initial={{ opacity: 0, y: 20 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.6, delay: 0.1 }}
        >
          <GlassCard className="p-6">
            <div className="flex items-center space-x-4">
              <Filter className="h-5 w-5 text-gray-500" />
              <select
                value={statusFilter}
                onChange={(e) => setStatusFilter(e.target.value)}
                className="input-field"
              >
                <option value="all">All Escalations</option>
                <option value="Open">Open</option>
                <option value="UnderReview">Under Review</option>
                <option value="Resolved">Resolved</option>
                <option value="Dismissed">Dismissed</option>
              </select>
            </div>
          </GlassCard>
        </motion.div>

        <div className="grid lg:grid-cols-3 gap-8">
          {/* Escalations List */}
          <div className="lg:col-span-2">
            <motion.div
              initial={{ opacity: 0, y: 20 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.6, delay: 0.2 }}
            >
              <GlassCard className="p-6">
                <h2 className="text-xl font-semibold text-gray-900 mb-6">
                  Escalations ({filteredEscalations.length})
                </h2>

                {isLoading ? (
                  <div className="space-y-4">
                    {[...Array(3)].map((_, i) => (
                      <div key={i} className="animate-pulse">
                        <div className="h-32 bg-gray-200 rounded-lg"></div>
                      </div>
                    ))}
                  </div>
                ) : filteredEscalations.length > 0 ? (
                  <div className="space-y-6">
                    {filteredEscalations.map((escalation) => (
                      <div
                        key={escalation.id}
                        className="border border-gray-200 rounded-lg p-6 hover:border-primary-300 transition-colors cursor-pointer"
                        onClick={() => setSelectedEscalation(escalation)}
                      >
                        <div className="flex items-start justify-between mb-4">
                          <div className="flex items-center space-x-3">
                            {getStatusIcon(escalation.status)}
                            <div>
                              <h3 className="font-semibold text-gray-900">
                                {escalation.reason.replace(/([A-Z])/g, ' $1').trim()}
                              </h3>
                              <p className="text-sm text-gray-600">
                                Escalation #{escalation.id.slice(-8)}
                              </p>
                            </div>
                          </div>
                          <span className={`px-3 py-1 rounded-full text-sm font-medium ${getStatusColor(escalation.status)}`}>
                            {escalation.status}
                          </span>
                        </div>

                        <div className="mb-4">
                          <h4 className="font-medium text-gray-900 mb-2">Original Claim:</h4>
                          <p className="text-gray-700 bg-gray-50 p-3 rounded-lg">
                            "{escalation.claim_content}"
                          </p>
                        </div>

                        <div className="mb-4">
                          <h4 className="font-medium text-gray-900 mb-2">User's Concern:</h4>
                          <p className="text-gray-700">{escalation.description}</p>
                        </div>

                        <div className="flex items-center justify-between text-sm text-gray-600">
                          <div className="flex items-center">
                            <Calendar className="h-4 w-4 mr-1" />
                            {formatDate(escalation.created_at)}
                          </div>
                          <div className="flex items-center">
                            <User className="h-4 w-4 mr-1" />
                            User #{escalation.escalated_by.slice(-8)}
                          </div>
                        </div>
                      </div>
                    ))}
                  </div>
                ) : (
                  <div className="text-center py-12">
                    <AlertTriangle className="h-16 w-16 text-gray-400 mx-auto mb-4" />
                    <h3 className="text-xl font-medium text-gray-900 mb-2">
                      No escalations found
                    </h3>
                    <p className="text-gray-600">
                      {statusFilter !== 'all' 
                        ? 'Try adjusting your filter to see more results.'
                        : 'No escalations require your attention at this time.'
                      }
                    </p>
                  </div>
                )}
              </GlassCard>
            </motion.div>
          </div>

          {/* Response Panel */}
          <div>
            {selectedEscalation ? (
              <motion.div
                initial={{ opacity: 0, x: 20 }}
                animate={{ opacity: 1, x: 0 }}
                transition={{ duration: 0.6 }}
              >
                <GlassCard className="p-6">
                  <div className="flex items-center justify-between mb-4">
                    <h3 className="text-lg font-semibold text-gray-900">Respond to Escalation</h3>
                    <button
                      onClick={() => setSelectedEscalation(null)}
                      className="text-gray-500 hover:text-gray-700"
                    >
                      <XCircle className="h-5 w-5" />
                    </button>
                  </div>

                  <div className="space-y-4">
                    <div>
                      <h4 className="font-medium text-gray-900 mb-2">Escalation Details</h4>
                      <div className="text-sm text-gray-600 space-y-1">
                        <p><strong>Reason:</strong> {selectedEscalation.reason}</p>
                        <p><strong>Status:</strong> {selectedEscalation.status}</p>
                        <p><strong>Date:</strong> {formatDate(selectedEscalation.created_at)}</p>
                      </div>
                    </div>

                    <div>
                      <label className="block text-sm font-medium text-gray-700 mb-2">
                        Your Response
                      </label>
                      <textarea
                        rows={6}
                        value={response}
                        onChange={(e) => setResponse(e.target.value)}
                        className="input-field resize-none"
                        placeholder="Provide your response to this escalation..."
                      />
                    </div>

                    <div className="flex space-x-3">
                      <GoldButton
                        onClick={() => handleRespondToEscalation(selectedEscalation.id)}
                        disabled={!response.trim()}
                        className="flex-1 flex items-center justify-center"
                      >
                        <MessageSquare className="h-4 w-4 mr-2" />
                        Submit Response
                      </GoldButton>
                    </div>
                  </div>
                </GlassCard>
              </motion.div>
            ) : (
              <motion.div
                initial={{ opacity: 0, x: 20 }}
                animate={{ opacity: 1, x: 0 }}
                transition={{ duration: 0.6, delay: 0.3 }}
              >
                <GlassCard className="p-6">
                  <h3 className="text-lg font-semibold text-gray-900 mb-4">
                    Escalation Guidelines
                  </h3>
                  
                  <div className="space-y-4 text-sm">
                    <div>
                      <h4 className="font-medium text-gray-900 mb-1">Be Professional</h4>
                      <p className="text-gray-600">
                        Maintain a professional tone when responding to escalations.
                      </p>
                    </div>
                    
                    <div>
                      <h4 className="font-medium text-gray-900 mb-1">Address Concerns</h4>
                      <p className="text-gray-600">
                        Directly address the user's specific concerns with evidence.
                      </p>
                    </div>
                    
                    <div>
                      <h4 className="font-medium text-gray-900 mb-1">Acknowledge Mistakes</h4>
                      <p className="text-gray-600">
                        If you made an error, acknowledge it and provide corrections.
                      </p>
                    </div>
                    
                    <div>
                      <h4 className="font-medium text-gray-900 mb-1">Escalate When Needed</h4>
                      <p className="text-gray-600">
                        If you can't resolve the issue, escalate to senior Aletheians.
                      </p>
                    </div>
                  </div>
                  
                  <div className="mt-6 p-4 bg-blue-50 rounded-lg">
                    <p className="text-blue-800 text-sm">
                      <strong>Remember:</strong> Escalations are opportunities to improve 
                      and maintain the quality of our fact-checking platform.
                    </p>
                  </div>
                </GlassCard>
              </motion.div>
            )}
          </div>
        </div>
      </div>
    </div>
  )
}