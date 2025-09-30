'use client'

import { useState, useEffect } from 'react'
import { motion } from 'framer-motion'
import Link from 'next/link'
import { ArrowLeft, User, Mail, Calendar, Award, CreditCard as Edit, Save, X, Star, Shield, Target, TrendingUp } from 'lucide-react'
import GlassCard from '@/components/GlassCard'
import GoldButton from '@/components/GoldButton'
import ReputationBadge from '@/components/ReputationBadge'
import ProgressBar from '@/components/ProgressBar'
import { useAuth, useProfile, useNotifications } from '@/state/hooks'
import { aletheianClient } from '@/services/aletheian'
import { formatDate } from '@/utils/formatters'

export default function AletheianProfilePage() {
  const { user } = useAuth()
  const { aletheianProfile } = useProfile()
  const { showSuccess, showError } = useNotifications()
  const [isEditing, setIsEditing] = useState(false)
  const [isLoading, setIsLoading] = useState(false)
  const [formData, setFormData] = useState({
    specializations: [] as string[],
    bio: '',
    experience: '',
    credentials: ''
  })

  const specializationOptions = [
    'Politics',
    'Health & Medicine',
    'Science & Research',
    'Technology',
    'Environment & Climate',
    'Economics & Finance',
    'Social Issues',
    'Other'
  ]

  useEffect(() => {
    if (aletheianProfile) {
      setFormData({
        specializations: aletheianProfile.specializations,
        bio: '',
        experience: '',
        credentials: ''
      })
    }
  }, [aletheianProfile])

  const handleSave = async () => {
    if (!user || !aletheianProfile) return

    setIsLoading(true)
    try {
      const updatedProfile = {
        ...aletheianProfile,
        specializations: formData.specializations
      }
      
      await aletheianClient.updateProfile(updatedProfile)
      setIsEditing(false)
      showSuccess('Profile Updated', 'Your profile has been updated successfully')
    } catch (error) {
      console.error('Failed to update profile:', error)
      showError('Update Failed', 'Failed to update your profile')
    } finally {
      setIsLoading(false)
    }
  }

  const handleSpecializationChange = (specialization: string) => {
    setFormData(prev => ({
      ...prev,
      specializations: prev.specializations.includes(specialization)
        ? prev.specializations.filter(s => s !== specialization)
        : [...prev.specializations, specialization]
    }))
  }

  if (!user || !aletheianProfile) {
    return (
      <div className="min-h-screen flex items-center justify-center">
        <div className="text-center">
          <h1 className="text-2xl font-bold text-gray-900 mb-4">Profile Not Found</h1>
          <p className="text-gray-600 mb-4">Unable to load your Aletheian profile.</p>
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
                Aletheian Profile
              </h1>
              <div className="flex items-center space-x-4">
                <ReputationBadge 
                  rank={aletheianProfile.rank} 
                  score={aletheianProfile.reputation_score} 
                />
                <span className="text-gray-600">
                  {aletheianProfile.total_claims_processed} claims verified
                </span>
              </div>
            </div>
            <button
              onClick={() => setIsEditing(!isEditing)}
              className="btn-secondary flex items-center"
            >
              {isEditing ? (
                <>
                  <X className="h-4 w-4 mr-2" />
                  Cancel
                </>
              ) : (
                <>
                  <Edit className="h-4 w-4 mr-2" />
                  Edit Profile
                </>
              )}
            </button>
          </div>
        </motion.div>

        <div className="grid lg:grid-cols-3 gap-8">
          {/* Main Profile */}
          <div className="lg:col-span-2 space-y-8">
            {/* Basic Information */}
            <motion.div
              initial={{ opacity: 0, y: 20 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.6, delay: 0.1 }}
            >
              <GlassCard className="p-8">
                <h2 className="text-2xl font-semibold text-gray-900 mb-6">
                  Professional Information
                </h2>

                <div className="space-y-6">
                  <div>
                    <label className="block text-sm font-medium text-gray-700 mb-2">
                      <Mail className="inline h-4 w-4 mr-1" />
                      Email Address
                    </label>
                    <div className="p-3 bg-gray-50 rounded-lg text-gray-600">
                      {user.email}
                    </div>
                  </div>

                  <div>
                    <label className="block text-sm font-medium text-gray-700 mb-2">
                      <Calendar className="inline h-4 w-4 mr-1" />
                      Aletheian Since
                    </label>
                    <div className="p-3 bg-gray-50 rounded-lg text-gray-600">
                      {formatDate(user.created_at)}
                    </div>
                  </div>

                  <div>
                    <label className="block text-sm font-medium text-gray-700 mb-2">
                      Areas of Expertise
                    </label>
                    {isEditing ? (
                      <div className="grid grid-cols-2 gap-3">
                        {specializationOptions.map((specialization) => (
                          <label
                            key={specialization}
                            className={`flex items-center p-3 border rounded-lg cursor-pointer transition-colors ${
                              formData.specializations.includes(specialization)
                                ? 'border-secondary-500 bg-secondary-50'
                                : 'border-gray-300 hover:border-secondary-300'
                            }`}
                          >
                            <input
                              type="checkbox"
                              checked={formData.specializations.includes(specialization)}
                              onChange={() => handleSpecializationChange(specialization)}
                              className="sr-only"
                            />
                            <div className={`w-4 h-4 rounded border-2 mr-3 flex items-center justify-center ${
                              formData.specializations.includes(specialization)
                                ? 'border-secondary-500 bg-secondary-500'
                                : 'border-gray-300'
                            }`}>
                              {formData.specializations.includes(specialization) && (
                                <div className="w-2 h-2 bg-white rounded-full"></div>
                              )}
                            </div>
                            <span className="text-sm font-medium text-gray-700">{specialization}</span>
                          </label>
                        ))}
                      </div>
                    ) : (
                      <div className="flex flex-wrap gap-2">
                        {aletheianProfile.specializations.map((spec) => (
                          <span
                            key={spec}
                            className="px-3 py-1 bg-secondary-100 text-secondary-800 rounded-full text-sm"
                          >
                            {spec}
                          </span>
                        ))}
                      </div>
                    )}
                  </div>

                  {isEditing && (
                    <div className="flex justify-end space-x-4">
                      <button
                        onClick={() => setIsEditing(false)}
                        className="px-4 py-2 border border-gray-300 text-gray-700 rounded-lg hover:bg-gray-50"
                      >
                        Cancel
                      </button>
                      <GoldButton
                        onClick={handleSave}
                        disabled={isLoading}
                        className="flex items-center"
                      >
                        {isLoading ? (
                          <div className="animate-spin rounded-full h-4 w-4 border-b-2 border-white mr-2"></div>
                        ) : (
                          <Save className="h-4 w-4 mr-2" />
                        )}
                        Save Changes
                      </GoldButton>
                    </div>
                  )}
                </div>
              </GlassCard>
            </motion.div>

            {/* Performance Metrics */}
            <motion.div
              initial={{ opacity: 0, y: 20 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.6, delay: 0.2 }}
            >
              <GlassCard className="p-8">
                <h2 className="text-2xl font-semibold text-gray-900 mb-6">
                  Performance Metrics
                </h2>

                <div className="grid md:grid-cols-2 gap-6">
                  <div>
                    <h3 className="font-medium text-gray-900 mb-3">Accuracy Rate</h3>
                    <div className="flex items-center space-x-3">
                      <div className="flex-1">
                        <ProgressBar
                          current={aletheianProfile.accuracy_rate * 100}
                          max={100}
                          color="success"
                          size="sm"
                        />
                      </div>
                      <span className="text-lg font-bold text-green-600">
                        {Math.round(aletheianProfile.accuracy_rate * 100)}%
                      </span>
                    </div>
                  </div>

                  <div>
                    <h3 className="font-medium text-gray-900 mb-3">Reputation Score</h3>
                    <div className="flex items-center space-x-3">
                      <div className="flex-1">
                        <ProgressBar
                          current={aletheianProfile.reputation_score % 200}
                          max={200}
                          color="secondary"
                          size="sm"
                        />
                      </div>
                      <span className="text-lg font-bold text-secondary-600">
                        {aletheianProfile.reputation_score.toFixed(1)}
                      </span>
                    </div>
                  </div>
                </div>

                <div className="grid md:grid-cols-3 gap-6 mt-6">
                  <div className="text-center">
                    <div className="text-2xl font-bold text-primary-600 mb-1">
                      {aletheianProfile.total_claims_processed}
                    </div>
                    <div className="text-sm text-gray-600">Claims Processed</div>
                  </div>
                  
                  <div className="text-center">
                    <div className="text-2xl font-bold text-yellow-600 mb-1">
                      {aletheianProfile.badges.length}
                    </div>
                    <div className="text-sm text-gray-600">Badges Earned</div>
                  </div>
                  
                  <div className="text-center">
                    <div className="text-2xl font-bold text-red-600 mb-1">
                      {aletheianProfile.warnings}
                    </div>
                    <div className="text-sm text-gray-600">Warnings</div>
                  </div>
                </div>
              </GlassCard>
            </motion.div>
          </div>

          {/* Sidebar */}
          <div className="space-y-8">
            {/* Badges & Achievements */}
            <motion.div
              initial={{ opacity: 0, x: 20 }}
              animate={{ opacity: 1, x: 0 }}
              transition={{ duration: 0.6, delay: 0.3 }}
            >
              <GlassCard className="p-6">
                <div className="flex items-center mb-4">
                  <Award className="h-5 w-5 text-primary-600 mr-2" />
                  <h3 className="text-lg font-semibold text-gray-900">Badges & Achievements</h3>
                </div>
                
                <div className="space-y-3">
                  {aletheianProfile.badges.length > 0 ? (
                    aletheianProfile.badges.map((badge, index) => (
                      <div key={index} className="flex items-center p-3 bg-yellow-50 rounded-lg">
                        <Star className="h-5 w-5 text-yellow-500 mr-3" />
                        <span className="text-sm font-medium text-yellow-800">{badge}</span>
                      </div>
                    ))
                  ) : (
                    <p className="text-gray-500 text-sm text-center py-4">
                      Complete more verifications to earn badges!
                    </p>
                  )}
                </div>
              </GlassCard>
            </motion.div>

            {/* Account Status */}
            <motion.div
              initial={{ opacity: 0, x: 20 }}
              animate={{ opacity: 1, x: 0 }}
              transition={{ duration: 0.6, delay: 0.4 }}
            >
              <GlassCard className="p-6">
                <div className="flex items-center mb-4">
                  <Shield className="h-5 w-5 text-primary-600 mr-2" />
                  <h3 className="text-lg font-semibold text-gray-900">Account Status</h3>
                </div>
                
                <div className="space-y-3 text-sm">
                  <div className="flex justify-between">
                    <span className="text-gray-600">Status</span>
                    <span className={`font-medium ${aletheianProfile.is_approved ? 'text-green-600' : 'text-yellow-600'}`}>
                      {aletheianProfile.is_approved ? 'Approved' : 'Pending'}
                    </span>
                  </div>
                  <div className="flex justify-between">
                    <span className="text-gray-600">Rank</span>
                    <span className="font-medium text-gray-900">{aletheianProfile.rank}</span>
                  </div>
                  <div className="flex justify-between">
                    <span className="text-gray-600">User ID</span>
                    <span className="font-mono text-xs text-gray-500">{user.id.slice(-12)}</span>
                  </div>
                  <div className="flex justify-between">
                    <span className="text-gray-600">Stripe Connected</span>
                    <span className={`font-medium ${aletheianProfile.stripe_account_id ? 'text-green-600' : 'text-red-600'}`}>
                      {aletheianProfile.stripe_account_id ? 'Yes' : 'No'}
                    </span>
                  </div>
                </div>
              </GlassCard>
            </motion.div>

            {/* Quick Actions */}
            <motion.div
              initial={{ opacity: 0, x: 20 }}
              animate={{ opacity: 1, x: 0 }}
              transition={{ duration: 0.6, delay: 0.5 }}
            >
              <GlassCard className="p-6">
                <h3 className="text-lg font-semibold text-gray-900 mb-4">Quick Actions</h3>
                
                <div className="space-y-3">
                  <Link href="/aletheian/settings" className="block">
                    <button className="w-full text-left p-3 rounded-lg border border-gray-200 hover:border-primary-300 transition-colors">
                      <div className="font-medium text-gray-900">Account Settings</div>
                      <div className="text-sm text-gray-600">Manage your account preferences</div>
                    </button>
                  </Link>
                  
                  <Link href="/aletheian/finance" className="block">
                    <button className="w-full text-left p-3 rounded-lg border border-gray-200 hover:border-primary-300 transition-colors">
                      <div className="font-medium text-gray-900">View Earnings</div>
                      <div className="text-sm text-gray-600">Check your payment history</div>
                    </button>
                  </Link>
                  
                  <Link href="/aletheian/assigned-claims" className="block">
                    <button className="w-full text-left p-3 rounded-lg border border-gray-200 hover:border-primary-300 transition-colors">
                      <div className="font-medium text-gray-900">Assigned Claims</div>
                      <div className="text-sm text-gray-600">View your current assignments</div>
                    </button>
                  </Link>
                </div>
              </GlassCard>
            </motion.div>
          </div>
        </div>
      </div>
    </div>
  )
}