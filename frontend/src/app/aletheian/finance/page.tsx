'use client'

import { useState, useEffect } from 'react'
import { motion } from 'framer-motion'
import Link from 'next/link'
import { ArrowLeft, DollarSign, TrendingUp, Calendar, Download, CreditCard, CircleCheck as CheckCircle, Clock, CircleAlert as AlertCircle } from 'lucide-react'
import GlassCard from '@/components/GlassCard'
import GoldButton from '@/components/GoldButton'
import { useAuth, useNotifications } from '@/state/hooks'
import { financeClient } from '@/services/finance'
import { formatCurrency, formatDate } from '@/utils/formatters'

export default function AletheianFinancePage() {
  const { user } = useAuth()
  const { showSuccess, showError } = useNotifications()
  const [payments, setPayments] = useState<any[]>([])
  const [earnings, setEarnings] = useState({
    total: 0,
    thisMonth: 0,
    lastMonth: 0,
    pending: 0
  })
  const [isLoading, setIsLoading] = useState(true)
  const [selectedPeriod, setSelectedPeriod] = useState('all')

  useEffect(() => {
    if (user) {
      loadFinanceData()
    }
  }, [user])

  const loadFinanceData = async () => {
    if (!user) return

    try {
      setIsLoading(true)
      
      // Mock payment data - replace with actual canister calls
      const mockPayments = [
        {
          id: 'payment_1',
          aletheian_id: user.id,
          amount: 150.00,
          commission: 15.00,
          net_amount: 135.00,
          stripe_payment_intent_id: 'pi_test_1',
          status: 'Completed',
          created_at: BigInt(Date.now() * 1000000),
          claim_title: 'Climate change verification'
        },
        {
          id: 'payment_2',
          aletheian_id: user.id,
          amount: 200.00,
          commission: 20.00,
          net_amount: 180.00,
          stripe_payment_intent_id: 'pi_test_2',
          status: 'Completed',
          created_at: BigInt((Date.now() - 86400000) * 1000000),
          claim_title: 'Health claim analysis'
        },
        {
          id: 'payment_3',
          aletheian_id: user.id,
          amount: 100.00,
          commission: 10.00,
          net_amount: 90.00,
          stripe_payment_intent_id: 'pi_test_3',
          status: 'Pending',
          created_at: BigInt((Date.now() - 172800000) * 1000000),
          claim_title: 'Technology fact-check'
        }
      ]
      
      setPayments(mockPayments)
      
      const totalEarnings = mockPayments
        .filter(p => p.status === 'Completed')
        .reduce((sum, p) => sum + p.net_amount, 0)
      
      const thisMonth = mockPayments
        .filter(p => p.status === 'Completed' && isThisMonth(new Date(Number(p.created_at) / 1000000)))
        .reduce((sum, p) => sum + p.net_amount, 0)
      
      const pendingAmount = mockPayments
        .filter(p => p.status === 'Pending')
        .reduce((sum, p) => sum + p.net_amount, 0)
      
      setEarnings({
        total: totalEarnings,
        thisMonth: thisMonth,
        lastMonth: 0, // Mock data
        pending: pendingAmount
      })
      
    } catch (error) {
      console.error('Failed to load finance data:', error)
      showError('Error', 'Failed to load finance data')
    } finally {
      setIsLoading(false)
    }
  }

  const isThisMonth = (date: Date) => {
    const now = new Date()
    return date.getMonth() === now.getMonth() && date.getFullYear() === now.getFullYear()
  }

  const handleExportData = async () => {
    try {
      // Mock export functionality
      showSuccess('Export Started', 'Your earnings report will be emailed to you shortly')
    } catch (error) {
      showError('Export Failed', 'Failed to export earnings data')
    }
  }

  const getStatusIcon = (status: string) => {
    switch (status) {
      case 'Completed':
        return <CheckCircle className="h-4 w-4 text-green-500" />
      case 'Pending':
        return <Clock className="h-4 w-4 text-yellow-500" />
      case 'Failed':
        return <AlertCircle className="h-4 w-4 text-red-500" />
      default:
        return <Clock className="h-4 w-4 text-gray-500" />
    }
  }

  const filteredPayments = payments.filter(payment => {
    if (selectedPeriod === 'all') return true
    if (selectedPeriod === 'thisMonth') return isThisMonth(new Date(Number(payment.created_at) / 1000000))
    if (selectedPeriod === 'completed') return payment.status === 'Completed'
    if (selectedPeriod === 'pending') return payment.status === 'Pending'
    return true
  })

  return (
    <div className="min-h-screen bg-gradient-to-br from-indigo-50 to-purple-50 p-6">
      <div className="max-w-7xl mx-auto">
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
          
          <h1 className="text-4xl font-bold text-gray-900 mb-2">
            Earnings & Finance
          </h1>
          <p className="text-gray-600">
            Track your earnings and manage your financial information
          </p>
        </motion.div>

        {/* Earnings Overview */}
        <motion.div
          className="mb-8"
          initial={{ opacity: 0, y: 20 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.6, delay: 0.1 }}
        >
          <div className="grid md:grid-cols-4 gap-6">
            <GlassCard className="p-6 text-center">
              <DollarSign className="h-8 w-8 text-green-600 mx-auto mb-3" />
              <div className="text-2xl font-bold text-green-600 mb-1">
                {formatCurrency(earnings.total)}
              </div>
              <div className="text-sm text-gray-600">Total Earnings</div>
            </GlassCard>

            <GlassCard className="p-6 text-center">
              <TrendingUp className="h-8 w-8 text-blue-600 mx-auto mb-3" />
              <div className="text-2xl font-bold text-blue-600 mb-1">
                {formatCurrency(earnings.thisMonth)}
              </div>
              <div className="text-sm text-gray-600">This Month</div>
            </GlassCard>

            <GlassCard className="p-6 text-center">
              <Clock className="h-8 w-8 text-yellow-600 mx-auto mb-3" />
              <div className="text-2xl font-bold text-yellow-600 mb-1">
                {formatCurrency(earnings.pending)}
              </div>
              <div className="text-sm text-gray-600">Pending</div>
            </GlassCard>

            <GlassCard className="p-6 text-center">
              <Calendar className="h-8 w-8 text-purple-600 mx-auto mb-3" />
              <div className="text-2xl font-bold text-purple-600 mb-1">
                {formatCurrency(earnings.lastMonth)}
              </div>
              <div className="text-sm text-gray-600">Last Month</div>
            </GlassCard>
          </div>
        </motion.div>

        <div className="grid lg:grid-cols-3 gap-8">
          {/* Payment History */}
          <div className="lg:col-span-2">
            <motion.div
              initial={{ opacity: 0, y: 20 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.6, delay: 0.2 }}
            >
              <GlassCard className="p-6">
                <div className="flex items-center justify-between mb-6">
                  <h2 className="text-xl font-semibold text-gray-900">Payment History</h2>
                  <div className="flex items-center space-x-4">
                    <select
                      value={selectedPeriod}
                      onChange={(e) => setSelectedPeriod(e.target.value)}
                      className="input-field text-sm"
                    >
                      <option value="all">All Payments</option>
                      <option value="thisMonth">This Month</option>
                      <option value="completed">Completed</option>
                      <option value="pending">Pending</option>
                    </select>
                    <button
                      onClick={handleExportData}
                      className="btn-secondary text-sm flex items-center"
                    >
                      <Download className="h-4 w-4 mr-2" />
                      Export
                    </button>
                  </div>
                </div>

                {isLoading ? (
                  <div className="space-y-4">
                    {[...Array(5)].map((_, i) => (
                      <div key={i} className="animate-pulse">
                        <div className="h-16 bg-gray-200 rounded-lg"></div>
                      </div>
                    ))}
                  </div>
                ) : filteredPayments.length > 0 ? (
                  <div className="space-y-4">
                    {filteredPayments.map((payment) => (
                      <div
                        key={payment.id}
                        className="border border-gray-200 rounded-lg p-4 hover:border-primary-300 transition-colors"
                      >
                        <div className="flex items-center justify-between mb-2">
                          <div className="flex items-center space-x-3">
                            {getStatusIcon(payment.status)}
                            <div>
                              <h3 className="font-medium text-gray-900">
                                {payment.claim_title || 'Fact-check verification'}
                              </h3>
                              <p className="text-sm text-gray-600">
                                {formatDate(payment.created_at)}
                              </p>
                            </div>
                          </div>
                          <div className="text-right">
                            <div className="font-semibold text-gray-900">
                              {formatCurrency(payment.net_amount)}
                            </div>
                            <div className="text-xs text-gray-500">
                              Gross: {formatCurrency(payment.amount)}
                            </div>
                          </div>
                        </div>
                        
                        <div className="flex items-center justify-between text-xs text-gray-500">
                          <span>Commission: {formatCurrency(payment.commission)} (10%)</span>
                          <span className={`px-2 py-1 rounded-full ${
                            payment.status === 'Completed' ? 'bg-green-100 text-green-800' :
                            payment.status === 'Pending' ? 'bg-yellow-100 text-yellow-800' :
                            'bg-red-100 text-red-800'
                          }`}>
                            {payment.status}
                          </span>
                        </div>
                      </div>
                    ))}
                  </div>
                ) : (
                  <div className="text-center py-12">
                    <DollarSign className="h-16 w-16 text-gray-400 mx-auto mb-4" />
                    <h3 className="text-xl font-medium text-gray-900 mb-2">
                      No payments found
                    </h3>
                    <p className="text-gray-600">
                      Complete fact-checking assignments to start earning.
                    </p>
                  </div>
                )}
              </GlassCard>
            </motion.div>
          </div>

          {/* Sidebar */}
          <div className="space-y-8">
            {/* Payment Settings */}
            <motion.div
              initial={{ opacity: 0, x: 20 }}
              animate={{ opacity: 1, x: 0 }}
              transition={{ duration: 0.6, delay: 0.3 }}
            >
              <GlassCard className="p-6">
                <div className="flex items-center mb-4">
                  <CreditCard className="h-5 w-5 text-primary-600 mr-2" />
                  <h3 className="text-lg font-semibold text-gray-900">Payment Settings</h3>
                </div>
                
                <div className="space-y-4">
                  <div className="p-3 bg-green-50 border border-green-200 rounded-lg">
                    <div className="flex items-center">
                      <CheckCircle className="h-4 w-4 text-green-600 mr-2" />
                      <span className="text-sm font-medium text-green-800">
                        Stripe Account Connected
                      </span>
                    </div>
                    <p className="text-xs text-green-700 mt-1">
                      Payments will be sent to your connected account
                    </p>
                  </div>
                  
                  <button className="w-full btn-secondary text-sm">
                    Update Payment Method
                  </button>
                  
                  <button className="w-full bg-white border border-gray-300 text-gray-700 hover:bg-gray-50 font-semibold py-2 px-4 rounded-lg transition-colors text-sm">
                    View Tax Documents
                  </button>
                </div>
              </GlassCard>
            </motion.div>

            {/* Earnings Summary */}
            <motion.div
              initial={{ opacity: 0, x: 20 }}
              animate={{ opacity: 1, x: 0 }}
              transition={{ duration: 0.6, delay: 0.4 }}
            >
              <GlassCard className="p-6">
                <h3 className="text-lg font-semibold text-gray-900 mb-4">
                  Earnings Breakdown
                </h3>
                
                <div className="space-y-3 text-sm">
                  <div className="flex justify-between">
                    <span className="text-gray-600">Base Rate</span>
                    <span className="font-medium text-gray-900">$50-200/claim</span>
                  </div>
                  <div className="flex justify-between">
                    <span className="text-gray-600">Platform Commission</span>
                    <span className="font-medium text-gray-900">10%</span>
                  </div>
                  <div className="flex justify-between">
                    <span className="text-gray-600">Payout Schedule</span>
                    <span className="font-medium text-gray-900">Weekly</span>
                  </div>
                  <div className="flex justify-between">
                    <span className="text-gray-600">Next Payout</span>
                    <span className="font-medium text-gray-900">Friday</span>
                  </div>
                </div>
                
                <div className="mt-4 p-3 bg-blue-50 rounded-lg">
                  <p className="text-blue-800 text-xs">
                    <strong>Tip:</strong> Higher accuracy rates and faster completion times 
                    can lead to bonus payments and priority assignments.
                  </p>
                </div>
              </GlassCard>
            </motion.div>

            {/* Performance Impact */}
            <motion.div
              initial={{ opacity: 0, x: 20 }}
              animate={{ opacity: 1, x: 0 }}
              transition={{ duration: 0.6, delay: 0.5 }}
            >
              <GlassCard className="p-6">
                <h3 className="text-lg font-semibold text-gray-900 mb-4">
                  Performance Impact
                </h3>
                
                <div className="space-y-4">
                  <div>
                    <div className="flex justify-between items-center mb-2">
                      <span className="text-sm text-gray-600">Quality Bonus</span>
                      <span className="text-sm font-medium text-green-600">+15%</span>
                    </div>
                    <div className="text-xs text-gray-500">
                      Based on your 94% accuracy rate
                    </div>
                  </div>
                  
                  <div>
                    <div className="flex justify-between items-center mb-2">
                      <span className="text-sm text-gray-600">Speed Bonus</span>
                      <span className="text-sm font-medium text-blue-600">+10%</span>
                    </div>
                    <div className="text-xs text-gray-500">
                      For completing claims within 24 hours
                    </div>
                  </div>
                  
                  <div>
                    <div className="flex justify-between items-center mb-2">
                      <span className="text-sm text-gray-600">Rank Multiplier</span>
                      <span className="text-sm font-medium text-purple-600">1.2x</span>
                    </div>
                    <div className="text-xs text-gray-500">
                      Expert rank bonus
                    </div>
                  </div>
                </div>
              </GlassCard>
            </motion.div>
          </div>
        </div>
      </div>
    </div>
  )
}