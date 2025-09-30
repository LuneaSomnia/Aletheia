'use client'

import { motion } from 'framer-motion'
import { ExternalLink, Star, TrendingUp } from 'lucide-react'

interface EvidenceReviewProps {
  evidence: Array<{
    source_url: string
    description: string
    credibility_score: number
    relevance_score: number
  }>
}

export default function EvidenceReview({ evidence }: EvidenceReviewProps) {
  const getScoreColor = (score: number) => {
    if (score >= 0.8) return 'text-green-600'
    if (score >= 0.6) return 'text-yellow-600'
    if (score >= 0.4) return 'text-orange-600'
    return 'text-red-600'
  }

  const getScoreLabel = (score: number) => {
    if (score >= 0.8) return 'High'
    if (score >= 0.6) return 'Medium'
    if (score >= 0.4) return 'Low'
    return 'Very Low'
  }

  return (
    <div>
      <h3 className="font-semibold text-gray-900 mb-4 flex items-center">
        <Star className="h-5 w-5 text-primary-600 mr-2" />
        Supporting Evidence ({evidence.length})
      </h3>
      
      <div className="space-y-4">
        {evidence.map((item, index) => (
          <motion.div
            key={index}
            className="border border-gray-200 rounded-lg p-4 hover:border-primary-300 transition-colors"
            initial={{ opacity: 0, y: 10 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.3, delay: index * 0.1 }}
          >
            <div className="flex items-start justify-between mb-3">
              <a
                href={item.source_url}
                target="_blank"
                rel="noopener noreferrer"
                className="text-primary-600 hover:text-primary-700 font-medium flex items-center group"
              >
                <ExternalLink className="h-4 w-4 mr-2 group-hover:scale-110 transition-transform" />
                <span className="truncate max-w-md">
                  {new URL(item.source_url).hostname}
                </span>
              </a>
              
              <div className="flex items-center space-x-3 text-sm">
                <div className="flex items-center">
                  <Star className="h-3 w-3 mr-1 text-gray-400" />
                  <span className={`font-medium ${getScoreColor(item.credibility_score)}`}>
                    {getScoreLabel(item.credibility_score)}
                  </span>
                </div>
                <div className="flex items-center">
                  <TrendingUp className="h-3 w-3 mr-1 text-gray-400" />
                  <span className={`font-medium ${getScoreColor(item.relevance_score)}`}>
                    {getScoreLabel(item.relevance_score)}
                  </span>
                </div>
              </div>
            </div>
            
            <p className="text-gray-700 text-sm leading-relaxed">
              {item.description}
            </p>
            
            <div className="mt-3 flex items-center space-x-4 text-xs text-gray-500">
              <div className="flex items-center">
                <div className="w-2 h-2 rounded-full bg-blue-400 mr-1"></div>
                Credibility: {Math.round(item.credibility_score * 100)}%
              </div>
              <div className="flex items-center">
                <div className="w-2 h-2 rounded-full bg-purple-400 mr-1"></div>
                Relevance: {Math.round(item.relevance_score * 100)}%
              </div>
            </div>
          </motion.div>
        ))}
      </div>
      
      {evidence.length === 0 && (
        <div className="text-center py-8 text-gray-500">
          <Star className="h-12 w-12 mx-auto mb-3 text-gray-300" />
          <p>No evidence provided for this verdict</p>
        </div>
      )}
    </div>
  )
}