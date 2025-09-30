'use client'

import { motion } from 'framer-motion'

interface ProgressBarProps {
  current: number
  max: number
  label?: string
  showPercentage?: boolean
  color?: 'primary' | 'secondary' | 'success' | 'warning' | 'error'
  size?: 'sm' | 'md' | 'lg'
  animated?: boolean
}

export default function ProgressBar({
  current,
  max,
  label,
  showPercentage = true,
  color = 'primary',
  size = 'md',
  animated = true
}: ProgressBarProps) {
  const percentage = Math.min((current / max) * 100, 100)
  
  const colorClasses = {
    primary: 'bg-primary-500',
    secondary: 'bg-secondary-500',
    success: 'bg-green-500',
    warning: 'bg-yellow-500',
    error: 'bg-red-500'
  }
  
  const sizeClasses = {
    sm: 'h-2',
    md: 'h-3',
    lg: 'h-4'
  }
  
  const textSizes = {
    sm: 'text-xs',
    md: 'text-sm',
    lg: 'text-base'
  }

  return (
    <div className="w-full">
      {(label || showPercentage) && (
        <div className="flex justify-between items-center mb-2">
          {label && (
            <span className={`font-medium text-gray-700 ${textSizes[size]}`}>
              {label}
            </span>
          )}
          {showPercentage && (
            <span className={`text-gray-600 ${textSizes[size]}`}>
              {Math.round(percentage)}%
            </span>
          )}
        </div>
      )}
      
      <div className={`w-full bg-gray-200 rounded-full overflow-hidden ${sizeClasses[size]}`}>
        <motion.div
          className={`${colorClasses[color]} ${sizeClasses[size]} rounded-full`}
          initial={{ width: 0 }}
          animate={{ width: `${percentage}%` }}
          transition={animated ? { duration: 0.8, ease: "easeOut" } : { duration: 0 }}
        />
      </div>
      
      {(current !== undefined && max !== undefined) && (
        <div className="flex justify-between items-center mt-1">
          <span className={`text-gray-500 ${textSizes[size]}`}>
            {current.toLocaleString()}
          </span>
          <span className={`text-gray-500 ${textSizes[size]}`}>
            {max.toLocaleString()}
          </span>
        </div>
      )}
    </div>
  )
}