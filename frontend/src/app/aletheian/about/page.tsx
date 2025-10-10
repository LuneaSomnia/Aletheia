'use client'

import { motion } from 'framer-motion'
import Link from 'next/link'
import { 
  Shield, 
  Award, 
  DollarSign, 
  Users, 
  TrendingUp, 
  CheckCircle,
  ArrowRight,
  Star,
  Target,
  Zap
} from 'lucide-react'
import GlassCard from '@/components/GlassCard'
import GoldButton from '@/components/GoldButton'

export default function AletheianAboutPage() {
  return (
    <div className="min-h-screen bg-gradient-to-br from-indigo-50 to-purple-50">
      {/* Navigation */}
      <nav className="glass-card fixed top-0 left-0 right-0 z-50 px-6 py-4">
        <div className="max-w-7xl mx-auto flex items-center justify-between">
          <Link href="/" className="flex items-center space-x-2">
            <Shield className="h-8 w-8 text-secondary-600" />
            <span className="text-2xl font-bold gradient-text">Aletheia</span>
          </Link>
          
          <div className="flex items-center space-x-4">
            <Link href="/login" className="text-gray-700 hover:text-secondary-600 transition-colors">
              Login
            </Link>
            <Link href="/(auth)/signup/aletheian" className="btn-secondary">
              Apply Now
            </Link>
          </div>
        </div>
      </nav>

      {/* Hero Section */}
      <section className="pt-32 pb-20 px-6">
        <div className="max-w-7xl mx-auto text-center">
          <motion.h1 
            className="text-6xl font-bold text-gray-900 mb-6"
            initial={{ opacity: 0, y: 30 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.8 }}
          >
            Become an{' '}
            <span className="gradient-text">Aletheian</span>
          </motion.h1>
          
          <motion.p 
            className="text-xl text-gray-600 mb-8 max-w-3xl mx-auto text-balance"
            initial={{ opacity: 0, y: 20 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.8, delay: 0.2 }}
          >
            Join our elite community of expert fact-checkers and help combat misinformation 
            while earning rewards for your expertise and dedication to truth.
          </motion.p>
          
          <motion.div 
            className="flex flex-col sm:flex-row gap-4 justify-center items-center"
            initial={{ opacity: 0, y: 20 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.8, delay: 0.4 }}
          >
            <Link href="/(auth)/signup/aletheian" className="btn-secondary text-lg px-8 py-3">
              Apply as Aletheian
              <ArrowRight className="ml-2 h-5 w-5" />
            </Link>
            <Link href="/login" className="text-secondary-600 hover:text-secondary-700 font-medium">
              Already an Aletheian? Sign in
            </Link>
          </motion.div>
        </div>
      </section>

      {/* MVP Notice Section */}
      <section className="py-12 px-6">
        <div className="max-w-4xl mx-auto">
          <motion.div
            className="p-6 bg-amber-50 border border-amber-200 rounded-xl"
            initial={{ opacity: 0, y: 20 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.6, delay: 0.6 }}
          >
            <div className="flex items-start">
              <Target className="h-6 w-6 text-amber-600 mt-1 mr-4 flex-shrink-0" />
              <div>
                <h3 className="text-lg font-semibold text-amber-800 mb-2">
                  MVP Launch - Current Capabilities
                </h3>
                <p className="text-amber-700 mb-3">
                  Aletheia is currently in MVP mode. We're starting with text-based claim verification while developing advanced features.
                </p>
                <div className="space-y-2 text-sm text-amber-700">
                  <p><strong>Available Now:</strong> Text-based claim verification, evidence analysis, reputation building</p>
                  <p><strong>Coming Soon:</strong> Image and video analysis, advanced AI tools, enhanced media processing</p>
                  <p><strong>Timeline:</strong> Advanced features will be rolled out as our AI models reach production readiness</p>
                </div>
              </div>
            </div>
          </motion.div>
        </div>
      </section>

      {/* Benefits Section */}
      <section className="py-20 px-6 bg-white/50">
        <div className="max-w-7xl mx-auto">
          <motion.h2 
            className="text-4xl font-bold text-center text-gray-900 mb-16"
            initial={{ opacity: 0, y: 20 }}
            whileInView={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.6 }}
            viewport={{ once: true }}
          >
            Why Become an Aletheian?
          </motion.h2>
          
          <div className="grid md:grid-cols-3 gap-8">
            {[
              {
                icon: DollarSign,
                title: "Earn While You Verify",
                description: "Get paid for quality fact-checking work. Top Aletheians earn substantial income through our transparent payment system.",
                highlight: "Up to $500+ per month"
              },
              {
                icon: Award,
                title: "Build Your Reputation",
                description: "Develop a verifiable track record of accuracy and expertise. Your reputation opens doors to higher-paying assignments.",
                highlight: "Recognition & Growth"
              },
              {
                icon: Shield,
                title: "Combat Misinformation",
                description: "Make a real impact by helping people distinguish truth from falsehood in our information-rich world.",
                highlight: "Meaningful Work"
              }
            ].map((benefit, index) => (
              <motion.div
                key={index}
                className="glass-card p-8 rounded-xl card-hover text-center"
                initial={{ opacity: 0, y: 30 }}
                whileInView={{ opacity: 1, y: 0 }}
                transition={{ duration: 0.6, delay: index * 0.2 }}
                viewport={{ once: true }}
              >
                <benefit.icon className="h-12 w-12 text-secondary-600 mx-auto mb-4" />
                <h3 className="text-xl font-semibold text-gray-900 mb-3">{benefit.title}</h3>
                <p className="text-gray-600 mb-4">{benefit.description}</p>
                <div className="text-secondary-600 font-semibold">{benefit.highlight}</div>
              </motion.div>
            ))}
          </div>
        </div>
      </section>

      {/* Requirements Section */}
      <section className="py-20 px-6">
        <div className="max-w-7xl mx-auto">
          <motion.h2 
            className="text-4xl font-bold text-center text-gray-900 mb-16"
            initial={{ opacity: 0, y: 20 }}
            whileInView={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.6 }}
            viewport={{ once: true }}
          >
            Aletheian Requirements
          </motion.h2>
          
          <div className="grid md:grid-cols-2 gap-8">
            <motion.div
              className="glass-card p-8 rounded-xl"
              initial={{ opacity: 0, x: -30 }}
              whileInView={{ opacity: 1, x: 0 }}
              transition={{ duration: 0.6 }}
              viewport={{ once: true }}
            >
              <h3 className="text-2xl font-semibold text-gray-900 mb-6">Essential Qualifications</h3>
              <div className="space-y-4">
                {[
                  "Bachelor's degree or equivalent experience",
                  "Strong research and analytical skills",
                  "Excellent written communication",
                  "Attention to detail and accuracy",
                  "Ability to work independently",
                  "Commitment to objectivity and truth"
                ].map((requirement, index) => (
                  <div key={index} className="flex items-center">
                    <CheckCircle className="h-5 w-5 text-green-500 mr-3 flex-shrink-0" />
                    <span className="text-gray-700">{requirement}</span>
                  </div>
                ))}
              </div>
            </motion.div>

            <motion.div
              className="glass-card p-8 rounded-xl"
              initial={{ opacity: 0, x: 30 }}
              whileInView={{ opacity: 1, x: 0 }}
              transition={{ duration: 0.6 }}
              viewport={{ once: true }}
            >
              <h3 className="text-2xl font-semibold text-gray-900 mb-6">Preferred Experience</h3>
              <div className="space-y-4">
                {[
                  "Journalism or media background",
                  "Academic research experience",
                  "Subject matter expertise",
                  "Previous fact-checking work",
                  "Knowledge of verification tools",
                  "Understanding of bias and misinformation"
                ].map((preference, index) => (
                  <div key={index} className="flex items-center">
                    <Star className="h-5 w-5 text-yellow-500 mr-3 flex-shrink-0" />
                    <span className="text-gray-700">{preference}</span>
                  </div>
                ))}
              </div>
            </motion.div>
          </div>
        </div>
      </section>

      {/* Process Section */}
      <section className="py-20 px-6 bg-white/50">
        <div className="max-w-7xl mx-auto">
          <motion.h2 
            className="text-4xl font-bold text-center text-gray-900 mb-16"
            initial={{ opacity: 0, y: 20 }}
            whileInView={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.6 }}
            viewport={{ once: true }}
          >
            Application Process
          </motion.h2>
          
          <div className="grid md:grid-cols-4 gap-8">
            {[
              {
                step: 1,
                title: "Submit Application",
                description: "Complete our comprehensive application form with your background and expertise areas.",
                icon: Target
              },
              {
                step: 2,
                title: "Skills Assessment",
                description: "Complete a fact-checking assessment to demonstrate your analytical abilities.",
                icon: Zap
              },
              {
                step: 3,
                title: "Review Process",
                description: "Our team reviews your application and assessment results thoroughly.",
                icon: Users
              },
              {
                step: 4,
                title: "Start Fact-Checking",
                description: "Once approved, begin verifying claims and building your reputation.",
                icon: CheckCircle
              }
            ].map((step, index) => (
              <motion.div
                key={index}
                className="text-center"
                initial={{ opacity: 0, y: 30 }}
                whileInView={{ opacity: 1, y: 0 }}
                transition={{ duration: 0.6, delay: index * 0.2 }}
                viewport={{ once: true }}
              >
                <div className="relative mb-6">
                  <div className="w-16 h-16 bg-secondary-100 rounded-full flex items-center justify-center mx-auto mb-4">
                    <step.icon className="h-8 w-8 text-secondary-600" />
                  </div>
                  <div className="absolute -top-2 -right-2 w-8 h-8 bg-secondary-600 text-white rounded-full flex items-center justify-center text-sm font-bold">
                    {step.step}
                  </div>
                </div>
                <h3 className="text-xl font-semibold text-gray-900 mb-3">{step.title}</h3>
                <p className="text-gray-600">{step.description}</p>
              </motion.div>
            ))}
          </div>
        </div>
      </section>

      {/* Ranking System */}
      <section className="py-20 px-6">
        <div className="max-w-7xl mx-auto">
          <motion.h2 
            className="text-4xl font-bold text-center text-gray-900 mb-16"
            initial={{ opacity: 0, y: 20 }}
            whileInView={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.6 }}
            viewport={{ once: true }}
          >
            Aletheian Ranking System
          </motion.h2>
          
          <div className="grid md:grid-cols-5 gap-6">
            {[
              { rank: 'Novice', points: '0-49', color: 'gray', description: 'Starting your journey' },
              { rank: 'Apprentice', points: '50-199', color: 'blue', description: 'Learning the ropes' },
              { rank: 'Journeyman', points: '200-499', color: 'green', description: 'Skilled practitioner' },
              { rank: 'Expert', points: '500-999', color: 'purple', description: 'Recognized authority' },
              { rank: 'Master', points: '1000+', color: 'yellow', description: 'Elite fact-checker' }
            ].map((rank, index) => (
              <motion.div
                key={index}
                className={`glass-card p-6 rounded-xl text-center border-t-4 border-${rank.color}-500`}
                initial={{ opacity: 0, y: 30 }}
                whileInView={{ opacity: 1, y: 0 }}
                transition={{ duration: 0.6, delay: index * 0.1 }}
                viewport={{ once: true }}
              >
                <div className={`w-12 h-12 bg-${rank.color}-100 rounded-full flex items-center justify-center mx-auto mb-4`}>
                  <Star className={`h-6 w-6 text-${rank.color}-600`} />
                </div>
                <h3 className="text-lg font-semibold text-gray-900 mb-2">{rank.rank}</h3>
                <p className="text-sm text-gray-600 mb-2">{rank.points} points</p>
                <p className="text-xs text-gray-500">{rank.description}</p>
              </motion.div>
            ))}
          </div>
        </div>
      </section>

      {/* CTA Section */}
      <section className="py-20 px-6 bg-gradient-to-r from-secondary-600 to-purple-600">
        <div className="max-w-4xl mx-auto text-center text-white">
          <motion.h2 
            className="text-4xl font-bold mb-6"
            initial={{ opacity: 0, y: 20 }}
            whileInView={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.6 }}
            viewport={{ once: true }}
          >
            Ready to Make a Difference?
          </motion.h2>
          
          <motion.p 
            className="text-xl mb-8 opacity-90"
            initial={{ opacity: 0, y: 20 }}
            whileInView={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.6, delay: 0.2 }}
            viewport={{ once: true }}
          >
            Join the fight against misinformation. Apply to become an Aletheian today 
            and start earning while making the world more informed.
          </motion.p>
          
          <motion.div 
            className="flex flex-col sm:flex-row gap-4 justify-center"
            initial={{ opacity: 0, y: 20 }}
            whileInView={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.6, delay: 0.4 }}
            viewport={{ once: true }}
          >
            <Link href="/(auth)/signup/aletheian" className="bg-white text-secondary-600 hover:bg-gray-100 font-semibold py-3 px-8 rounded-lg transition-all duration-200 shadow-lg hover:shadow-xl">
              Start Your Application
            </Link>
            <Link href="/shared/support" className="border-2 border-white text-white hover:bg-white hover:text-secondary-600 font-semibold py-3 px-8 rounded-lg transition-all duration-200">
              Have Questions?
            </Link>
          </motion.div>
        </div>
      </section>

      {/* Footer */}
      <footer className="bg-gray-900 text-white py-12 px-6">
        <div className="max-w-7xl mx-auto text-center">
          <div className="flex items-center justify-center space-x-2 mb-4">
            <Shield className="h-6 w-6 text-secondary-400" />
            <span className="text-xl font-bold">Aletheia</span>
          </div>
          <p className="text-gray-400">
            Building a more truthful world, one fact at a time.
          </p>
        </div>
      </footer>
    </div>
  )
}