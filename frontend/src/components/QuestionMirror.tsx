'use client'

import { useState, useEffect } from 'react'
import { motion } from 'framer-motion'
import { HelpCircle, Loader, RefreshCw } from 'lucide-react'
import GlassCard from './GlassCard'
import { aiClient } from '@/services/ai'

interface QuestionMirrorProps {
  claim: string
  onQuestionGenerated?: (question: string) => void
}

export default function QuestionMirror({ claim, onQuestionGenerated }: QuestionMirrorProps) {
  const [question, setQuestion] = useState<string>('')
  const [isLoading, setIsLoading] = useState(false)
  const [error, setError] = useState<string>('')

  const generateQuestion = async () => {
    if (!claim.trim()) return

    setIsLoading(true)
    setError('')

    try {
      const generatedQuestion = await aiClient.generateQuestionMirror(claim)
      setQuestion(generatedQuestion)
      onQuestionGenerated?.(generatedQuestion)
    } catch (err) {
      setError('Failed to generate question. Please try again.')
      console.error('Question generation error:', err)
    } finally {
      setIsLoading(false)
    }
  }

  useEffect(() => {
    if (claim.trim()) {
      generateQuestion()
    }
  }, [claim])

  if (!claim.trim()) {
    return null
  }

  return (
    <GlassCard className="p-6">
      <div className="flex items-center justify-between mb-4">
        <div className="flex items-center">
          <HelpCircle className="h-5 w-5 text-primary-600 mr-2" />
          <h3 className="text-lg font-semibold text-gray-900">Question Mirror</h3>
        </div>
        
        <button
          onClick={generateQuestion}
          disabled={isLoading}
          className="p-2 text-gray-500 hover:text-primary-600 transition-colors disabled:opacity-50"
          title="Regenerate question"
        >
          <RefreshCw className={`h-4 w-4 ${isLoading ? 'animate-spin' : ''}`} />
        </button>
      </div>

      <div className="mb-4">
        <p className="text-sm text-gray-600 mb-2">Original Claim:</p>
        <div className="bg-gray-50 p-3 rounded-lg">
          <p className="text-gray-800 italic">"{claim}"</p>
        </div>
      </div>

      <div>
        <p className="text-sm text-gray-600 mb-2">Verification Question:</p>
        
        {isLoading ? (
          <div className="flex items-center justify-center py-8">
            <Loader className="h-6 w-6 animate-spin text-primary-600 mr-2" />
            <span className="text-gray-600">Generating question...</span>
          </div>
        ) : error ? (
          <motion.div
            className="bg-red-50 border border-red-200 rounded-lg p-4"
            initial={{ opacity: 0, y: 10 }}
            animate={{ opacity: 1, y: 0 }}
          >
            <p className="text-red-700 text-sm">{error}</p>
          </motion.div>
        ) : question ? (
          <motion.div
            className="bg-primary-50 border border-primary-200 rounded-lg p-4"
            initial={{ opacity: 0, y: 10 }}
            animate={{ opacity: 1, y: 0 }}
          >
            <p className="text-primary-800 font-medium">{question}</p>
          </motion.div>
        ) : (
          <div className="bg-gray-50 border border-gray-200 rounded-lg p-4">
            <p className="text-gray-500 italic">No question generated yet</p>
          </div>
        )}
      </div>

      <div className="mt-4 text-xs text-gray-500">
        <p>
          The Question Mirror helps frame the claim as a specific, verifiable question 
          to guide the fact-checking process.
        </p>
      </div>
    </GlassCard>
  )
}