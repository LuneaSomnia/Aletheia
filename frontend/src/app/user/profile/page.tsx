'use client'

import { useState, useEffect } from 'react'
import { motion } from 'framer-motion'
import Link from 'next/link'
import { ArrowLeft, User, Mail, Calendar, Award, Edit, Save, X } from 'lucide-react'
import GlassCard from '@/components/GlassCard'
import GoldButton from '@/components/GoldButton'
import ProgressBar from '@/components/ProgressBar'
import { useAuth, useProfile, useNotifications } from '@/state/hooks'
import { userClient } from '@/services/user'
import { formatDate, formatXP, getXPForNextLevel } from '@/utils/formatters'

export default function UserProfilePage() {
  const { user } = useAuth()
  const { userProgress } = useProfile()
  const { showSuccess, showError } = useNotifications()
  const [isEditing, setIsEditing] = useState(false)
  const [isLoading, setIsLoading] = useState(false)
  const [formData, setFormData] = useState({
    firstName: '',
    lastName: '',
    bio: '',
    notificationPreferences: {
      emailUpdates: true,
      claimStatusUpdates: true,
      weeklyDigest: false,
    }
  })

  useEffect(() => {
    if (user) {
      // Initialize form data with user info
      const [firstName, lastName] = user.email.split('@')[0].split('.') || ['', '']
      setFormData(prev => ({
        ...prev,
        firstName: firstName || '',
        lastName: lastName || '',
      }))
    }
  }, [user])

  const handleSave = async () => {
    if (!user) return

    setIsLoading(true)
    try {
      // Update user profile
      const updatedUser = {
        ...user,
        // Add any additional profile fields here
      }
      
      await userClient.updateProfile(updatedUser)
      setIsEditing(false)
      showSuccess('Profile Updated', 'Your profile has been updated successfully')
    } catch (error) {
      console.error('Failed to update profile:', error)
      showError('Update Failed', 'Failed to update your profile')
    } finally {
      setIsLoading(false)
    }
  }

  const nextLevelXP = getXPForNextLevel(userProgress?.total_xp || 0)
  const currentLevelProgress = userProgress ? 
    ((userProgress.total_xp % 1000) / 1000) * 100 : 0

  if (!user) {
    return (
      <div className="min-h-screen flex items-center justify-center">
        <div className="text-center">
          <h1 className="text-2xl font-bold text-gray-900 mb-4">Access Denied</h1>
          <p className="text-gray-600 mb-4">Please log in to view your profile.</p>
          <Link href="/login" className="btn-primary">
            Login
          </Link>
        </div>
      </div>
    )
  }

  return (
    <div className="min-h-screen bg-gradient-to-br from-slate-50 to-blue-50 p-6">
      <div className="max-w-4xl mx-auto">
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
          
          <div className="flex items-center justify-between">
            <h1 className="text-4xl font-bold text-gray-900">
              Your Profile
            </h1>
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
          {/* Profile Information */}
          <div className="lg:col-span-2 space-y-8">
            <motion.div
              initial={{ opacity: 0, y: 20 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.6, delay: 0.1 }}
            >
              <GlassCard className="p-8">
                <h2 className="text-2xl font-semibold text-gray-900 mb-6">
                  Personal Information
                </h2>

                <div className="space-y-6">
                  <div className="grid md:grid-cols-2 gap-6">
                    <div>
                      <label className="block text-sm font-medium text-gray-700 mb-2">
                        First Name
                      </label>
                      {isEditing ? (
                        <input
                          type="text"
                          value={formData.firstName}
                          onChange={(e) => setFormData(prev => ({ ...prev, firstName: e.target.value }))}
                          className="input-field"
                          placeholder="Enter your first name"
                        />
                      ) : (
                        <div className="p-3 bg-gray-50 rounded-lg">
                          {formData.firstName || 'Not set'}
                        </div>
                      )}
                    </div>

                    <div>
                      <label className="block text-sm font-medium text-gray-700 mb-2">
                        Last Name
                      </label>
                      {isEditing ? (
                        <input
                          type="text"
                          value={formData.lastName}
                          onChange={(e) => setFormData(prev => ({ ...prev, lastName: e.target.value }))}
                          className="input-field"
                          placeholder="Enter your last name"
                        />
                      ) : (
                        <div className="p-3 bg-gray-50 rounded-lg">
                          {formData.lastName || 'Not set'}
                        </div>
                      )}
                    </div>
                  </div>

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
                      Member Since
                    </label>
                    <div className="p-3 bg-gray-50 rounded-lg text-gray-600">
                      {formatDate(user.created_at)}
                    </div>
                  </div>

                  <div>
                    <label className="block text-sm font-medium text-gray-700 mb-2">
                      Bio
                    </label>
                    {isEditing ? (
                      <textarea
                        rows={4}
                        value={formData.bio}
                        onChange={(e) => setFormData(prev => ({ ...prev, bio: e.target.value }))}
                        className="input-field resize-none"
                        placeholder="Tell us about yourself..."
                      />
                    ) : (
                      <div className="p-3 bg-gray-50 rounded-lg min-h-[100px]">
                        {formData.bio || 'No bio added yet'}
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

            {/* Notification Preferences */}
            <motion.div
              initial={{ opacity: 0, y: 20 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.6, delay: 0.2 }}
            >
              <GlassCard className="p-8">
                <h2 className="text-2xl font-semibold text-gray-900 mb-6">
                  Notification Preferences
                </h2>

                <div className="space-y-4">
                  <div className="flex items-center justify-between">
                    <div>
                      <h3 className="font-medium text-gray-900">Email Updates</h3>
                      <p className="text-sm text-gray-600">Receive email notifications for important updates</p>
                    </div>
                    <input
                      type="checkbox"
                      checked={formData.notificationPreferences.emailUpdates}
                      onChange={(e) => setFormData(prev => ({
                        ...prev,
                        notificationPreferences: {
                          ...prev.notificationPreferences,
                          emailUpdates: e.target.checked
                        }
                      }))}
                      className="h-4 w-4 text-primary-600 focus:ring-primary-500 border-gray-300 rounded"
                      disabled={!isEditing}
                    />
                  </div>

                  <div className="flex items-center justify-between">
                    <div>
                      <h3 className="font-medium text-gray-900">Claim Status Updates</h3>
                      <p className="text-sm text-gray-600">Get notified when your claims are updated</p>
                    </div>
                    <input
                      type="checkbox"
                      checked={formData.notificationPreferences.claimStatusUpdates}
                      onChange={(e) => setFormData(prev => ({
                        ...prev,
                        notificationPreferences: {
                          ...prev.notificationPreferences,
                          claimStatusUpdates: e.target.checked
                        }
                      }))}
                      className="h-4 w-4 text-primary-600 focus:ring-primary-500 border-gray-300 rounded"
                      disabled={!isEditing}
                    />
                  </div>

                  <div className="flex items-center justify-between">
                    <div>
                      <h3 className="font-medium text-gray-900">Weekly Digest</h3>
                      <p className="text-sm text-gray-600">Receive a weekly summary of platform activity</p>
                    </div>
                    <input
                      type="checkbox"
                      checked={formData.notificationPreferences.weeklyDigest}
                      onChange={(e) => setFormData(prev => ({
                        ...prev,
                        notificationPreferences: {
                          ...prev.notificationPreferences,
                          weeklyDigest: e.target.checked
                        }
                      }))}
                      className="h-4 w-4 text-primary-600 focus:ring-primary-500 border-gray-300 rounded"
                      disabled={!isEditing}
                    />
                  </div>
                </div>
              </GlassCard>
            </motion.div>
          </div>

          {/* Sidebar */}
          <div className="space-y-8">
            {/* Learning Progress */}
            <motion.div
              initial={{ opacity: 0, x: 20 }}
              animate={{ opacity: 1, x: 0 }}
              transition={{ duration: 0.6, delay: 0.3 }}
            >
              <GlassCard className="p-6">
                <div className="flex items-center mb-4">
                  <Award className="h-5 w-5 text-primary-600 mr-2" />
                  <h3 className="text-lg font-semibold text-gray-900">Learning Progress</h3>
                </div>
                
                <div className="space-y-4">
                  <div>
                    <div className="flex justify-between items-center mb-2">
                      <span className="text-sm font-medium text-gray-700">Level {userProgress?.level || 1}</span>
                      <span className="text-sm text-gray-600">{formatXP(userProgress?.total_xp || 0)}</span>
                    </div>
                    <ProgressBar
                      current={currentLevelProgress}
                      max={100}
                      showPercentage={false}
                      size="sm"
                    />
                    <div className="text-xs text-gray-500 mt-1">
                      {nextLevelXP > 0 ? `${nextLevelXP} XP to next level` : 'Max level reached!'}
                    </div>
                  </div>
                  
                  <div className="grid grid-cols-2 gap-4 text-center">
                    <div>
                      <div className="text-2xl font-bold text-secondary-600">
                        {userProgress?.completed_scenarios.length || 0}
                      </div>
                      <div className="text-xs text-gray-600">Scenarios</div>
                    </div>
                    <div>
                      <div className="text-2xl font-bold text-green-600">
                        {userProgress?.best_streak || 0}
                      </div>
                      <div className="text-xs text-gray-600">Best Streak</div>
                    </div>
                  </div>
                </div>
              </GlassCard>
            </motion.div>

            {/* Account Stats */}
            <motion.div
              initial={{ opacity: 0, x: 20 }}
              animate={{ opacity: 1, x: 0 }}
              transition={{ duration: 0.6, delay: 0.4 }}
            >
              <GlassCard className="p-6">
                <div className="flex items-center mb-4">
                  <User className="h-5 w-5 text-primary-600 mr-2" />
                  <h3 className="text-lg font-semibold text-gray-900">Account Stats</h3>
                </div>
                
                <div className="space-y-3 text-sm">
                  <div className="flex justify-between">
                    <span className="text-gray-600">Account Type</span>
                    <span className="font-medium text-gray-900">{user.role}</span>
                  </div>
                  <div className="flex justify-between">
                    <span className="text-gray-600">Status</span>
                    <span className={`font-medium ${user.is_active ? 'text-green-600' : 'text-red-600'}`}>
                      {user.is_active ? 'Active' : 'Inactive'}
                    </span>
                  </div>
                  <div className="flex justify-between">
                    <span className="text-gray-600">User ID</span>
                    <span className="font-mono text-xs text-gray-500">{user.id.slice(-12)}</span>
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
                  <Link href="/user/settings" className="block">
                    <button className="w-full text-left p-3 rounded-lg border border-gray-200 hover:border-primary-300 transition-colors">
                      <div className="font-medium text-gray-900">Account Settings</div>
                      <div className="text-sm text-gray-600">Manage your account preferences</div>
                    </button>
                  </Link>
                  
                  <Link href="/user/ongoing-claims" className="block">
                    <button className="w-full text-left p-3 rounded-lg border border-gray-200 hover:border-primary-300 transition-colors">
                      <div className="font-medium text-gray-900">View Claims</div>
                      <div className="text-sm text-gray-600">Check your submitted claims</div>
                    </button>
                  </Link>
                  
                  <Link href="/user/gamified-learning-gym" className="block">
                    <button className="w-full text-left p-3 rounded-lg border border-gray-200 hover:border-primary-300 transition-colors">
                      <div className="font-medium text-gray-900">Learning Gym</div>
                      <div className="text-sm text-gray-600">Practice fact-checking skills</div>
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