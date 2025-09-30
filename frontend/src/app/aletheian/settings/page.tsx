'use client'

import { useState } from 'react'
import { motion } from 'framer-motion'
import Link from 'next/link'
import { ArrowLeft, Shield, Bell, Lock, Trash2, Download, TriangleAlert as AlertTriangle, Save, CreditCard, CircleCheck as CheckCircle } from 'lucide-react'
import GlassCard from '@/components/GlassCard'
import GoldButton from '@/components/GoldButton'
import { useAuth, useNotifications } from '@/state/hooks'

export default function AletheianSettingsPage() {
  const { user, logout } = useAuth()
  const { showSuccess, showError, showWarning } = useNotifications()
  const [isLoading, setIsLoading] = useState(false)
  const [showDeleteConfirm, setShowDeleteConfirm] = useState(false)
  const [passwordData, setPasswordData] = useState({
    currentPassword: '',
    newPassword: '',
    confirmPassword: ''
  })
  const [notificationSettings, setNotificationSettings] = useState({
    emailNotifications: true,
    claimAssignments: true,
    paymentUpdates: true,
    weeklyReports: false,
    escalationAlerts: true
  })

  const handlePasswordChange = async (e: React.FormEvent) => {
    e.preventDefault()
    
    if (passwordData.newPassword !== passwordData.confirmPassword) {
      showError('Error', 'New passwords do not match')
      return
    }

    if (passwordData.newPassword.length < 8) {
      showError('Error', 'Password must be at least 8 characters long')
      return
    }

    setIsLoading(true)
    try {
      // TODO: Implement password change with auth canister
      await new Promise(resolve => setTimeout(resolve, 1000))
      
      setPasswordData({ currentPassword: '', newPassword: '', confirmPassword: '' })
      showSuccess('Password Updated', 'Your password has been changed successfully')
    } catch (error) {
      showError('Update Failed', 'Failed to update password')
    } finally {
      setIsLoading(false)
    }
  }

  const handleNotificationUpdate = async () => {
    setIsLoading(true)
    try {
      // TODO: Implement notification settings update
      await new Promise(resolve => setTimeout(resolve, 500))
      showSuccess('Settings Updated', 'Your notification preferences have been saved')
    } catch (error) {
      showError('Update Failed', 'Failed to update notification settings')
    } finally {
      setIsLoading(false)
    }
  }

  const handleExportData = async () => {
    setIsLoading(true)
    try {
      // TODO: Implement data export
      await new Promise(resolve => setTimeout(resolve, 1000))
      
      showSuccess('Export Started', 'Your data export will be emailed to you shortly')
    } catch (error) {
      showError('Export Failed', 'Failed to export your data')
    } finally {
      setIsLoading(false)
    }
  }

  const handleDeleteAccount = async () => {
    setIsLoading(true)
    try {
      // TODO: Implement account deletion
      await new Promise(resolve => setTimeout(resolve, 1000))
      
      showWarning('Account Deleted', 'Your account has been scheduled for deletion')
      await logout()
    } catch (error) {
      showError('Deletion Failed', 'Failed to delete account')
    } finally {
      setIsLoading(false)
      setShowDeleteConfirm(false)
    }
  }

  if (!user) {
    return (
      <div className="min-h-screen flex items-center justify-center">
        <div className="text-center">
          <h1 className="text-2xl font-bold text-gray-900 mb-4">Access Denied</h1>
          <p className="text-gray-600 mb-4">Please log in to access settings.</p>
          <Link href="/login" className="btn-primary">
            Login
          </Link>
        </div>
      </div>
    )
  }

  return (
    <div className="min-h-screen bg-gradient-to-br from-indigo-50 to-purple-50 p-6">
      <div className="max-w-4xl mx-auto">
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
          
          <h1 className="text-4xl font-bold text-gray-900">
            Aletheian Settings
          </h1>
          <p className="text-gray-600 mt-2">
            Manage your account preferences and security settings
          </p>
        </motion.div>

        <div className="space-y-8">
          {/* Payment Settings */}
          <motion.div
            initial={{ opacity: 0, y: 20 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.6, delay: 0.1 }}
          >
            <GlassCard className="p-8">
              <div className="flex items-center mb-6">
                <CreditCard className="h-6 w-6 text-primary-600 mr-3" />
                <h2 className="text-2xl font-semibold text-gray-900">Payment Settings</h2>
              </div>

              <div className="space-y-6">
                <div className="p-4 bg-green-50 border border-green-200 rounded-lg">
                  <div className="flex items-center">
                    <CheckCircle className="h-5 w-5 text-green-600 mr-3" />
                    <div>
                      <h3 className="font-medium text-green-800">Stripe Account Connected</h3>
                      <p className="text-sm text-green-700">
                        Payments will be automatically sent to your connected Stripe account
                      </p>
                    </div>
                  </div>
                </div>

                <div className="flex space-x-4">
                  <button className="btn-secondary">
                    Update Payment Method
                  </button>
                  <button className="bg-white border border-gray-300 text-gray-700 hover:bg-gray-50 font-semibold py-2 px-4 rounded-lg transition-colors">
                    View Tax Documents
                  </button>
                </div>
              </div>
            </GlassCard>
          </motion.div>

          {/* Notification Settings */}
          <motion.div
            initial={{ opacity: 0, y: 20 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.6, delay: 0.2 }}
          >
            <GlassCard className="p-8">
              <div className="flex items-center mb-6">
                <Bell className="h-6 w-6 text-primary-600 mr-3" />
                <h2 className="text-2xl font-semibold text-gray-900">Notification Preferences</h2>
              </div>

              <div className="space-y-6">
                {Object.entries(notificationSettings).map(([key, value]) => (
                  <div key={key} className="flex items-center justify-between">
                    <div>
                      <h3 className="font-medium text-gray-900">
                        {key.replace(/([A-Z])/g, ' $1').replace(/^./, str => str.toUpperCase())}
                      </h3>
                      <p className="text-sm text-gray-600">
                        {getNotificationDescription(key)}
                      </p>
                    </div>
                    <input
                      type="checkbox"
                      checked={value}
                      onChange={(e) => setNotificationSettings(prev => ({
                        ...prev,
                        [key]: e.target.checked
                      }))}
                      className="h-4 w-4 text-primary-600 focus:ring-primary-500 border-gray-300 rounded"
                    />
                  </div>
                ))}

                <div className="flex justify-end">
                  <GoldButton
                    onClick={handleNotificationUpdate}
                    disabled={isLoading}
                    className="flex items-center"
                  >
                    {isLoading ? (
                      <div className="animate-spin rounded-full h-4 w-4 border-b-2 border-white mr-2"></div>
                    ) : (
                      <Save className="h-4 w-4 mr-2" />
                    )}
                    Save Preferences
                  </GoldButton>
                </div>
              </div>
            </GlassCard>
          </motion.div>

          {/* Security Settings */}
          <motion.div
            initial={{ opacity: 0, y: 20 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.6, delay: 0.3 }}
          >
            <GlassCard className="p-8">
              <div className="flex items-center mb-6">
                <Shield className="h-6 w-6 text-primary-600 mr-3" />
                <h2 className="text-2xl font-semibold text-gray-900">Security</h2>
              </div>

              <form onSubmit={handlePasswordChange} className="space-y-6">
                <div>
                  <label htmlFor="currentPassword" className="block text-sm font-medium text-gray-700 mb-2">
                    Current Password
                  </label>
                  <input
                    id="currentPassword"
                    type="password"
                    value={passwordData.currentPassword}
                    onChange={(e) => setPasswordData(prev => ({ ...prev, currentPassword: e.target.value }))}
                    className="input-field"
                    placeholder="Enter your current password"
                  />
                </div>

                <div className="grid md:grid-cols-2 gap-6">
                  <div>
                    <label htmlFor="newPassword" className="block text-sm font-medium text-gray-700 mb-2">
                      New Password
                    </label>
                    <input
                      id="newPassword"
                      type="password"
                      value={passwordData.newPassword}
                      onChange={(e) => setPasswordData(prev => ({ ...prev, newPassword: e.target.value }))}
                      className="input-field"
                      placeholder="Enter new password"
                    />
                  </div>

                  <div>
                    <label htmlFor="confirmPassword" className="block text-sm font-medium text-gray-700 mb-2">
                      Confirm New Password
                    </label>
                    <input
                      id="confirmPassword"
                      type="password"
                      value={passwordData.confirmPassword}
                      onChange={(e) => setPasswordData(prev => ({ ...prev, confirmPassword: e.target.value }))}
                      className="input-field"
                      placeholder="Confirm new password"
                    />
                  </div>
                </div>

                <div className="flex justify-end">
                  <GoldButton
                    type="submit"
                    disabled={isLoading || !passwordData.currentPassword || !passwordData.newPassword}
                    className="flex items-center"
                  >
                    {isLoading ? (
                      <div className="animate-spin rounded-full h-4 w-4 border-b-2 border-white mr-2"></div>
                    ) : (
                      <Lock className="h-4 w-4 mr-2" />
                    )}
                    Update Password
                  </GoldButton>
                </div>
              </form>
            </GlassCard>
          </motion.div>

          {/* Data & Privacy */}
          <motion.div
            initial={{ opacity: 0, y: 20 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.6, delay: 0.4 }}
          >
            <GlassCard className="p-8">
              <div className="flex items-center mb-6">
                <Download className="h-6 w-6 text-primary-600 mr-3" />
                <h2 className="text-2xl font-semibold text-gray-900">Data & Privacy</h2>
              </div>

              <div className="space-y-6">
                <div>
                  <h3 className="font-medium text-gray-900 mb-2">Export Your Data</h3>
                  <p className="text-gray-600 mb-4">
                    Download a copy of all your data including verdicts, earnings, and account information.
                  </p>
                  <button
                    onClick={handleExportData}
                    disabled={isLoading}
                    className="btn-secondary flex items-center"
                  >
                    <Download className="h-4 w-4 mr-2" />
                    Export Data
                  </button>
                </div>
              </div>
            </GlassCard>
          </motion.div>

          {/* Danger Zone */}
          <motion.div
            initial={{ opacity: 0, y: 20 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.6, delay: 0.5 }}
          >
            <GlassCard className="p-8 border-red-200">
              <div className="flex items-center mb-6">
                <AlertTriangle className="h-6 w-6 text-red-600 mr-3" />
                <h2 className="text-2xl font-semibold text-red-900">Danger Zone</h2>
              </div>

              <div className="space-y-6">
                <div>
                  <h3 className="font-medium text-red-900 mb-2">Delete Account</h3>
                  <p className="text-red-700 mb-4 text-sm">
                    Permanently delete your Aletheian account and all associated data. This action cannot be undone.
                    Your submitted verdicts will remain on the blockchain for transparency.
                  </p>
                  
                  {!showDeleteConfirm ? (
                    <button
                      onClick={() => setShowDeleteConfirm(true)}
                      className="bg-red-600 hover:bg-red-700 text-white font-semibold py-2 px-4 rounded-lg transition-colors flex items-center"
                    >
                      <Trash2 className="h-4 w-4 mr-2" />
                      Delete Account
                    </button>
                  ) : (
                    <div className="bg-red-50 border border-red-200 rounded-lg p-4">
                      <p className="text-red-800 font-medium mb-4">
                        Are you absolutely sure? This action cannot be undone.
                      </p>
                      <div className="flex space-x-3">
                        <button
                          onClick={handleDeleteAccount}
                          disabled={isLoading}
                          className="bg-red-600 hover:bg-red-700 text-white font-semibold py-2 px-4 rounded-lg transition-colors"
                        >
                          {isLoading ? 'Deleting...' : 'Yes, Delete Account'}
                        </button>
                        <button
                          onClick={() => setShowDeleteConfirm(false)}
                          className="bg-gray-300 hover:bg-gray-400 text-gray-700 font-semibold py-2 px-4 rounded-lg transition-colors"
                        >
                          Cancel
                        </button>
                      </div>
                    </div>
                  )}
                </div>
              </div>
            </GlassCard>
          </motion.div>
        </div>
      </div>
    </div>
  )
}

function getNotificationDescription(key: string): string {
  const descriptions: Record<string, string> = {
    emailNotifications: 'Receive email notifications for important updates',
    claimAssignments: 'Get notified when new claims are assigned to you',
    paymentUpdates: 'Receive notifications about payment status changes',
    weeklyReports: 'Get weekly performance and earnings reports',
    escalationAlerts: 'Be notified when claims are escalated'
  }
  return descriptions[key] || ''
}