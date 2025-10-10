'use client'

import { useState } from 'react'
import { motion } from 'framer-motion'
import { useRouter } from 'next/navigation'
import { ArrowLeft, CircleCheck as CheckCircle } from 'lucide-react'
import Link from 'next/link'
import ClaimForm from '@/components/ClaimForm'
import QuestionMirror from '@/components/QuestionMirror'
import GlassCard from '@/components/GlassCard'
import MVPNotification from '@/components/MVPNotification'
import { useAuth, useNotifications } from '@/state/hooks'
import { claimClient } from '@/services/claim'

export default function SubmitClaimPage() {
  const { user } = useAuth()
  const { showSuccess, showError } = useNotifications()
  const router = useRouter()
  const [isLoading, setIsLoading] = useState(false)
  const [submittedClaim, setSubmittedClaim] = useState<any>(null)
  const [currentClaim, setCurrentClaim] = useState('')
  const [showMVPNotification, setShowMVPNotification] = useState(false)

  const handleSubmitClaim = async (claimData: any) => {
    if (!user) {
      showError('Error', 'You must be logged in to submit a claim')
      return
    }

    setIsLoading(true)
    
    try {
      const claim = await claimClient.submitClaim(
        user.id,
        claimData.content,
        claimData.source,
        claimData.context,
        claimData.category,
        claimData.mediaUrls
      )
      
      setSubmittedClaim(claim)
      showSuccess(
        'Claim Submitted!', 
        'Your claim has been submitted successfully and will be assigned to an Aletheian for verification.'
      )
      
    } catch (error) {
      console.error('Failed to submit claim:', error)
      showError(
        'Submission Failed', 
        'There was an error submitting your claim. Please try again.'
      )
    } finally {
      setIsLoading(false)
    }
  }

  const handleFileUploadAttempt = () => {
    setShowMVPNotification(true)
  }

  const handleRedirectToTextClaim = () => {
    setShowMVPNotification(false)
    // Focus on the claim content textarea
    const textarea = document.getElementById('content') as HTMLTextAreaElement
    if (textarea) {
      textarea.focus()
    }
  }

  if (!user) {
    return (
      <div className="min-h-screen flex items-center justify-center">
        <div className="text-center">
          <h1 className="text-2xl font-bold text-gray-900 mb-4">Access Denied</h1>
          <p className="text-gray-600 mb-4">Please log in to submit a claim.</p>
          <Link href="/login" className="btn-primary">
            Login
          </Link>
        </div>
      </div>
    )
  }

  if (submittedClaim) {
    return (
      <div className="min-h-screen bg-gradient-to-br from-slate-50 to-blue-50 p-6">
        <div className="max-w-4xl mx-auto">
          <motion.div
            className="text-center"
            initial={{ opacity: 0, y: 20 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.6 }}
          >
            <GlassCard className="p-8">
              <div className="mb-6">
                <CheckCircle className="h-16 w-16 text-green-500 mx-auto mb-4" />
                <h1 className="text-3xl font-bold text-gray-900 mb-2">
                  Claim Submitted Successfully!
                </h1>
                <p className="text-gray-600">
                  Your claim has been added to the verification queue and will be assigned to a qualified Aletheian.
                </p>
              </div>

              <div className="bg-gray-50 rounded-lg p-6 mb-6 text-left">
                <h3 className="font-semibold text-gray-900 mb-2">Submitted Claim:</h3>
                <p className="text-gray-700 mb-4">"{submittedClaim.content}"</p>
                
                <div className="grid md:grid-cols-2 gap-4 text-sm">
                  <div>
                    <span className="font-medium text-gray-600">Claim ID:</span>
                    <span className="ml-2 text-gray-900">{submittedClaim.id}</span>
                  </div>
                  <div>
                    <span className="font-medium text-gray-600">Category:</span>
                    <span className="ml-2 text-gray-900">{submittedClaim.category}</span>
                  </div>
                  <div>
                    <span className="font-medium text-gray-600">Status:</span>
                    <span className="ml-2 text-blue-600 font-medium">{submittedClaim.status}</span>
                  </div>
                  <div>
                    <span className="font-medium text-gray-600">Submitted:</span>
                    <span className="ml-2 text-gray-900">
                      {new Date(Number(submittedClaim.created_at) / 1000000).toLocaleString()}
                    </span>
                  </div>
                </div>
              </div>

              <div className="space-y-4">
                <h3 className="text-lg font-semibold text-gray-900">What happens next?</h3>
                <div className="grid md:grid-cols-3 gap-4 text-sm">
                  <div className="text-center p-4 bg-blue-50 rounded-lg">
                    <div className="w-8 h-8 bg-blue-500 text-white rounded-full flex items-center justify-center mx-auto mb-2 text-sm font-bold">1</div>
                    <h4 className="font-medium text-gray-900 mb-1">Assignment</h4>
                    <p className="text-gray-600">Your claim will be assigned to a qualified Aletheian</p>
                  </div>
                  <div className="text-center p-4 bg-yellow-50 rounded-lg">
                    <div className="w-8 h-8 bg-yellow-500 text-white rounded-full flex items-center justify-center mx-auto mb-2 text-sm font-bold">2</div>
                    <h4 className="font-medium text-gray-900 mb-1">Verification</h4>
                    <p className="text-gray-600">The Aletheian will research and analyze your claim</p>
                  </div>
                  <div className="text-center p-4 bg-green-50 rounded-lg">
                    <div className="w-8 h-8 bg-green-500 text-white rounded-full flex items-center justify-center mx-auto mb-2 text-sm font-bold">3</div>
                    <h4 className="font-medium text-gray-900 mb-1">Results</h4>
                    <p className="text-gray-600">You'll receive a detailed verdict with evidence</p>
                  </div>
                </div>
              </div>

              <div className="flex flex-col sm:flex-row gap-4 justify-center mt-8">
                <Link href="/user/dashboard" className="btn-primary">
                  Back to Dashboard
                </Link>
                <Link href={`/user/claim-details/${submittedClaim.id}`} className="btn-secondary">
                  Track This Claim
                </Link>
                <button
                  onClick={() => {
                    setSubmittedClaim(null)
                    setCurrentClaim('')
                  }}
                  className="bg-white border border-gray-300 text-gray-700 hover:bg-gray-50 font-semibold py-2 px-4 rounded-lg transition-colors"
                >
                  Submit Another Claim
                </button>
              </div>
            </GlassCard>
          </motion.div>
        </div>
      </div>
    )
  }

  return (
    <div className="min-h-screen bg-gradient-to-br from-slate-50 to-blue-50 p-6">
      <div className="max-w-6xl mx-auto">
        {/* Header */}
        <motion.div
          className="mb-8"
          initial={{ opacity: 0, y: 20 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.6 }}
        >
          <Link 
            href="/user/dashboard"
            className="inline-flex items-center text-primary-600 hover:text-primary-700 mb-4"
          >
            <ArrowLeft className="h-4 w-4 mr-2" />
            Back to Dashboard
          </Link>
          
          <h1 className="text-4xl font-bold text-gray-900 mb-2">
            Submit a Claim for Verification
          </h1>
          <p className="text-gray-600">
            Provide detailed information about the claim you'd like our expert Aletheians to fact-check.
          </p>
        </motion.div>

        <div className="grid lg:grid-cols-2 gap-8">
          {/* Claim Form */}
          <motion.div
            initial={{ opacity: 0, x: -20 }}
            animate={{ opacity: 1, x: 0 }}
            transition={{ duration: 0.6, delay: 0.1 }}
          >
                <ClaimForm
                  onSubmit={handleSubmitClaim}
                  isLoading={isLoading}
                  setCurrentClaim={setCurrentClaim}
                  onFileUploadAttempt={handleFileUploadAttempt}
                />
          </motion.div>

          {/* Question Mirror & Guidelines */}
          <div className="space-y-6">
            <motion.div
              initial={{ opacity: 0, x: 20 }}
              animate={{ opacity: 1, x: 0 }}
              transition={{ duration: 0.6, delay: 0.2 }}
            >
              <QuestionMirror 
                claim={currentClaim}
                onQuestionGenerated={(question) => {
                  console.log('Generated question:', question)
                }}
              />
            </motion.div>

            <motion.div
              initial={{ opacity: 0, x: 20 }}
              animate={{ opacity: 1, x: 0 }}
              transition={{ duration: 0.6, delay: 0.3 }}
            >
              <GlassCard className="p-6">
                <h3 className="text-lg font-semibold text-gray-900 mb-4">
                  Submission Guidelines
                </h3>
                
                <div className="space-y-4 text-sm">
                  <div>
                    <h4 className="font-medium text-gray-900 mb-1">Be Specific</h4>
                    <p className="text-gray-600">
                      Provide clear, specific claims that can be verified with evidence.
                    </p>
                  </div>
                  
                  <div>
                    <h4 className="font-medium text-gray-900 mb-1">Include Sources</h4>
                    <p className="text-gray-600">
                      If you have a source for the claim, include the URL to help our Aletheians.
                    </p>
                  </div>
                  
                  <div>
                    <h4 className="font-medium text-gray-900 mb-1">Add Context</h4>
                    <p className="text-gray-600">
                      Provide background information that might be relevant to the verification.
                    </p>
                  </div>
                  
                  <div>
                    <h4 className="font-medium text-gray-900 mb-1">Choose Category</h4>
                    <p className="text-gray-600">
                      Select the most appropriate category to help match with specialized Aletheians.
                    </p>
                  </div>
                </div>
                
                <div className="mt-6 p-4 bg-blue-50 rounded-lg">
                  <p className="text-blue-800 text-sm">
                    <strong>Tip:</strong> The more information you provide, the more thorough 
                    and accurate the fact-checking process will be.
                  </p>
                </div>
              </GlassCard>
            </motion.div>
          </div>
        </div>
      </div>

      {/* MVP Notification Modal */}
      <MVPNotification
        isOpen={showMVPNotification}
        onClose={() => setShowMVPNotification(false)}
        onRedirectToTextClaim={handleRedirectToTextClaim}
      />
    </div>
  )
}