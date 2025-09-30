'use client'

import { useState } from 'react'
import { motion } from 'framer-motion'
import Link from 'next/link'
import { 
  ArrowLeft, 
  MessageSquare, 
  Mail, 
  Phone, 
  HelpCircle,
  Send,
  CheckCircle,
  Clock,
  AlertCircle
} from 'lucide-react'
import GlassCard from '@/components/GlassCard'
import GoldButton from '@/components/GoldButton'
import { useNotifications } from '@/state/hooks'

export default function SupportPage() {
  const { showSuccess, showError } = useNotifications()
  const [formData, setFormData] = useState({
    name: '',
    email: '',
    subject: '',
    category: 'general',
    message: '',
    priority: 'normal'
  })
  const [isSubmitting, setIsSubmitting] = useState(false)

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault()
    setIsSubmitting(true)

    try {
      // TODO: Implement support ticket submission
      await new Promise(resolve => setTimeout(resolve, 1000))
      
      showSuccess(
        'Support Request Submitted',
        'We\'ve received your message and will respond within 24 hours.'
      )
      
      // Reset form
      setFormData({
        name: '',
        email: '',
        subject: '',
        category: 'general',
        message: '',
        priority: 'normal'
      })
    } catch (error) {
      showError('Submission Failed', 'Failed to submit your support request. Please try again.')
    } finally {
      setIsSubmitting(false)
    }
  }

  const handleInputChange = (e: React.ChangeEvent<HTMLInputElement | HTMLTextAreaElement | HTMLSelectElement>) => {
    const { name, value } = e.target
    setFormData(prev => ({ ...prev, [name]: value }))
  }

  const faqItems = [
    {
      question: "How long does it take to get a claim verified?",
      answer: "Most claims are verified within 24-72 hours, depending on complexity and Aletheian availability."
    },
    {
      question: "What happens if I disagree with a verdict?",
      answer: "You can escalate any verdict through our escalation system, which will be reviewed by senior Aletheians."
    },
    {
      question: "How do I become an Aletheian?",
      answer: "Apply through our Aletheian application process, which includes a skills assessment and background review."
    },
    {
      question: "Are my submitted claims public?",
      answer: "Claims and verdicts are stored on the blockchain for transparency, but personal information remains private."
    },
    {
      question: "How is the accuracy of Aletheians maintained?",
      answer: "We use a comprehensive reputation system, peer reviews, and continuous monitoring to ensure quality."
    }
  ]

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
            href="/"
            className="inline-flex items-center text-primary-600 hover:text-primary-700 mb-4"
          >
            <ArrowLeft className="h-4 w-4 mr-2" />
            Back to Home
          </Link>
          
          <h1 className="text-4xl font-bold text-gray-900 mb-2">
            Support Center
          </h1>
          <p className="text-gray-600">
            Get help with your Aletheia experience or contact our support team
          </p>
        </motion.div>

        <div className="grid lg:grid-cols-3 gap-8">
          {/* Contact Form */}
          <div className="lg:col-span-2">
            <motion.div
              initial={{ opacity: 0, y: 20 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.6, delay: 0.1 }}
            >
              <GlassCard className="p-8">
                <div className="flex items-center mb-6">
                  <MessageSquare className="h-6 w-6 text-primary-600 mr-3" />
                  <h2 className="text-2xl font-semibold text-gray-900">Contact Support</h2>
                </div>

                <form onSubmit={handleSubmit} className="space-y-6">
                  <div className="grid md:grid-cols-2 gap-6">
                    <div>
                      <label htmlFor="name" className="block text-sm font-medium text-gray-700 mb-2">
                        Name
                      </label>
                      <input
                        id="name"
                        name="name"
                        type="text"
                        required
                        value={formData.name}
                        onChange={handleInputChange}
                        className="input-field"
                        placeholder="Your full name"
                      />
                    </div>

                    <div>
                      <label htmlFor="email" className="block text-sm font-medium text-gray-700 mb-2">
                        Email
                      </label>
                      <input
                        id="email"
                        name="email"
                        type="email"
                        required
                        value={formData.email}
                        onChange={handleInputChange}
                        className="input-field"
                        placeholder="your@email.com"
                      />
                    </div>
                  </div>

                  <div className="grid md:grid-cols-2 gap-6">
                    <div>
                      <label htmlFor="category" className="block text-sm font-medium text-gray-700 mb-2">
                        Category
                      </label>
                      <select
                        id="category"
                        name="category"
                        value={formData.category}
                        onChange={handleInputChange}
                        className="input-field"
                      >
                        <option value="general">General Inquiry</option>
                        <option value="technical">Technical Issue</option>
                        <option value="billing">Billing & Payments</option>
                        <option value="account">Account Issues</option>
                        <option value="aletheian">Aletheian Application</option>
                        <option value="escalation">Escalation Support</option>
                      </select>
                    </div>

                    <div>
                      <label htmlFor="priority" className="block text-sm font-medium text-gray-700 mb-2">
                        Priority
                      </label>
                      <select
                        id="priority"
                        name="priority"
                        value={formData.priority}
                        onChange={handleInputChange}
                        className="input-field"
                      >
                        <option value="low">Low</option>
                        <option value="normal">Normal</option>
                        <option value="high">High</option>
                        <option value="urgent">Urgent</option>
                      </select>
                    </div>
                  </div>

                  <div>
                    <label htmlFor="subject" className="block text-sm font-medium text-gray-700 mb-2">
                      Subject
                    </label>
                    <input
                      id="subject"
                      name="subject"
                      type="text"
                      required
                      value={formData.subject}
                      onChange={handleInputChange}
                      className="input-field"
                      placeholder="Brief description of your issue"
                    />
                  </div>

                  <div>
                    <label htmlFor="message" className="block text-sm font-medium text-gray-700 mb-2">
                      Message
                    </label>
                    <textarea
                      id="message"
                      name="message"
                      rows={6}
                      required
                      value={formData.message}
                      onChange={handleInputChange}
                      className="input-field resize-none"
                      placeholder="Please provide as much detail as possible about your issue or question..."
                    />
                  </div>

                  <div className="flex justify-end">
                    <GoldButton
                      type="submit"
                      disabled={isSubmitting}
                      className="flex items-center px-8 py-3"
                    >
                      {isSubmitting ? (
                        <div className="animate-spin rounded-full h-5 w-5 border-b-2 border-white mr-2"></div>
                      ) : (
                        <Send className="h-5 w-5 mr-2" />
                      )}
                      Send Message
                    </GoldButton>
                  </div>
                </form>
              </GlassCard>
            </motion.div>

            {/* FAQ Section */}
            <motion.div
              className="mt-8"
              initial={{ opacity: 0, y: 20 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.6, delay: 0.2 }}
            >
              <GlassCard className="p-8">
                <div className="flex items-center mb-6">
                  <HelpCircle className="h-6 w-6 text-primary-600 mr-3" />
                  <h2 className="text-2xl font-semibold text-gray-900">Frequently Asked Questions</h2>
                </div>

                <div className="space-y-6">
                  {faqItems.map((item, index) => (
                    <div key={index} className="border-b border-gray-200 pb-4 last:border-b-0">
                      <h3 className="font-medium text-gray-900 mb-2">{item.question}</h3>
                      <p className="text-gray-600 text-sm">{item.answer}</p>
                    </div>
                  ))}
                </div>
              </GlassCard>
            </motion.div>
          </div>

          {/* Sidebar */}
          <div className="space-y-8">
            {/* Contact Information */}
            <motion.div
              initial={{ opacity: 0, x: 20 }}
              animate={{ opacity: 1, x: 0 }}
              transition={{ duration: 0.6, delay: 0.3 }}
            >
              <GlassCard className="p-6">
                <h3 className="text-lg font-semibold text-gray-900 mb-4">Contact Information</h3>
                
                <div className="space-y-4">
                  <div className="flex items-center">
                    <Mail className="h-5 w-5 text-primary-600 mr-3" />
                    <div>
                      <div className="font-medium text-gray-900">Email Support</div>
                      <div className="text-sm text-gray-600">support@aletheia.com</div>
                    </div>
                  </div>
                  
                  <div className="flex items-center">
                    <MessageSquare className="h-5 w-5 text-primary-600 mr-3" />
                    <div>
                      <div className="font-medium text-gray-900">Live Chat</div>
                      <div className="text-sm text-gray-600">Available 9 AM - 6 PM EST</div>
                    </div>
                  </div>
                </div>
              </GlassCard>
            </motion.div>

            {/* Response Times */}
            <motion.div
              initial={{ opacity: 0, x: 20 }}
              animate={{ opacity: 1, x: 0 }}
              transition={{ duration: 0.6, delay: 0.4 }}
            >
              <GlassCard className="p-6">
                <h3 className="text-lg font-semibold text-gray-900 mb-4">Response Times</h3>
                
                <div className="space-y-3">
                  <div className="flex items-center justify-between">
                    <div className="flex items-center">
                      <AlertCircle className="h-4 w-4 text-red-500 mr-2" />
                      <span className="text-sm text-gray-700">Urgent</span>
                    </div>
                    <span className="text-sm font-medium text-gray-900">2-4 hours</span>
                  </div>
                  
                  <div className="flex items-center justify-between">
                    <div className="flex items-center">
                      <Clock className="h-4 w-4 text-yellow-500 mr-2" />
                      <span className="text-sm text-gray-700">High</span>
                    </div>
                    <span className="text-sm font-medium text-gray-900">4-8 hours</span>
                  </div>
                  
                  <div className="flex items-center justify-between">
                    <div className="flex items-center">
                      <CheckCircle className="h-4 w-4 text-green-500 mr-2" />
                      <span className="text-sm text-gray-700">Normal</span>
                    </div>
                    <span className="text-sm font-medium text-gray-900">24 hours</span>
                  </div>
                  
                  <div className="flex items-center justify-between">
                    <div className="flex items-center">
                      <HelpCircle className="h-4 w-4 text-blue-500 mr-2" />
                      <span className="text-sm text-gray-700">Low</span>
                    </div>
                    <span className="text-sm font-medium text-gray-900">48 hours</span>
                  </div>
                </div>
              </GlassCard>
            </motion.div>

            {/* Quick Links */}
            <motion.div
              initial={{ opacity: 0, x: 20 }}
              animate={{ opacity: 1, x: 0 }}
              transition={{ duration: 0.6, delay: 0.5 }}
            >
              <GlassCard className="p-6">
                <h3 className="text-lg font-semibold text-gray-900 mb-4">Quick Links</h3>
                
                <div className="space-y-3">
                  <Link href="/terms" className="block text-primary-600 hover:text-primary-700 text-sm">
                    Terms of Service
                  </Link>
                  <Link href="/privacy" className="block text-primary-600 hover:text-primary-700 text-sm">
                    Privacy Policy
                  </Link>
                  <Link href="/aletheian-guidelines" className="block text-primary-600 hover:text-primary-700 text-sm">
                    Aletheian Guidelines
                  </Link>
                  <Link href="/community-guidelines" className="block text-primary-600 hover:text-primary-700 text-sm">
                    Community Guidelines
                  </Link>
                  <Link href="/api-docs" className="block text-primary-600 hover:text-primary-700 text-sm">
                    API Documentation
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