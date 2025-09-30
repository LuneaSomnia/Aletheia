'use client'

import { useState } from 'react'
import { motion } from 'framer-motion'
import Link from 'next/link'
import { Shield, Mail, Lock, User, ArrowRight, Award, CircleCheck as CheckCircle } from 'lucide-react'
import GlassCard from '@/components/GlassCard'
import GoldButton from '@/components/GoldButton'
import { useAuth, useNotifications } from '@/state/hooks'
import { useRouter } from 'next/navigation'

export default function AletheianSignupPage() {
  const router = useRouter()
  const { register } = useAuth()
  const { showError, showSuccess } = useNotifications()
  const [formData, setFormData] = useState({
    email: '',
    password: '',
    confirmPassword: '',
    firstName: '',
    lastName: '',
    specializations: [] as string[],
    experience: '',
    credentials: '',
    agreeToTerms: false
  })
  const [loading, setLoading] = useState(false)
  const [error, setError] = useState('')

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

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault()
    setLoading(true)
    setError('')

    if (formData.password !== formData.confirmPassword) {
      setError('Passwords do not match')
      setLoading(false)
      return
    }

    if (formData.specializations.length === 0) {
      setError('Please select at least one area of specialization')
      setLoading(false)
      return
    }

    if (!formData.agreeToTerms) {
      setError('Please agree to the terms and conditions')
      setLoading(false)
      return
    }

    try {
      await register(formData.email, formData.password, 'Aletheian')
      
      showSuccess('Application Submitted', 'Your Aletheian application has been submitted for review.')
      
      // Redirect to aletheian dashboard (will show pending approval)
      router.push('/aletheian/dashboard')
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Registration failed. Please try again.')
    } finally {
      setLoading(false)
    }
  }

  const handleInputChange = (e: React.ChangeEvent<HTMLInputElement | HTMLTextAreaElement>) => {
    const { name, value, type } = e.target
    const checked = (e.target as HTMLInputElement).checked
    
    setFormData(prev => ({
      ...prev,
      [name]: type === 'checkbox' ? checked : value
    }))
  }

  const handleSpecializationChange = (specialization: string) => {
    setFormData(prev => ({
      ...prev,
      specializations: prev.specializations.includes(specialization)
        ? prev.specializations.filter(s => s !== specialization)
        : [...prev.specializations, specialization]
    }))
  }

  return (
    <div className="min-h-screen flex items-center justify-center px-6 py-12">
      <div className="max-w-2xl w-full">
        {/* Logo */}
        <motion.div 
          className="text-center mb-8"
          initial={{ opacity: 0, y: -20 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.6 }}
        >
          <div className="flex items-center justify-center space-x-2 mb-4">
            <Shield className="h-10 w-10 text-secondary-600" />
            <span className="text-3xl font-bold gradient-text">Aletheia</span>
          </div>
          <h1 className="text-2xl font-semibold text-gray-900">Apply as an Aletheian</h1>
          <p className="text-gray-600 mt-2">Join our community of expert fact-checkers</p>
        </motion.div>

        {/* Benefits Section */}
        <motion.div
          className="mb-8"
          initial={{ opacity: 0, y: 20 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.6, delay: 0.1 }}
        >
          <GlassCard className="p-6">
            <h2 className="text-lg font-semibold text-gray-900 mb-4 flex items-center">
              <Award className="h-5 w-5 text-secondary-600 mr-2" />
              Why Become an Aletheian?
            </h2>
            <div className="grid md:grid-cols-3 gap-4">
              <div className="text-center">
                <div className="text-2xl font-bold text-secondary-600 mb-1">Earn</div>
                <div className="text-sm text-gray-600">Get paid for quality fact-checking work</div>
              </div>
              <div className="text-center">
                <div className="text-2xl font-bold text-green-600 mb-1">Impact</div>
                <div className="text-sm text-gray-600">Combat misinformation at scale</div>
              </div>
              <div className="text-center">
                <div className="text-2xl font-bold text-purple-600 mb-1">Grow</div>
                <div className="text-sm text-gray-600">Build your reputation and expertise</div>
              </div>
            </div>
          </GlassCard>
        </motion.div>

        {/* Application Form */}
        <GlassCard className="p-8">
          <form onSubmit={handleSubmit} className="space-y-6">
            {error && (
              <motion.div 
                className="bg-red-50 border border-red-200 text-red-700 px-4 py-3 rounded-lg"
                initial={{ opacity: 0, scale: 0.95 }}
                animate={{ opacity: 1, scale: 1 }}
                transition={{ duration: 0.3 }}
              >
                {error}
              </motion.div>
            )}

            {/* Personal Information */}
            <div>
              <h3 className="text-lg font-medium text-gray-900 mb-4">Personal Information</h3>
              <div className="grid grid-cols-2 gap-4">
                <div>
                  <label htmlFor="firstName" className="block text-sm font-medium text-gray-700 mb-2">
                    First Name
                  </label>
                  <div className="relative">
                    <User className="absolute left-3 top-1/2 transform -translate-y-1/2 h-5 w-5 text-gray-400" />
                    <input
                      id="firstName"
                      name="firstName"
                      type="text"
                      required
                      value={formData.firstName}
                      onChange={handleInputChange}
                      className="input-field pl-10"
                      placeholder="First name"
                    />
                  </div>
                </div>

                <div>
                  <label htmlFor="lastName" className="block text-sm font-medium text-gray-700 mb-2">
                    Last Name
                  </label>
                  <input
                    id="lastName"
                    name="lastName"
                    type="text"
                    required
                    value={formData.lastName}
                    onChange={handleInputChange}
                    className="input-field"
                    placeholder="Last name"
                  />
                </div>
              </div>
            </div>

            {/* Account Information */}
            <div>
              <h3 className="text-lg font-medium text-gray-900 mb-4">Account Information</h3>
              <div className="space-y-4">
                <div>
                  <label htmlFor="email" className="block text-sm font-medium text-gray-700 mb-2">
                    Email address
                  </label>
                  <div className="relative">
                    <Mail className="absolute left-3 top-1/2 transform -translate-y-1/2 h-5 w-5 text-gray-400" />
                    <input
                      id="email"
                      name="email"
                      type="email"
                      required
                      value={formData.email}
                      onChange={handleInputChange}
                      className="input-field pl-10"
                      placeholder="Enter your email"
                    />
                  </div>
                </div>

                <div>
                  <label htmlFor="password" className="block text-sm font-medium text-gray-700 mb-2">
                    Password
                  </label>
                  <div className="relative">
                    <Lock className="absolute left-3 top-1/2 transform -translate-y-1/2 h-5 w-5 text-gray-400" />
                    <input
                      id="password"
                      name="password"
                      type="password"
                      required
                      value={formData.password}
                      onChange={handleInputChange}
                      className="input-field pl-10"
                      placeholder="Create a password"
                    />
                  </div>
                </div>

                <div>
                  <label htmlFor="confirmPassword" className="block text-sm font-medium text-gray-700 mb-2">
                    Confirm Password
                  </label>
                  <div className="relative">
                    <Lock className="absolute left-3 top-1/2 transform -translate-y-1/2 h-5 w-5 text-gray-400" />
                    <input
                      id="confirmPassword"
                      name="confirmPassword"
                      type="password"
                      required
                      value={formData.confirmPassword}
                      onChange={handleInputChange}
                      className="input-field pl-10"
                      placeholder="Confirm your password"
                    />
                  </div>
                </div>
              </div>
            </div>

            {/* Specializations */}
            <div>
              <h3 className="text-lg font-medium text-gray-900 mb-4">Areas of Expertise</h3>
              <p className="text-sm text-gray-600 mb-4">
                Select the areas where you have expertise and would like to fact-check claims.
              </p>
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
                        <CheckCircle className="w-3 h-3 text-white" />
                      )}
                    </div>
                    <span className="text-sm font-medium text-gray-700">{specialization}</span>
                  </label>
                ))}
              </div>
            </div>

            {/* Experience */}
            <div>
              <label htmlFor="experience" className="block text-sm font-medium text-gray-700 mb-2">
                Relevant Experience
              </label>
              <textarea
                id="experience"
                name="experience"
                rows={4}
                required
                value={formData.experience}
                onChange={handleInputChange}
                className="input-field resize-none"
                placeholder="Describe your relevant experience in fact-checking, journalism, research, or related fields..."
              />
            </div>

            {/* Credentials */}
            <div>
              <label htmlFor="credentials" className="block text-sm font-medium text-gray-700 mb-2">
                Education & Credentials
              </label>
              <textarea
                id="credentials"
                name="credentials"
                rows={3}
                required
                value={formData.credentials}
                onChange={handleInputChange}
                className="input-field resize-none"
                placeholder="List your educational background, certifications, or other relevant credentials..."
              />
            </div>

            {/* Terms Agreement */}
            <div className="flex items-start">
              <input
                id="agreeToTerms"
                name="agreeToTerms"
                type="checkbox"
                checked={formData.agreeToTerms}
                onChange={handleInputChange}
                className="h-4 w-4 text-secondary-600 focus:ring-secondary-500 border-gray-300 rounded mt-1"
              />
              <label htmlFor="agreeToTerms" className="ml-3 block text-sm text-gray-700">
                I agree to the{' '}
                <Link href="/terms" className="text-secondary-600 hover:text-secondary-500">
                  Terms of Service
                </Link>
                {', '}
                <Link href="/privacy" className="text-secondary-600 hover:text-secondary-500">
                  Privacy Policy
                </Link>
                {', and '}
                <Link href="/aletheian-guidelines" className="text-secondary-600 hover:text-secondary-500">
                  Aletheian Guidelines
                </Link>
              </label>
            </div>

            <GoldButton
              type="submit"
              disabled={loading}
              className="w-full flex items-center justify-center"
            >
              {loading ? (
                <div className="animate-spin rounded-full h-5 w-5 border-b-2 border-white"></div>
              ) : (
                <>
                  Submit Application
                  <ArrowRight className="ml-2 h-5 w-5" />
                </>
              )}
            </GoldButton>
          </form>

          <div className="mt-6 text-center">
            <p className="text-sm text-gray-600">
              Already have an account?{' '}
              <Link href="/login" className="text-secondary-600 hover:text-secondary-500 font-medium">
                Sign in
              </Link>
            </p>
            <p className="text-sm text-gray-600 mt-2">
              Want to submit claims instead?{' '}
              <Link href="/(auth)/signup/user" className="text-primary-600 hover:text-primary-500 font-medium">
                Sign up as User
              </Link>
            </p>
          </div>
        </GlassCard>

        {/* Application Process */}
        <motion.div
          className="mt-8"
          initial={{ opacity: 0, y: 20 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.6, delay: 0.3 }}
        >
          <GlassCard className="p-6">
            <h3 className="text-lg font-semibold text-gray-900 mb-4">What happens next?</h3>
            <div className="grid md:grid-cols-3 gap-4 text-sm">
              <div className="text-center p-4 bg-blue-50 rounded-lg">
                <div className="w-8 h-8 bg-blue-500 text-white rounded-full flex items-center justify-center mx-auto mb-2 text-sm font-bold">1</div>
                <h4 className="font-medium text-gray-900 mb-1">Application Review</h4>
                <p className="text-gray-600">Our team will review your application and credentials</p>
              </div>
              <div className="text-center p-4 bg-yellow-50 rounded-lg">
                <div className="w-8 h-8 bg-yellow-500 text-white rounded-full flex items-center justify-center mx-auto mb-2 text-sm font-bold">2</div>
                <h4 className="font-medium text-gray-900 mb-1">Skills Assessment</h4>
                <p className="text-gray-600">Complete a brief fact-checking assessment</p>
              </div>
              <div className="text-center p-4 bg-green-50 rounded-lg">
                <div className="w-8 h-8 bg-green-500 text-white rounded-full flex items-center justify-center mx-auto mb-2 text-sm font-bold">3</div>
                <h4 className="font-medium text-gray-900 mb-1">Start Fact-Checking</h4>
                <p className="text-gray-600">Begin verifying claims and earning rewards</p>
              </div>
            </div>
          </GlassCard>
        </motion.div>
      </div>
    </div>
  )
}