'use client'

import { motion } from 'framer-motion'
import { ReactNode } from 'react'

interface GlassCardProps {
  children: ReactNode
  className?: string
  hover?: boolean
  dark?: boolean
}

export default function GlassCard({ 
  children, 
  className = '', 
  hover = false,
  dark = false 
}: GlassCardProps) {
  const baseClasses = dark ? 'glass-card-dark' : 'glass-card'
  const hoverClasses = hover ? 'card-hover' : ''
  
  return (
    <motion.div
      className={`${baseClasses} ${hoverClasses} rounded-xl ${className}`}
      initial={{ opacity: 0, y: 20 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ duration: 0.3 }}
      whileHover={hover ? { scale: 1.02 } : undefined}
    >
      {children}
    </motion.div>
  )
}