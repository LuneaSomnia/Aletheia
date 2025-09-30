'use client'

import { motion } from 'framer-motion'
import { 
  Clock, 
  UserCheck, 
  Loader, 
  CheckCircle, 
  AlertTriangle, 
  Flag 
} from 'lucide-react'
import { ClaimStatus as ClaimStatusType } from '@/services/claim'

interface ClaimStatusProps {
  status: ClaimStatusType
  showIcon?: boolean
  showText?: boolean
  size?: 'sm' | 'md' | 'lg'
}

export default function ClaimStatus({ 
  status, 
  showIcon = true, 
  showText = true,
  size = 'md'
}: ClaimStatusProps) {
  const config = getStatusConfig(status)
  
  const sizeClasses = {
    sm: 'text-xs px-2 py-1',
    md: 'text-sm px-3 py-1',
    lg: 'text-base px-4 py-2'
  }
  
  const iconSizes = {
    sm: 'h-3 w-3',
    md: 'h-4 w-4',
    lg: 'h-5 w-5'
  }

  return (
    <motion.div
      className={`inline-flex items-center rounded-full font-medium ${config.bgColor} ${config.textColor} ${sizeClasses[size]}`}
      initial={{ opacity: 0, scale: 0.8 }}
      animate={{ opacity: 1, scale: 1 }}
      transition={{ duration: 0.2 }}
    >
      {showIcon && (
        <config.icon className={`${iconSizes[size]} ${showText ? 'mr-1' : ''}`} />
      )}
      {showText && config.label}
    </motion.div>
  )
}

function getStatusConfig(status: ClaimStatusType) {
  switch (status) {
    case 'Submitted':
      return {
        icon: Clock,
        label: 'Submitted',
        bgColor: 'bg-blue-100',
        textColor: 'text-blue-800'
      }
    case 'Assigned':
      return {
        icon: UserCheck,
        label: 'Assigned',
        bgColor: 'bg-indigo-100',
        textColor: 'text-indigo-800'
      }
    case 'InProgress':
      return {
        icon: Loader,
        label: 'In Progress',
        bgColor: 'bg-yellow-100',
        textColor: 'text-yellow-800'
      }
    case 'Completed':
      return {
        icon: CheckCircle,
        label: 'Completed',
        bgColor: 'bg-green-100',
        textColor: 'text-green-800'
      }
    case 'Escalated':
      return {
        icon: AlertTriangle,
        label: 'Escalated',
        bgColor: 'bg-red-100',
        textColor: 'text-red-800'
      }
    case 'Flagged':
      return {
        icon: Flag,
        label: 'Flagged',
        bgColor: 'bg-red-100',
        textColor: 'text-red-800'
      }
    default:
      return {
        icon: Clock,
        label: 'Unknown',
        bgColor: 'bg-gray-100',
        textColor: 'text-gray-800'
      }
  }
}