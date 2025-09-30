'use client'

import { motion } from 'framer-motion'
import { useState } from 'react'
import { TriangleAlert as AlertTriangle, User, Calendar, MessageSquare, Send, CircleCheck as CheckCircle, Circle as XCircle } from 'lucide-react'
import GlassCard from './GlassCard'
import GoldButton from './GoldButton'
import { formatDate } from '@/utils/formatters'

interface EscalationReviewProps {
  escalation: {
    id: string
    claim_id: string
    escalated_by: string
    reason: string
    description: string
    status: string
    created_at: bigint
    resolved_at?: bigint
    resolution?: string
  }
  onRespond?: (escalationId: string, response: string) => Promise<void>
  onResolve?: (escalationId: string, resolution: string) => Promise<void>
  onDismiss?: (escalationId: string, reason: string) => Promise<void>
  canRespond?: boolean
}

export default function EscalationReview({ 
  escalation, 
  onRespond, 
  onResolve, 
  onDismiss,
  canRespond = false 
}: EscalationReviewProps) {
  const [response, setResponse] = useState('')
  const [resolution, setResolution] = useState('')
  const [dismissReason, setDismissReason] = useState('')
  const [activeAction, setActiveAction] = useState<'respond' | 'resolve' | 'dismiss' | null>(null)
  const [isSubmitting, setIsSubmitting] = useState(false)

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

  const getReasonLabel = (reason: string) => {
    return reason.replace(/([A-Z])/g, ' $1').trim()
  }

  const handleSubmit = async (action: 'respond' | 'resolve' | 'dismiss') => {
    setIsSubmitting(true)
    try {
      switch (action) {
        case 'respond':
          if (onRespond && response.trim()) {
            await onRespond(escalation.id, response)
            setResponse('')
          }
          break
        case 'resolve':
          if (onResolve && resolution.trim()) {
            await onResolve(escalation.id, resolution)
            setResolution('')
          }
          break
        case 'dismiss':
          if (onDismiss && dismissReason.trim()) {
            await onDismiss(escalation.id, dismissReason)
            setDismissReason('')
          }
          break
      }
      setActiveAction(null)
    } catch (error) {
      console.error('Failed to submit action:', error)
    } finally {
      setIsSubmitting(false)
    }
  }

  return (
    <GlassCard className="p-6">
      <div className="flex items-start justify-between mb-4">
        <div className="flex items-center space-x-3">
          <AlertTriangle className="h-5 w-5 text-orange-500" />
          <div>
            <h3 className="font-semibold text-gray-900">
              {getReasonLabel(escalation.reason)}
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

      <div className="space-y-4">
        <div>
          <h4 className="font-medium text-gray-900 mb-2">Description</h4>
          <div className="bg-gray-50 p-4 rounded-lg">
            <p className="text-gray-700">{escalation.description}</p>
          </div>
        </div>

        <div className="flex items-center justify-between text-sm text-gray-600">
          <div className="flex items-center">
            <User className="h-4 w-4 mr-1" />
            <span>User #{escalation.escalated_by.slice(-8)}</span>
          </div>
          <div className="flex items-center">
            <Calendar className="h-4 w-4 mr-1" />
            <span>{formatDate(escalation.created_at)}</span>
          </div>
        </div>

        {escalation.resolution && (
          <div className="mt-4 p-4 bg-green-50 border border-green-200 rounded-lg">
            <h4 className="font-medium text-green-800 mb-2">Resolution</h4>
            <p className="text-green-700 text-sm">{escalation.resolution}</p>
            {escalation.resolved_at && (
              <p className="text-green-600 text-xs mt-2">
                Resolved on {formatDate(escalation.resolved_at)}
              </p>
            )}
          </div>
        )}

        {canRespond && escalation.status === 'Open' && (
          <div className="mt-6 space-y-4">
            {!activeAction ? (
              <div className="flex space-x-3">
                <button
                  onClick={() => setActiveAction('respond')}
                  className="btn-secondary flex items-center text-sm"
                >
                  <MessageSquare className="h-4 w-4 mr-2" />
                  Respond
                </button>
                <button
                  onClick={() => setActiveAction('resolve')}
                  className="bg-green-600 hover:bg-green-700 text-white font-semibold py-2 px-4 rounded-lg transition-colors flex items-center text-sm"
                >
                  <CheckCircle className="h-4 w-4 mr-2" />
                  Resolve
                </button>
                <button
                  onClick={() => setActiveAction('dismiss')}
                  className="bg-red-600 hover:bg-red-700 text-white font-semibold py-2 px-4 rounded-lg transition-colors flex items-center text-sm"
                >
                  <XCircle className="h-4 w-4 mr-2" />
                  Dismiss
                </button>
              </div>
            ) : (
              <motion.div
                initial={{ opacity: 0, y: 10 }}
                animate={{ opacity: 1, y: 0 }}
                className="space-y-4"
              >
                <div>
                  <label className="block text-sm font-medium text-gray-700 mb-2">
                    {activeAction === 'respond' && 'Your Response'}
                    {activeAction === 'resolve' && 'Resolution Details'}
                    {activeAction === 'dismiss' && 'Dismissal Reason'}
                  </label>
                  <textarea
                    rows={4}
                    value={
                      activeAction === 'respond' ? response :
                      activeAction === 'resolve' ? resolution :
                      dismissReason
                    }
                    onChange={(e) => {
                      if (activeAction === 'respond') setResponse(e.target.value)
                      else if (activeAction === 'resolve') setResolution(e.target.value)
                      else setDismissReason(e.target.value)
                    }}
                    className="input-field resize-none"
                    placeholder={
                      activeAction === 'respond' ? 'Provide your response to this escalation...' :
                      activeAction === 'resolve' ? 'Explain how this issue has been resolved...' :
                      'Explain why this escalation is being dismissed...'
                    }
                  />
                </div>

                <div className="flex space-x-3">
                  <GoldButton
                    onClick={() => handleSubmit(activeAction)}
                    disabled={isSubmitting || (
                      activeAction === 'respond' ? !response.trim() :
                      activeAction === 'resolve' ? !resolution.trim() :
                      !dismissReason.trim()
                    )}
                    className="flex items-center"
                  >
                    {isSubmitting ? (
                      <div className="animate-spin rounded-full h-4 w-4 border-b-2 border-white mr-2"></div>
                    ) : (
                      <Send className="h-4 w-4 mr-2" />
                    )}
                    {activeAction === 'respond' && 'Send Response'}
                    {activeAction === 'resolve' && 'Mark Resolved'}
                    {activeAction === 'dismiss' && 'Dismiss Escalation'}
                  </GoldButton>
                  
                  <button
                    onClick={() => setActiveAction(null)}
                    className="px-4 py-2 border border-gray-300 text-gray-700 rounded-lg hover:bg-gray-50 transition-colors"
                  >
                    Cancel
                  </button>
                </div>
              </motion.div>
            )}
          </div>
        )}
      </div>
    </GlassCard>
  )
}