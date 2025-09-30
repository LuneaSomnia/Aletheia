'use client'

import { motion } from 'framer-motion'
import Link from 'next/link'
import { Search, Shield, Users, Award, ArrowRight, CircleCheck as CheckCircle, Star, Zap, Target } from 'lucide-react'

export default function HomePage() {
  return (
    <div className="min-h-screen particle-bg">
      {/* Navigation */}
      <nav className="liquid-glass fixed top-0 left-0 right-0 z-50 px-6 py-4">
        <div className="max-w-7xl mx-auto flex items-center justify-between">
          <motion.div 
            className="flex items-center space-x-2"
            initial={{ opacity: 0, x: -20 }}
            animate={{ opacity: 1, x: 0 }}
            transition={{ duration: 0.5 }}
          >
            <Shield className="h-8 w-8 text-primary-600" />
            <span className="text-2xl font-bold gradient-text">Aletheia</span>
          </motion.div>
          
          <motion.div 
            className="flex items-center space-x-4"
            initial={{ opacity: 0, x: 20 }}
            animate={{ opacity: 1, x: 0 }}
            transition={{ duration: 0.5, delay: 0.2 }}
          >
            <Link href="/(auth)/login" className="text-gray-700 hover:text-primary-600 transition-colors">
              Login
            </Link>
            <Link href="/(auth)/signup/user" className="btn-primary">
              Get Started
            </Link>
          </motion.div>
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
            Truth Through{' '}
            <span className="gradient-text">Verification</span>
          </motion.h1>
          
          <motion.p 
            className="text-xl text-gray-600 mb-8 max-w-3xl mx-auto text-balance"
            initial={{ opacity: 0, y: 20 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.8, delay: 0.2 }}
          >
            Aletheia is a decentralized fact-checking platform where expert Aletheians 
            verify claims with evidence-based analysis, ensuring truth prevails in our digital age.
          </motion.p>
          
          <motion.div 
            className="flex flex-col sm:flex-row gap-4 justify-center items-center"
            initial={{ opacity: 0, y: 20 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.8, delay: 0.4 }}
          >
            <Link href="/(auth)/signup/user" className="btn-primary text-lg px-8 py-3">
              Submit a Claim
              <ArrowRight className="ml-2 h-5 w-5" />
            </Link>
            <Link href="/(auth)/signup/aletheian" className="btn-secondary text-lg px-8 py-3">
              Become an Aletheian
            </Link>
          </motion.div>
        </div>
      </section>

      {/* Features Section */}
      <section className="py-20 px-6 bg-white/50">
        <div className="max-w-7xl mx-auto">
          <motion.h2 
            className="text-4xl font-bold text-center text-gray-900 mb-16"
            initial={{ opacity: 0, y: 20 }}
            whileInView={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.6 }}
            viewport={{ once: true }}
          >
            How Aletheia Works
          </motion.h2>
          
          <div className="grid md:grid-cols-3 gap-8">
            {[
              {
                icon: Search,
                title: "Submit Claims",
                description: "Users submit claims with context, sources, and media for verification by expert Aletheians.",
                color: "text-blue-600"
              },
              {
                icon: Shield,
                title: "Expert Verification",
                description: "Certified Aletheians analyze claims using evidence-based methodology and provide detailed verdicts.",
                color: "text-green-600"
              },
              {
                icon: Award,
                title: "Transparent Results",
                description: "All verdicts are stored immutably with full reasoning, evidence, and confidence scores.",
                color: "text-purple-600"
              }
            ].map((feature, index) => (
              <motion.div
                key={index}
                className="liquid-glass p-8 rounded-xl card-hover"
                initial={{ opacity: 0, y: 30 }}
                whileInView={{ opacity: 1, y: 0 }}
                transition={{ duration: 0.6, delay: index * 0.2 }}
                viewport={{ once: true }}
              >
                <feature.icon className={`h-12 w-12 ${feature.color} mb-4`} />
                <h3 className="text-xl font-semibold text-gray-900 mb-3">{feature.title}</h3>
                <p className="text-gray-600">{feature.description}</p>
              </motion.div>
            ))}
          </div>
        </div>
      </section>

      {/* Trust Indicators */}
      <section className="py-20 px-6">
        <div className="max-w-7xl mx-auto">
          <motion.h2 
            className="text-4xl font-bold text-center text-gray-900 mb-16"
            initial={{ opacity: 0, y: 20 }}
            whileInView={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.6 }}
            viewport={{ once: true }}
          >
            Built for Trust & Transparency
          </motion.h2>
          
          <div className="grid md:grid-cols-4 gap-8">
            {[
              { icon: Shield, title: "Blockchain Security", description: "Immutable storage on Internet Computer" },
              { icon: Users, title: "Expert Network", description: "Verified professional fact-checkers" },
              { icon: Star, title: "Quality Assurance", description: "Peer review and reputation system" },
              { icon: Zap, title: "AI-Powered Tools", description: "Advanced research assistance" }
            ].map((feature, index) => (
              <motion.div
                key={index}
                className="text-center"
                initial={{ opacity: 0, y: 30 }}
                whileInView={{ opacity: 1, y: 0 }}
                transition={{ duration: 0.6, delay: index * 0.1 }}
                viewport={{ once: true }}
              >
                <div className="w-16 h-16 bg-primary-100 rounded-full flex items-center justify-center mx-auto mb-4">
                  <feature.icon className="h-8 w-8 text-primary-600" />
                </div>
                <h3 className="text-lg font-semibold text-gray-900 mb-2">{feature.title}</h3>
                <p className="text-gray-600 text-sm">{feature.description}</p>
              </motion.div>
            ))}
          </div>
        </div>
      </section>

      {/* Stats Section */}
      <section className="py-20 px-6 bg-white/50">
        <div className="max-w-7xl mx-auto">
          <div className="grid md:grid-cols-4 gap-8 text-center">
            {[
              { number: "1,247", label: "Claims Verified", suffix: "" },
              { number: "89", label: "Expert Aletheians", suffix: "" },
              { number: "94", label: "Accuracy Rate", suffix: "%" },
              { number: "23", label: "Countries Served", suffix: "" }
            ].map((stat, index) => (
              <motion.div
                key={index}
                className="liquid-glass p-6 rounded-xl"
                initial={{ opacity: 0, scale: 0.9 }}
                whileInView={{ opacity: 1, scale: 1 }}
                transition={{ duration: 0.6, delay: index * 0.1 }}
                viewport={{ once: true }}
              >
                <div className="text-4xl font-bold gradient-text mb-2">
                  {stat.number}{stat.suffix}
                </div>
                <div className="text-gray-600">{stat.label}</div>
              </motion.div>
            ))}
          </div>
        </div>
      </section>

      {/* CTA Section */}
      <section className="py-20 px-6 bg-gradient-to-r from-primary-600 to-secondary-600">
        <div className="max-w-4xl mx-auto text-center text-white">
          <motion.h2 
            className="text-4xl font-bold mb-6"
            initial={{ opacity: 0, y: 20 }}
            whileInView={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.6 }}
            viewport={{ once: true }}
          >
            Ready to Join the Truth Revolution?
          </motion.h2>
          
          <motion.p 
            className="text-xl mb-8 opacity-90"
            initial={{ opacity: 0, y: 20 }}
            whileInView={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.6, delay: 0.2 }}
            viewport={{ once: true }}
          >
            Whether you want to verify claims or become a certified fact-checker, 
            Aletheia provides the tools and community you need.
          </motion.p>
          
          <motion.div 
            className="flex flex-col sm:flex-row gap-4 justify-center"
            initial={{ opacity: 0, y: 20 }}
            whileInView={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.6, delay: 0.4 }}
            viewport={{ once: true }}
          >
            <Link href="/(auth)/signup/user" className="bg-white text-primary-600 hover:bg-gray-100 font-semibold py-3 px-8 rounded-lg transition-all duration-200 shadow-lg hover:shadow-xl">
              Start Fact-Checking
            </Link>
            <Link href="/(auth)/signup/aletheian" className="border-2 border-white text-white hover:bg-white hover:text-primary-600 font-semibold py-3 px-8 rounded-lg transition-all duration-200">
              Apply as Aletheian
            </Link>
          </motion.div>
        </div>
      </section>

      {/* Footer */}
      <footer className="bg-gray-900 text-white py-12 px-6">
        <div className="max-w-7xl mx-auto">
          <div className="flex flex-col md:flex-row justify-between items-center">
            <div className="flex items-center space-x-2 mb-4 md:mb-0">
              <Shield className="h-6 w-6 text-primary-400" />
              <span className="text-xl font-bold">Aletheia</span>
            </div>
            
            <div className="flex space-x-6 text-sm">
              <Link href="/about" className="hover:text-primary-400 transition-colors">About</Link>
              <Link href="/privacy" className="hover:text-primary-400 transition-colors">Privacy</Link>
              <Link href="/terms" className="hover:text-primary-400 transition-colors">Terms</Link>
              <Link href="/shared/support" className="hover:text-primary-400 transition-colors">Support</Link>
            </div>
          </div>
          
          <div className="border-t border-gray-800 mt-8 pt-8 text-center text-sm text-gray-400">
            © 2024 Aletheia. All rights reserved. Built on the Internet Computer.
          </div>
        </div>
      </footer>
    </div>
  )
}