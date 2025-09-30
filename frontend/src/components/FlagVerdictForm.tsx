'use client'

import { useState } from 'react'
import { motion } from 'framer-motion'
import { Flag, TriangleAlert as AlertTriangle, Send, X } from 'lucide-react'
import GlassCard from './GlassCard'
import GoldButton from './GoldButton'

interface FlagVerdictFormProps {
  verdictId: string
  onSubmit: (flagData: FlagData) => Promise<void>
  onCancel: () => void
  isVisible: boolean
}

interface FlagData {
  reason: string
  description: string
  severity: 'low' | 'medium' | 'high'
}

export default function FlagVerdictForm({ 
  verdictId, 
  onSubmit, 
  onCancel, 
  isVisible 
}: FlagVerdictFormProps) {
  const [formData, setFormData] = useState<FlagData>({
    reason: '',
    description: '',
    severity: 'medium'
  })
  const [isSubmitting, setIsSubmitting] = useState(false)

  const flagReasons = [
    { value: 'inappropriate_content', label: 'Inappropriate Content' },
    { value: 'biased_analysis', label: 'Biased Analysis' },
    { value: 'insufficient_evidence', label: 'Insufficient Evidence' },
    { value: 'factual_errors', label: 'Factual Errors' },
    { value: 'unprofessional_language', label: 'Unprofessional Language' },
    { value: 'conflict_of_interest', label: 'Conflict of Interest' },
    { value: 'other', label: 'Other' }
  ]

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault()
    
    if (!formData.reason || !formData.description.trim()) {
      return
    }

    setIsSubmitting(true)
    try {
      await onSubmit(formData)
      // Reset form
      setFormData({
        reason: '',
        description: '',
        severity: 'medium'
      })
    } catch (error) {
      console.error('Failed to submit flag:', error)
    } finally {
      setIsSubmitting(false)
    }
  }

  const handleInputChange = (field: keyof FlagData, value: string) => {
    setFormData(prev => ({ ...prev, [field]: value }))
  }

  if (!isVisible) return null

  return (
    <motion.div
      className="fixed inset-0 bg-black bg-opacity-50 z-50 flex items-center justify-center p-6"
      initial={{ opacity: 0 }}
      animate={{ opacity: 1 }}
      exit={{ opacity: 0 }}
    >
      <motion.div
        className="max-w-md w-full"
        initial={{ scale: 0.9, opacity: 0 }}
        animate={{ scale: 1, opacity: 1 }}
        exit={{ scale: 0.9, opacity: 0 }}
      >
        <GlassCard className="p-8">
          <div className="flex items-center justify-between mb-6">
            <div className="flex items-center">
              <Flag className="h-6 w-6 text-red-600 mr-3" />
              <h2 className="text-xl font-semibold text-gray-900">Flag Verdict</h2>
            </div>
            <button
              onClick={onCancel}
              className="text-gray-500 hover:text-gray-700"
            >
              <X className="h-5 w-5" />
            </button>
          </div>

          <div className="mb-6 p-4 bg-red-50 border border-red-200 rounded-lg">
            <div className="flex items-center">
              <AlertTriangle className="h-5 w-5 text-red-600 mr-2" />
              <p className="text-red-800 text-sm">
                Flagging should only be used for serious violations of our guidelines.
              </p>
            </div>
          </div>

          <form onSubmit={handleSubmit} className="space-y-6">
            <div>
              <label className="block text-sm font-medium text-gray-700 mb-2">
                Reason for Flagging *
              </label>
              <select
                value={formData.reason}
                onChange={(e) => handleInputChange('reason', e.target.value)}
                className="input-field"
                required
              >
                <option value="">Select a reason</option>
                {flagReasons.map((reason) => (
                  <option key={reason.value} value={reason.value}>
                    {reason.label}
                  </option>
                ))}
              </select>
            </div>

            <div>
              <label className="block text-sm font-medium text-gray-700 mb-2">
                Severity Level
              </label>
              <div className="grid grid-cols-3 gap-3">
                {[
                  { value: 'low', label: 'Low', color: 'yellow' },
                  { value: 'medium', label: 'Medium', color: 'orange' },
                  { value: 'high', label: 'High', color: 'red' }
                ].map((severity) => (
                  <button
                    key={severity.value}
                    type="button"
                    onClick={() => handleInputChange('severity', severity.value)}
                    className={`p-3 border-2 rounded-lg text-center transition-all ${
                      formData.severity === severity.value
                        ? `border-${severity.color}-500 bg-${severity.color}-50 text-${severity.color}-800`
                        : 'border-gray-200 hover:border-gray-300'
                    }`}
                  >
                    <div className="font-medium text-sm">{severity.label}</div>
                  </button>
                ))}
              </div>
            </div>

            <div>
              <label className="block text-sm font-medium text-gray-700 mb-2">
                Detailed Description *
              </label>
              <textarea
                rows={4}
                value={formData.description}
                onChange={(e) => handleInputChange('description', e.target.value)}
                className="input-field resize-none"
                placeholder="Please provide specific details about why you're flagging this verdict..."
                required
              />
            </div>

            <div className="flex space-x-4">
              <GoldButton
                type="submit"
                disabled={isSubmitting || !formData.reason || !formData.description.trim()}
                className="flex-1 flex items-center justify-center"
              >
                {isSubmitting ? (
                  <div className="animate-spin rounded-full h-4 w-4 border-b-2 border-white mr-2"></div>
                ) : (
                  <Flag className="h-4 w-4 mr-2" />
                )}
                Submit Flag
              </GoldButton>
              
              <button
                type="button"
                onClick={onCancel}
                className="flex-1 px-4 py-2 border border-gray-300 text-gray-700 rounded-lg hover:bg-gray-50 transition-colors"
              >
                Cancel
              </button>
            </div>
          </form>

          <div className="mt-6 text-xs text-gray-500">
            <p>
              False flagging may result in penalties to your account. 
              Please only flag content that genuinely violates our guidelines.
            </p>
          </div>
        </GlassCard>
      </motion.div>
    </motion.div>
  )
}