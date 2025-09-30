'use client'

import { motion } from 'framer-motion'
import { 
  CheckCircle, 
  XCircle, 
  AlertTriangle, 
  HelpCircle, 
  Star,
  ExternalLink,
  User,
  Calendar
} from 'lucide-react'
import GlassCard from './GlassCard'
import EvidenceReview from './EvidenceReview'
import { formatDate, formatVerdictCategory } from '@/utils/formatters'

interface FactCheckResultProps {
  verdict: {
    id: string
    claim_id: string
    aletheian_id: string
    category: string
    confidence_score: number
    evidence: Array<{
      source_url: string
      description: string
      credibility_score: number
      relevance_score: number
    }>
    summary: string
    reasoning: string
    created_at: bigint
    version: number
    flagged: boolean
  }
}

export default function FactCheckResult({ verdict }: FactCheckResultProps) {
  const getVerdictIcon = (category: string) => {
    switch (category) {
      case 'True':
        return CheckCircle
      case 'False':
        return XCircle
      case 'PartiallyTrue':
      case 'Misleading':
        return AlertTriangle
      default:
        return HelpCircle
    }
  }

  const getVerdictColor = (category: string) => {
    switch (category) {
      case 'True':
        return 'text-green-600 bg-green-50 border-green-200'
      case 'False':
        return 'text-red-600 bg-red-50 border-red-200'
      case 'PartiallyTrue':
        return 'text-yellow-600 bg-yellow-50 border-yellow-200'
      case 'Misleading':
        return 'text-orange-600 bg-orange-50 border-orange-200'
      case 'Unverifiable':
        return 'text-gray-600 bg-gray-50 border-gray-200'
      case 'SatireParody':
        return 'text-purple-600 bg-purple-50 border-purple-200'
      default:
        return 'text-gray-600 bg-gray-50 border-gray-200'
    }
  }

  const getConfidenceColor = (score: number) => {
    if (score >= 0.8) return 'text-green-600'
    if (score >= 0.6) return 'text-yellow-600'
    if (score >= 0.4) return 'text-orange-600'
    return 'text-red-600'
  }

  const VerdictIcon = getVerdictIcon(verdict.category)

  return (
    <GlassCard className="p-8">
      <div className="flex items-center mb-6">
        <VerdictIcon className="h-6 w-6 text-primary-600 mr-3" />
        <h2 className="text-2xl font-semibold text-gray-900">Fact-Check Result</h2>
      </div>

      {/* Verdict Summary */}
      <div className="mb-8">
        <div className="flex items-center justify-between mb-4">
          <div className="flex items-center space-x-4">
            <span className={`px-4 py-2 rounded-full font-semibold border ${getVerdictColor(verdict.category)}`}>
              {formatVerdictCategory(verdict.category)}
            </span>
            <div className="flex items-center space-x-2">
              <span className="text-sm text-gray-600">Confidence:</span>
              <span className={`font-semibold ${getConfidenceColor(verdict.confidence_score)}`}>
                {Math.round(verdict.confidence_score * 100)}%
              </span>
            </div>
          </div>
          
          <div className="text-right text-sm text-gray-600">
            <div className="flex items-center">
              <Calendar className="h-4 w-4 mr-1" />
              {formatDate(verdict.created_at)}
            </div>
          </div>
        </div>

        <div className="bg-gray-50 p-6 rounded-lg">
          <h3 className="font-semibold text-gray-900 mb-3">Summary</h3>
          <p className="text-gray-800 leading-relaxed">{verdict.summary}</p>
        </div>
      </div>

      {/* Detailed Reasoning */}
      <div className="mb-8">
        <h3 className="font-semibold text-gray-900 mb-4">Detailed Analysis</h3>
        <div className="bg-white border border-gray-200 rounded-lg p-6">
          <p className="text-gray-700 leading-relaxed whitespace-pre-wrap">
            {verdict.reasoning}
          </p>
        </div>
      </div>

      {/* Evidence */}
      {verdict.evidence.length > 0 && (
        <div className="mb-8">
          <EvidenceReview evidence={verdict.evidence} />
        </div>
      )}

      {/* Aletheian Info */}
      <div className="border-t border-gray-200 pt-6">
        <div className="flex items-center justify-between text-sm text-gray-600">
          <div className="flex items-center">
            <User className="h-4 w-4 mr-2" />
            <span>Verified by Expert Aletheian</span>
          </div>
          <div className="flex items-center space-x-4">
            <span>Version {verdict.version}</span>
            <span>ID: {verdict.id.slice(-8)}</span>
          </div>
        </div>
      </div>
    </GlassCard>
  )
}