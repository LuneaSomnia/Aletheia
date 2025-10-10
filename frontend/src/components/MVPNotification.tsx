'use client'

import { motion } from 'framer-motion'
import { AlertCircle, FileImage, FileVideo, X, ArrowRight } from 'lucide-react'
import { useState } from 'react'

interface MVPNotificationProps {
  isOpen: boolean
  onClose: () => void
  onRedirectToTextClaim: () => void
}

export default function MVPNotification({ isOpen, onClose, onRedirectToTextClaim }: MVPNotificationProps) {
  if (!isOpen) return null

  return (
    <motion.div
      className="fixed inset-0 bg-black bg-opacity-50 flex items-center justify-center z-50 p-4"
      initial={{ opacity: 0 }}
      animate={{ opacity: 1 }}
      exit={{ opacity: 0 }}
    >
      <motion.div
        className="bg-white rounded-2xl shadow-2xl max-w-md w-full p-6"
        initial={{ scale: 0.9, opacity: 0 }}
        animate={{ scale: 1, opacity: 1 }}
        exit={{ scale: 0.9, opacity: 0 }}
      >
        {/* Header */}
        <div className="flex items-center justify-between mb-4">
          <div className="flex items-center">
            <div className="p-2 bg-amber-100 rounded-lg mr-3">
              <AlertCircle className="h-6 w-6 text-amber-600" />
            </div>
            <h3 className="text-lg font-semibold text-gray-900">
              Feature Under Development
            </h3>
          </div>
          <button
            onClick={onClose}
            className="text-gray-400 hover:text-gray-600 transition-colors"
          >
            <X className="h-5 w-5" />
          </button>
        </div>

        {/* Content */}
        <div className="mb-6">
          <p className="text-gray-600 mb-4">
            We apologize for the inconvenience, but image and video upload features are currently under development for our MVP release.
          </p>
          
          <div className="bg-amber-50 border border-amber-200 rounded-lg p-4 mb-4">
            <div className="flex items-center mb-2">
              <FileImage className="h-4 w-4 text-amber-600 mr-2" />
              <FileVideo className="h-4 w-4 text-amber-600 mr-2" />
              <span className="text-sm font-medium text-amber-800">
                Image & Video Features Coming Soon
              </span>
            </div>
            <p className="text-sm text-amber-700">
              Our team is working on sophisticated AI models that can accurately analyze and verify image and video content. 
              These features will be available in a future update once the technology is ready.
            </p>
          </div>

          <p className="text-gray-600 text-sm mb-4">
            For now, you can:
          </p>
          
          <ul className="text-sm text-gray-600 space-y-2 mb-4">
            <li className="flex items-start">
              <span className="w-2 h-2 bg-primary-500 rounded-full mt-2 mr-3 flex-shrink-0"></span>
              Submit text-based claims for verification
            </li>
            <li className="flex items-start">
              <span className="w-2 h-2 bg-primary-500 rounded-full mt-2 mr-3 flex-shrink-0"></span>
              Provide URLs to existing images/videos as references
            </li>
            <li className="flex items-start">
              <span className="w-2 h-2 bg-primary-500 rounded-full mt-2 mr-3 flex-shrink-0"></span>
              Use our gamified learning gym to improve your fact-checking skills
            </li>
          </ul>
        </div>

        {/* Actions */}
        <div className="flex gap-3">
          <button
            onClick={onClose}
            className="flex-1 px-4 py-2 border border-gray-300 text-gray-700 rounded-lg hover:bg-gray-50 transition-colors"
          >
            I Understand
          </button>
          <button
            onClick={onRedirectToTextClaim}
            className="flex-1 px-4 py-2 bg-primary-500 text-white rounded-lg hover:bg-primary-600 transition-colors flex items-center justify-center"
          >
            Submit Text Claim
            <ArrowRight className="h-4 w-4 ml-2" />
          </button>
        </div>
      </motion.div>
    </motion.div>
  )
}
