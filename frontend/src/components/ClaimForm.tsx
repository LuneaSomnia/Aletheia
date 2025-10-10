'use client'

import { useState } from 'react'
import { motion } from 'framer-motion'
import { Upload, Link, Tag, FileText, CircleAlert as AlertCircle } from 'lucide-react'
import GlassCard from './GlassCard'
import GoldButton from './GoldButton'
import { CLAIM_CATEGORIES } from '@/utils/constants'
import { ClaimCategory } from '@/services/claim'

interface ClaimFormProps {
  onSubmit: (claimData: ClaimFormData) => Promise<void>
  isLoading?: boolean
  setCurrentClaim?: (claim: string) => void
  onFileUploadAttempt?: () => void
}

interface ClaimFormData {
  content: string
  source?: string
  context?: string
  category: ClaimCategory
  mediaUrls: string[]
}

export default function ClaimForm({ onSubmit, isLoading = false, onFileUploadAttempt }: ClaimFormProps) {
  const [formData, setFormData] = useState<ClaimFormData>({
    content: '',
    source: '',
    context: '',
    category: 'Other',
    mediaUrls: [],
  })
  const [errors, setErrors] = useState<Record<string, string>>({})
  const [mediaUrl, setMediaUrl] = useState('')

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault()
    
    // Validate form
    const newErrors: Record<string, string> = {}
    
    if (!formData.content.trim()) {
      newErrors.content = 'Claim content is required'
    } else if (formData.content.length < 10) {
      newErrors.content = 'Claim must be at least 10 characters long'
    }
    
    if (formData.source && !isValidUrl(formData.source)) {
      newErrors.source = 'Please enter a valid URL'
    }
    
    setErrors(newErrors)
    
    if (Object.keys(newErrors).length === 0) {
      try {
        await onSubmit(formData)
        // Reset form on success
        setFormData({
          content: '',
          source: '',
          context: '',
          category: 'Other',
          mediaUrls: [],
        })
        setMediaUrl('')
      } catch (error) {
        // Error handling is done by parent component
      }
    }
  }

  const handleInputChange = (field: keyof ClaimFormData, value: any) => {
    setFormData(prev => ({ ...prev, [field]: value }))
    // Clear error when user starts typing
    if (errors[field]) {
      setErrors(prev => ({ ...prev, [field]: '' }))
    }
  }

  const addMediaUrl = () => {
    if (mediaUrl.trim() && isValidUrl(mediaUrl)) {
      setFormData(prev => ({
        ...prev,
        mediaUrls: [...prev.mediaUrls, mediaUrl.trim()]
      }))
      setMediaUrl('')
      // Update current claim for Question Mirror
      setCurrentClaim?.(formData.content)
    }
  }

  const removeMediaUrl = (index: number) => {
    setFormData(prev => ({
      ...prev,
      mediaUrls: prev.mediaUrls.filter((_, i) => i !== index)
    }))
  }

  const isValidUrl = (string: string) => {
    try {
      new URL(string)
      return true
    } catch (_) {
      return false
    }
  }

  return (
    <GlassCard className="p-8">
      <div className="mb-6">
        <h2 className="text-2xl font-bold text-gray-900 mb-2">Submit a Claim</h2>
        <p className="text-gray-600">
          Provide detailed information about the claim you'd like fact-checked
        </p>
      </div>

      <form onSubmit={handleSubmit} className="space-y-6">
        {/* Claim Content */}
        <div>
          <label htmlFor="content" className="block text-sm font-medium text-gray-700 mb-2">
            <FileText className="inline h-4 w-4 mr-1" />
            Claim Content *
          </label>
          <textarea
            id="content"
            rows={4}
            value={formData.content}
            onChange={(e) => handleInputChange('content', e.target.value)}
            className={`input-field resize-none ${errors.content ? 'border-red-300' : ''}`}
            placeholder="Enter the claim you want fact-checked..."
            disabled={isLoading}
          />
          {errors.content && (
            <motion.p 
              className="mt-1 text-sm text-red-600 flex items-center"
              initial={{ opacity: 0, y: -10 }}
              animate={{ opacity: 1, y: 0 }}
            >
              <AlertCircle className="h-4 w-4 mr-1" />
              {errors.content}
            </motion.p>
          )}
          <p className="mt-1 text-sm text-gray-500">
            {formData.content.length}/1000 characters
          </p>
        </div>

        {/* Category */}
        <div>
          <label htmlFor="category" className="block text-sm font-medium text-gray-700 mb-2">
            <Tag className="inline h-4 w-4 mr-1" />
            Category
          </label>
          <select
            id="category"
            value={formData.category}
            onChange={(e) => handleInputChange('category', e.target.value as ClaimCategory)}
            className="input-field"
            disabled={isLoading}
          >
            {CLAIM_CATEGORIES.map(category => (
              <option key={category} value={category}>
                {category === 'Other' ? 'Other' : category}
              </option>
            ))}
          </select>
        </div>

        {/* Source URL */}
        <div>
          <label htmlFor="source" className="block text-sm font-medium text-gray-700 mb-2">
            <Link className="inline h-4 w-4 mr-1" />
            Source URL (Optional)
          </label>
          <input
            id="source"
            type="url"
            value={formData.source}
            onChange={(e) => handleInputChange('source', e.target.value)}
            className={`input-field ${errors.source ? 'border-red-300' : ''}`}
            placeholder="https://example.com/article"
            disabled={isLoading}
          />
          {errors.source && (
            <motion.p 
              className="mt-1 text-sm text-red-600 flex items-center"
              initial={{ opacity: 0, y: -10 }}
              animate={{ opacity: 1, y: 0 }}
            >
              <AlertCircle className="h-4 w-4 mr-1" />
              {errors.source}
            </motion.p>
          )}
        </div>

        {/* Context */}
        <div>
          <label htmlFor="context" className="block text-sm font-medium text-gray-700 mb-2">
            Additional Context (Optional)
          </label>
          <textarea
            id="context"
            rows={3}
            value={formData.context}
            onChange={(e) => handleInputChange('context', e.target.value)}
            className="input-field resize-none"
            placeholder="Provide any additional context that might help with fact-checking..."
            disabled={isLoading}
          />
        </div>

        {/* Media URLs - MVP VERSION */}
        <div>
          <label className="block text-sm font-medium text-gray-700 mb-2">
            <Upload className="inline h-4 w-4 mr-1" />
            Media URLs (Optional) - MVP Mode
          </label>
          
          {/* MVP Notice */}
          <div className="mb-4 p-4 bg-amber-50 border border-amber-200 rounded-lg">
            <div className="flex items-start">
              <AlertCircle className="h-5 w-5 text-amber-600 mt-0.5 mr-3 flex-shrink-0" />
              <div className="text-sm">
                <p className="font-medium text-amber-800 mb-1">
                  Media Upload Features Under Development
                </p>
                <p className="text-amber-700">
                  For the MVP version, we only support text-based claims with optional media URLs. 
                  Image and video upload features are currently being developed and will be available in a future update.
                </p>
                <p className="text-amber-700 mt-2">
                  You can still provide URLs to existing images/videos for reference, but file uploads are not available yet.
                </p>
              </div>
            </div>
          </div>
          
          <div className="flex gap-2 mb-2">
            <input
              type="url"
              value={mediaUrl}
              onChange={(e) => setMediaUrl(e.target.value)}
              className="input-field flex-1"
              placeholder="https://example.com/image.jpg (URL only, no file upload)"
              disabled={isLoading}
            />
            <button
              type="button"
              onClick={addMediaUrl}
              disabled={!mediaUrl.trim() || !isValidUrl(mediaUrl) || isLoading}
              className="px-4 py-2 bg-secondary-500 text-white rounded-lg hover:bg-secondary-600 disabled:opacity-50 disabled:cursor-not-allowed"
            >
              Add URL
            </button>
          </div>
          
          {/* File Upload Button - Triggers MVP Notification */}
          <div className="mb-2">
            <button
              type="button"
              onClick={onFileUploadAttempt}
              disabled={isLoading}
              className="w-full px-4 py-2 border-2 border-dashed border-gray-300 rounded-lg text-gray-600 hover:border-primary-400 hover:text-primary-600 transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
            >
              <div className="flex items-center justify-center">
                <Upload className="h-4 w-4 mr-2" />
                <span>Click to Upload Image/Video (Coming Soon)</span>
              </div>
            </button>
          </div>
          
          {formData.mediaUrls.length > 0 && (
            <div className="space-y-2">
              <p className="text-xs text-gray-500 mb-2">
                Added media URLs (MVP mode - URLs only, no file uploads):
              </p>
              {formData.mediaUrls.map((url, index) => (
                <motion.div
                  key={index}
                  className="flex items-center justify-between bg-gray-50 p-2 rounded-lg border-l-4 border-amber-400"
                  initial={{ opacity: 0, scale: 0.95 }}
                  animate={{ opacity: 1, scale: 1 }}
                >
                  <span className="text-sm text-gray-600 truncate flex-1 mr-2">
                    {url}
                  </span>
                  <button
                    type="button"
                    onClick={() => removeMediaUrl(index)}
                    className="text-red-500 hover:text-red-700 text-sm"
                    disabled={isLoading}
                  >
                    Remove
                  </button>
                </motion.div>
              ))}
            </div>
          )}
        </div>

        {/* Submit Button */}
        <div className="flex justify-end">
          <GoldButton
            type="submit"
            disabled={isLoading || !formData.content.trim()}
            className="px-8 py-3"
          >
            {isLoading ? (
              <div className="flex items-center">
                <div className="animate-spin rounded-full h-4 w-4 border-b-2 border-white mr-2"></div>
                Submitting...
              </div>
            ) : (
              'Submit Claim'
            )}
          </GoldButton>
        </div>
      </form>
    </GlassCard>
  )
}