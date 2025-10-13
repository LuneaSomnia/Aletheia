'use client'

import { useState, useEffect } from 'react'
import { motion } from 'framer-motion'
import Link from 'next/link'
import { useSearchParams } from 'next/navigation'
import { 
  ArrowLeft, 
  Clock, 
  Target, 
  FileText, 
  ExternalLink,
  Save,
  Send,
  Star,
  Plus,
  Trash2
} from 'lucide-react'
import GlassCard from '@/components/GlassCard'
import GoldButton from '@/components/GoldButton'
import QuestionMirror from '@/components/QuestionMirror'
import TimerBadge from '@/components/TimerBadge'
import { useAuth, useNotifications } from '@/state/hooks'
import { claimClient } from '@/services/claim'
import { formatDate, formatClaimCategory } from '@/utils/formatters'

export default function CurrentClaimPage() {
  const { user } = useAuth()
  const { showSuccess, showError } = useNotifications()
  const searchParams = useSearchParams()
  const claimId = searchParams.get('id')
  
  const [claim, setClaim] = useState<any>(null)
  const [isLoading, setIsLoading] = useState(true)
  const [verdict, setVerdict] = useState({
    category: '',
    confidence_score: 0.5,
    summary: '',
    reasoning: '',
    evidence: [] as Array<{
      source_url: string
      description: string
      credibility_score: number
      relevance_score: number
    }>
  })
  const [newEvidence, setNewEvidence] = useState({
    source_url: '',
    description: '',
    credibility_score: 0.8,
    relevance_score: 0.8
  })
  const [isSubmitting, setIsSubmitting] = useState(false)

  useEffect(() => {
    if (claimId) {
      loadClaim()
    }
  }, [claimId])

  const loadClaim = async () => {
    if (!claimId) return

    try {
      setIsLoading(true)
      // Mock claim data for now - replace with actual canister calls
      const mockClaim = {
        id: claimId,
        user_id: 'user_123',
        content: 'Electric vehicles are better for the environment than gas cars',
        source: 'https://example.com/ev-study',
        context: 'Saw this claim on social media and want to verify it',
        category: 'Environment',
        status: 'Assigned',
        created_at: BigInt(Date.now() * 1000000),
        assigned_aletheian: user?.id,
        flagged: false,
        version: 1,
        media_urls: ['https://example.com/ev-chart.jpg'],
        verdict: null
      }
      const claimData = mockClaim
      setClaim(claimData)
      
      // If claim already has a verdict, load it
      if (claimData.verdict) {
        setVerdict({
          category: claimData.verdict.category,
          confidence_score: claimData.verdict.confidence_score,
          summary: claimData.verdict.summary,
          reasoning: claimData.verdict.reasoning,
          evidence: claimData.verdict.evidence
        })
      }
    } catch (error) {
      console.error('Failed to load claim:', error)
      showError('Error', 'Failed to load claim details')
    } finally {
      setIsLoading(false)
    }
  }

  const addEvidence = () => {
    if (!newEvidence.source_url || !newEvidence.description) {
      showError('Error', 'Please fill in all evidence fields')
      return
    }

    setVerdict(prev => ({
      ...prev,
      evidence: [...prev.evidence, { ...newEvidence }]
    }))

    setNewEvidence({
      source_url: '',
      description: '',
      credibility_score: 0.8,
      relevance_score: 0.8
    })
  }

  const removeEvidence = (index: number) => {
    setVerdict(prev => ({
      ...prev,
      evidence: prev.evidence.filter((_, i) => i !== index)
    }))
  }

  const submitVerdict = async () => {
    if (!claim || !user) return

    if (!verdict.category || !verdict.summary || !verdict.reasoning) {
      showError('Error', 'Please complete all required fields')
      return
    }

    setIsSubmitting(true)
    try {
      const verdictData = {
        id: `verdict_${claim.id}_${Date.now()}`,
        claim_id: claim.id,
        aletheian_id: user.id,
        category: verdict.category,
        confidence_score: verdict.confidence_score,
        evidence: verdict.evidence,
        summary: verdict.summary,
        reasoning: verdict.reasoning,
        created_at: BigInt(Date.now() * 1000000),
        version: 1,
        flagged: false
      }

      await claimClient.submitVerdict(verdictData)
      showSuccess('Verdict Submitted', 'Your fact-check verdict has been submitted successfully')
      
      // Redirect to dashboard
      window.location.href = '/aletheian/dashboard'
    } catch (error) {
      console.error('Failed to submit verdict:', error)
      showError('Submission Failed', 'Failed to submit your verdict')
    } finally {
      setIsSubmitting(false)
    }
  }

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

  if (isLoading) {
    return (
      <div className="min-h-screen bg-gradient-to-br from-indigo-50 to-purple-50 p-6">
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
          <p className="text-gray-600 mb-4">The claim you're looking for doesn't exist or isn't assigned to you.</p>
          <Link href="/aletheian/dashboard" className="btn-primary">
            Back to Dashboard
          </Link>
        </div>
      </div>
    )
  }

  return (
    <div className="min-h-screen bg-gradient-to-br from-indigo-50 to-purple-50 p-6">
      <div className="max-w-6xl mx-auto">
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
          
          <div className="flex items-center justify-between">
            <div>
              <h1 className="text-4xl font-bold text-gray-900 mb-2">
                Fact-Check Assignment
              </h1>
              <p className="text-gray-600">
                Analyze and verify the claim with evidence-based research
              </p>
            </div>
            <div className="text-right">
              <div className="text-sm text-gray-600 mb-1">Claim ID</div>
              <div className="font-mono text-xs text-gray-900">{claim.id.slice(-12)}</div>
              <div className="mt-3">
                <TimerBadge
                  startedAtNs={claim.created_at}
                  totalSeconds={600}
                  paused={false}
                />
              </div>
            </div>
          </div>
        </motion.div>

        {/* MVP Notice for Aletheians */}
        <motion.div
          className="mb-8"
          initial={{ opacity: 0, y: 20 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.6, delay: 0.2 }}
        >
          <div className="p-4 bg-blue-50 border border-blue-200 rounded-lg">
            <div className="flex items-start">
              <Target className="h-5 w-5 text-blue-600 mt-0.5 mr-3 flex-shrink-0" />
              <div className="text-sm">
                <p className="font-medium text-blue-800 mb-1">
                  MVP Mode - Media Processing Limited
                </p>
                <p className="text-blue-700">
                  For the MVP version, you can review text-based claims and media URLs provided by users. 
                  Advanced image and video analysis features are under development and will be available in future updates.
                </p>
              </div>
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
                  Claim to Verify
                </h2>

                <div className="space-y-6">
                  <div className="bg-blue-50 border border-blue-200 rounded-lg p-6">
                    <h3 className="font-semibold text-blue-900 mb-3">Claim Content</h3>
                    <p className="text-blue-800 text-lg leading-relaxed">
                      "{claim.content}"
                    </p>
                  </div>

                  <div className="grid md:grid-cols-3 gap-4">
                    <div>
                      <h4 className="font-medium text-gray-900 mb-2">Category</h4>
                      <span className="px-3 py-1 bg-blue-100 text-blue-800 rounded-full text-sm">
                        {formatClaimCategory(claim.category)}
                      </span>
                    </div>
                    
                    <div>
                      <h4 className="font-medium text-gray-900 mb-2">Submitted</h4>
                      <div className="flex items-center text-gray-600 text-sm">
                        <Clock className="h-4 w-4 mr-1" />
                        {formatDate(claim.created_at)}
                      </div>
                    </div>
                    
                    <div>
                      <h4 className="font-medium text-gray-900 mb-2">Status</h4>
                      <span className="px-3 py-1 bg-yellow-100 text-yellow-800 rounded-full text-sm">
                        {claim.status}
                      </span>
                    </div>
                  </div>

                  {claim.source && (
                    <div>
                      <h4 className="font-medium text-gray-900 mb-2">Source</h4>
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
                      <h4 className="font-medium text-gray-900 mb-2">Context</h4>
                      <div className="bg-gray-50 p-4 rounded-lg">
                        <p className="text-gray-700">{claim.context}</p>
                      </div>
                    </div>
                  )}
                </div>
              </GlassCard>
            </motion.div>

            {/* Question Mirror */}
            <motion.div
              initial={{ opacity: 0, y: 20 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.6, delay: 0.2 }}
            >
              <QuestionMirror claim={claim.content} />
            </motion.div>

            {/* Verdict Form */}
            <motion.div
              initial={{ opacity: 0, y: 20 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.6, delay: 0.3 }}
            >
              <GlassCard className="p-8">
                <h2 className="text-2xl font-semibold text-gray-900 mb-6">
                  Your Verdict
                </h2>

                <div className="space-y-6">
                  {/* Verdict Category */}
                  <div>
                    <label className="block text-sm font-medium text-gray-700 mb-3">
                      Verdict Category *
                    </label>
                    <div className="grid md:grid-cols-3 gap-3">
                      {[
                        { value: 'True', label: 'True', color: 'green' },
                        { value: 'False', label: 'False', color: 'red' },
                        { value: 'PartiallyTrue', label: 'Partially True', color: 'yellow' },
                        { value: 'Misleading', label: 'Misleading', color: 'orange' },
                        { value: 'Unverifiable', label: 'Unverifiable', color: 'gray' },
                        { value: 'SatireParody', label: 'Satire/Parody', color: 'purple' }
                      ].map((option) => (
                        <button
                          key={option.value}
                          onClick={() => setVerdict(prev => ({ ...prev, category: option.value }))}
                          className={`p-3 border-2 rounded-lg text-left transition-all ${
                            verdict.category === option.value
                              ? `border-${option.color}-500 bg-${option.color}-50 text-${option.color}-800`
                              : 'border-gray-200 hover:border-gray-300'
                          }`}
                        >
                          <div className="font-medium">{option.label}</div>
                        </button>
                      ))}
                    </div>
                  </div>

                  {/* Confidence Score */}
                  <div>
                    <label className="block text-sm font-medium text-gray-700 mb-2">
                      Confidence Score: {Math.round(verdict.confidence_score * 100)}%
                    </label>
                    <input
                      type="range"
                      min="0"
                      max="1"
                      step="0.01"
                      value={verdict.confidence_score}
                      onChange={(e) => setVerdict(prev => ({ ...prev, confidence_score: parseFloat(e.target.value) }))}
                      className="w-full h-2 bg-gray-200 rounded-lg appearance-none cursor-pointer"
                    />
                    <div className="flex justify-between text-xs text-gray-500 mt-1">
                      <span>Low Confidence</span>
                      <span>High Confidence</span>
                    </div>
                  </div>

                  {/* Summary */}
                  <div>
                    <label htmlFor="summary" className="block text-sm font-medium text-gray-700 mb-2">
                      Summary *
                    </label>
                    <textarea
                      id="summary"
                      rows={3}
                      value={verdict.summary}
                      onChange={(e) => setVerdict(prev => ({ ...prev, summary: e.target.value }))}
                      className="input-field resize-none"
                      placeholder="Provide a brief summary of your verdict..."
                    />
                  </div>

                  {/* Detailed Reasoning */}
                  <div>
                    <label htmlFor="reasoning" className="block text-sm font-medium text-gray-700 mb-2">
                      Detailed Reasoning *
                    </label>
                    <textarea
                      id="reasoning"
                      rows={6}
                      value={verdict.reasoning}
                      onChange={(e) => setVerdict(prev => ({ ...prev, reasoning: e.target.value }))}
                      className="input-field resize-none"
                      placeholder="Provide detailed reasoning for your verdict, including analysis of sources and methodology..."
                    />
                  </div>
                </div>
              </GlassCard>
            </motion.div>

            {/* Evidence Section */}
            <motion.div
              initial={{ opacity: 0, y: 20 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.6, delay: 0.4 }}
            >
              <GlassCard className="p-8">
                <h2 className="text-2xl font-semibold text-gray-900 mb-6">
                  Supporting Evidence
                </h2>

                {/* Add Evidence Form */}
                <div className="mb-6 p-4 bg-gray-50 rounded-lg">
                  <h3 className="font-medium text-gray-900 mb-4">Add Evidence</h3>
                  <div className="space-y-4">
                    <div>
                      <input
                        type="url"
                        value={newEvidence.source_url}
                        onChange={(e) => setNewEvidence(prev => ({ ...prev, source_url: e.target.value }))}
                        className="input-field"
                        placeholder="Source URL"
                      />
                    </div>
                    
                    <div>
                      <textarea
                        rows={2}
                        value={newEvidence.description}
                        onChange={(e) => setNewEvidence(prev => ({ ...prev, description: e.target.value }))}
                        className="input-field resize-none"
                        placeholder="Description of how this evidence supports or contradicts the claim..."
                      />
                    </div>
                    
                    <div className="grid md:grid-cols-2 gap-4">
                      <div>
                        <label className="block text-sm text-gray-600 mb-1">
                          Credibility: {Math.round(newEvidence.credibility_score * 100)}%
                        </label>
                        <input
                          type="range"
                          min="0"
                          max="1"
                          step="0.01"
                          value={newEvidence.credibility_score}
                          onChange={(e) => setNewEvidence(prev => ({ ...prev, credibility_score: parseFloat(e.target.value) }))}
                          className="w-full h-2 bg-gray-200 rounded-lg appearance-none cursor-pointer"
                        />
                      </div>
                      
                      <div>
                        <label className="block text-sm text-gray-600 mb-1">
                          Relevance: {Math.round(newEvidence.relevance_score * 100)}%
                        </label>
                        <input
                          type="range"
                          min="0"
                          max="1"
                          step="0.01"
                          value={newEvidence.relevance_score}
                          onChange={(e) => setNewEvidence(prev => ({ ...prev, relevance_score: parseFloat(e.target.value) }))}
                          className="w-full h-2 bg-gray-200 rounded-lg appearance-none cursor-pointer"
                        />
                      </div>
                    </div>
                    
                    <button
                      onClick={addEvidence}
                      className="btn-secondary flex items-center"
                    >
                      <Plus className="h-4 w-4 mr-2" />
                      Add Evidence
                    </button>
                  </div>
                </div>

                {/* Evidence List */}
                <div className="space-y-4">
                  {verdict.evidence.map((evidence, index) => (
                    <div key={index} className="border border-gray-200 rounded-lg p-4">
                      <div className="flex items-start justify-between mb-2">
                        <a
                          href={evidence.source_url}
                          target="_blank"
                          rel="noopener noreferrer"
                          className="text-primary-600 hover:text-primary-700 font-medium flex items-center"
                        >
                          <ExternalLink className="h-4 w-4 mr-2" />
                          {new URL(evidence.source_url).hostname}
                        </a>
                        <button
                          onClick={() => removeEvidence(index)}
                          className="text-red-500 hover:text-red-700"
                        >
                          <Trash2 className="h-4 w-4" />
                        </button>
                      </div>
                      <p className="text-gray-700 text-sm mb-2">{evidence.description}</p>
                      <div className="flex items-center space-x-4 text-xs text-gray-500">
                        <span>Credibility: {Math.round(evidence.credibility_score * 100)}%</span>
                        <span>Relevance: {Math.round(evidence.relevance_score * 100)}%</span>
                      </div>
                    </div>
                  ))}
                  
                  {verdict.evidence.length === 0 && (
                    <div className="text-center py-8 text-gray-500">
                      <Star className="h-12 w-12 mx-auto mb-3 text-gray-300" />
                      <p>No evidence added yet. Add sources to support your verdict.</p>
                    </div>
                  )}
                </div>
              </GlassCard>
            </motion.div>

            {/* Submit Section */}
            <motion.div
              initial={{ opacity: 0, y: 20 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.6, delay: 0.5 }}
            >
              <GlassCard className="p-8">
                <div className="flex items-center justify-between">
                  <div>
                    <h3 className="text-lg font-semibold text-gray-900 mb-2">
                      Ready to Submit?
                    </h3>
                    <p className="text-gray-600 text-sm">
                      Review your verdict carefully before submission. Once submitted, it will be published to the user.
                    </p>
                  </div>
                  
                  <div className="flex space-x-4">
                    <button
                      className="btn-secondary flex items-center"
                      disabled={isSubmitting}
                    >
                      <Save className="h-4 w-4 mr-2" />
                      Save Draft
                    </button>
                    
                    <GoldButton
                      onClick={submitVerdict}
                      disabled={isSubmitting || !verdict.category || !verdict.summary || !verdict.reasoning}
                      className="flex items-center"
                    >
                      {isSubmitting ? (
                        <div className="animate-spin rounded-full h-4 w-4 border-b-2 border-white mr-2"></div>
                      ) : (
                        <Send className="h-4 w-4 mr-2" />
                      )}
                      Submit Verdict
                    </GoldButton>
                  </div>
                </div>
              </GlassCard>
            </motion.div>
          </div>

          {/* Sidebar */}
          <div className="space-y-8">
            {/* Guidelines */}
            <motion.div
              initial={{ opacity: 0, x: 20 }}
              animate={{ opacity: 1, x: 0 }}
              transition={{ duration: 0.6, delay: 0.6 }}
            >
              <GlassCard className="p-6">
                <h3 className="text-lg font-semibold text-gray-900 mb-4">
                  Verification Guidelines
                </h3>
                
                <div className="space-y-4 text-sm">
                  <div>
                    <h4 className="font-medium text-gray-900 mb-1">Be Objective</h4>
                    <p className="text-gray-600">
                      Base your verdict solely on evidence, not personal beliefs or opinions.
                    </p>
                  </div>
                  
                  <div>
                    <h4 className="font-medium text-gray-900 mb-1">Cite Sources</h4>
                    <p className="text-gray-600">
                      Include credible sources that support your analysis and verdict.
                    </p>
                  </div>
                  
                  <div>
                    <h4 className="font-medium text-gray-900 mb-1">Be Thorough</h4>
                    <p className="text-gray-600">
                      Provide detailed reasoning that others can understand and verify.
                    </p>
                  </div>
                  
                  <div>
                    <h4 className="font-medium text-gray-900 mb-1">Consider Context</h4>
                    <p className="text-gray-600">
                      Take into account the context and nuances of the claim.
                    </p>
                  </div>
                </div>
              </GlassCard>
            </motion.div>

            {/* Progress Tracker */}
            <motion.div
              initial={{ opacity: 0, x: 20 }}
              animate={{ opacity: 1, x: 0 }}
              transition={{ duration: 0.6, delay: 0.7 }}
            >
              <GlassCard className="p-6">
                <h3 className="text-lg font-semibold text-gray-900 mb-4">
                  Completion Progress
                </h3>
                
                <div className="space-y-3">
                  <div className="flex items-center justify-between">
                    <span className="text-sm text-gray-600">Verdict Category</span>
                    {verdict.category ? (
                      <CheckCircle className="h-4 w-4 text-green-500" />
                    ) : (
                      <div className="h-4 w-4 border-2 border-gray-300 rounded-full"></div>
                    )}
                  </div>
                  
                  <div className="flex items-center justify-between">
                    <span className="text-sm text-gray-600">Summary</span>
                    {verdict.summary ? (
                      <CheckCircle className="h-4 w-4 text-green-500" />
                    ) : (
                      <div className="h-4 w-4 border-2 border-gray-300 rounded-full"></div>
                    )}
                  </div>
                  
                  <div className="flex items-center justify-between">
                    <span className="text-sm text-gray-600">Reasoning</span>
                    {verdict.reasoning ? (
                      <CheckCircle className="h-4 w-4 text-green-500" />
                    ) : (
                      <div className="h-4 w-4 border-2 border-gray-300 rounded-full"></div>
                    )}
                  </div>
                  
                  <div className="flex items-center justify-between">
                    <span className="text-sm text-gray-600">Evidence</span>
                    {verdict.evidence.length > 0 ? (
                      <CheckCircle className="h-4 w-4 text-green-500" />
                    ) : (
                      <div className="h-4 w-4 border-2 border-yellow-400 rounded-full"></div>
                    )}
                  </div>
                </div>
                
                <div className="mt-4 text-xs text-gray-500">
                  Evidence is recommended but not required for all verdicts.
                </div>
              </GlassCard>
            </motion.div>
          </div>
        </div>
      </div>
    </div>
  )
}