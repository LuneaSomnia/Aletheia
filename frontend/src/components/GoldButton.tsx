'use client'

import { motion } from 'framer-motion'
import { ReactNode } from 'react'

interface GoldButtonProps {
  children: ReactNode
  onClick?: () => void
  disabled?: boolean
  className?: string
  type?: 'button' | 'submit' | 'reset'
}

export default function GoldButton({ 
  children, 
  onClick, 
  disabled = false, 
  className = '',
  type = 'button'
}: GoldButtonProps) {
  return (
    <motion.button
      type={type}
      onClick={onClick}
      disabled={disabled}
      className={`btn-primary ${className} ${disabled ? 'opacity-50 cursor-not-allowed' : ''}`}
      whileHover={!disabled ? { scale: 1.05 } : undefined}
      whileTap={!disabled ? { scale: 0.95 } : undefined}
      transition={{ duration: 0.2 }}
    >
      {children}
    </motion.button>
  )
}