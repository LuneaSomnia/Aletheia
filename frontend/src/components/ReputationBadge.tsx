'use client'

import { motion } from 'framer-motion'
import { Star, Award, Crown, Shield, Zap } from 'lucide-react'
import { AletheianRank } from '@/services/aletheian'

interface ReputationBadgeProps {
  rank: AletheianRank
  score: number
  showScore?: boolean
  size?: 'sm' | 'md' | 'lg'
}

export default function ReputationBadge({ 
  rank, 
  score, 
  showScore = true, 
  size = 'md' 
}: ReputationBadgeProps) {
  const config = getRankConfig(rank)
  
  const sizeClasses = {
    sm: 'text-xs px-2 py-1',
    md: 'text-sm px-3 py-2',
    lg: 'text-base px-4 py-3'
  }
  
  const iconSizes = {
    sm: 'h-3 w-3',
    md: 'h-4 w-4',
    lg: 'h-5 w-5'
  }

  return (
    <motion.div
      className={`inline-flex items-center rounded-full font-semibold ${config.bgColor} ${config.textColor} ${sizeClasses[size]}`}
      initial={{ opacity: 0, scale: 0.8 }}
      animate={{ opacity: 1, scale: 1 }}
      whileHover={{ scale: 1.05 }}
      transition={{ duration: 0.2 }}
    >
      <config.icon className={`${iconSizes[size]} mr-1`} />
      <span>{config.label}</span>
      {showScore && (
        <span className="ml-2 opacity-80">
          ({score.toFixed(1)})
        </span>
      )}
    </motion.div>
  )
}

function getRankConfig(rank: AletheianRank) {
  switch (rank) {
    case 'Novice':
      return {
        icon: Star,
        label: 'Novice',
        bgColor: 'bg-gray-100',
        textColor: 'text-gray-800'
      }
    case 'Apprentice':
      return {
        icon: Zap,
        label: 'Apprentice',
        bgColor: 'bg-blue-100',
        textColor: 'text-blue-800'
      }
    case 'Journeyman':
      return {
        icon: Shield,
        label: 'Journeyman',
        bgColor: 'bg-green-100',
        textColor: 'text-green-800'
      }
    case 'Expert':
      return {
        icon: Award,
        label: 'Expert',
        bgColor: 'bg-purple-100',
        textColor: 'text-purple-800'
      }
    case 'Master':
      return {
        icon: Crown,
        label: 'Master',
        bgColor: 'bg-yellow-100',
        textColor: 'text-yellow-800'
      }
    default:
      return {
        icon: Star,
        label: 'Unknown',
        bgColor: 'bg-gray-100',
        textColor: 'text-gray-800'
      }
  }
}