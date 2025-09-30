'use client'

import { motion } from 'framer-motion'
import Link from 'next/link'
import { Calendar, User, Tag, ExternalLink, Flag, AlertTriangle } from 'lucide-react'
import GlassCard from './GlassCard'
import ClaimStatus from './ClaimStatus'
import { Claim } from '@/services/claim'
import { formatDate, formatClaimCategory } from '@/utils/formatters'
import { truncateText } from '@/utils/helpers'

interface ClaimRecordProps {
  claim: Claim
  showActions?: boolean
  compact?: boolean
  onClick?: () => void
}

export default function ClaimRecord({ 
  claim, 
  showActions = true, 
  compact = false,
  onClick 
}: ClaimRecordProps) {
  const handleClick = () => {
    if (onClick) {
      onClick()
    }
  }

  const CardComponent = onClick ? motion.div : GlassCard

  return (
    <CardComponent
      className={`p-6 ${onClick ? 'glass-card rounded-xl cursor-pointer card-hover' : ''} ${compact ? 'p-4' : ''}`}
      onClick={handleClick}
      whileHover={onClick ? { scale: 1.02 } : undefined}
      transition={{ duration: 0.2 }}
    >
      <div className="flex items-start justify-between mb-4">
        <div className="flex-1">
          <div className="flex items-center gap-2 mb-2">
            <ClaimStatus status={claim.status} />
            {claim.flagged && (
              <div className="flex items-center text-red-600 text-sm">
                <Flag className="h-4 w-4 mr-1" />
                Flagged
              </div>
            )}
          </div>
          
          <h3 className={`font-semibold text-gray-900 mb-2 ${compact ? 'text-base' : 'text-lg'}`}>
            {truncateText(claim.content, compact ? 80 : 120)}
          </h3>
          
          <div className="flex flex-wrap items-center gap-4 text-sm text-gray-600">
            <div className="flex items-center">
              <Calendar className="h-4 w-4 mr-1" />
              {formatDate(claim.created_at)}
            </div>
            
            <div className="flex items-center">
              <Tag className="h-4 w-4 mr-1" />
              {formatClaimCategory(claim.category)}
            </div>
            
            {claim.assigned_aletheian && (
              <div className="flex items-center">
                <User className="h-4 w-4 mr-1" />
                Assigned
              </div>
            )}
          </div>
        </div>
        
        {!compact && (
          <div className="ml-4 text-right">
            <div className="text-sm text-gray-500 mb-1">
              Version {claim.version}
            </div>
            {claim.source && (
              <a
                href={claim.source}
                target="_blank"
                rel="noopener noreferrer"
                className="text-primary-600 hover:text-primary-700 text-sm flex items-center"
                onClick={(e) => e.stopPropagation()}
              >
                <ExternalLink className="h-3 w-3 mr-1" />
                Source
              </a>
            )}
          </div>
        )}
      </div>

      {!compact && claim.context && (
        <div className="mb-4">
          <p className="text-sm text-gray-600">
            <strong>Context:</strong> {truncateText(claim.context, 150)}
          </p>
        </div>
      )}

      {claim.verdict && (
        <div className="mb-4 p-3 bg-gray-50 rounded-lg">
          <div className="flex items-center justify-between mb-2">
            <span className="text-sm font-medium text-gray-700">Verdict</span>
            <span className={`text-sm px-2 py-1 rounded-full ${getVerdictColor(claim.verdict.category)}`}>
              {formatVerdictCategory(claim.verdict.category)}
            </span>
          </div>
          <p className="text-sm text-gray-600">
            {truncateText(claim.verdict.summary, 100)}
          </p>
          <div className="mt-2 text-xs text-gray-500">
            Confidence: {Math.round(claim.verdict.confidence_score * 100)}%
          </div>
        </div>
      )}

      {claim.media_urls.length > 0 && (
        <div className="mb-4">
          <div className="text-sm text-gray-600 mb-2">
            {claim.media_urls.length} media file{claim.media_urls.length > 1 ? 's' : ''} attached
          </div>
        </div>
      )}

      {showActions && (
        <div className="flex items-center justify-between pt-4 border-t border-gray-200">
          <div className="flex items-center gap-2">
            {claim.status === 'Completed' && (
              <Link
                href={`/user/claim-details/${claim.id}`}
                className="text-primary-600 hover:text-primary-700 text-sm font-medium"
                onClick={(e) => e.stopPropagation()}
              >
                View Details
              </Link>
            )}
            
            {claim.status === 'Completed' && !claim.flagged && (
              <button
                className="text-orange-600 hover:text-orange-700 text-sm font-medium flex items-center"
                onClick={(e) => {
                  e.stopPropagation()
                  // Handle escalation
                }}
              >
                <AlertTriangle className="h-4 w-4 mr-1" />
                Escalate
              </button>
            )}
          </div>
          
          <div className="text-xs text-gray-500">
            ID: {claim.id.slice(-8)}
          </div>
        </div>
      )}
    </CardComponent>
  )
}

function getVerdictColor(category: string): string {
  const colors = {
    'True': 'text-green-700 bg-green-100',
    'False': 'text-red-700 bg-red-100',
    'PartiallyTrue': 'text-yellow-700 bg-yellow-100',
    'Misleading': 'text-orange-700 bg-orange-100',
    'Unverifiable': 'text-gray-700 bg-gray-100',
    'SatireParody': 'text-purple-700 bg-purple-100',
  }
  return colors[category as keyof typeof colors] || 'text-gray-700 bg-gray-100'
}

function formatVerdictCategory(category: string): string {
  const labels = {
    'True': 'True',
    'False': 'False',
    'PartiallyTrue': 'Partially True',
    'Misleading': 'Misleading',
    'Unverifiable': 'Unverifiable',
    'SatireParody': 'Satire/Parody',
  }
  return labels[category as keyof typeof labels] || category
}