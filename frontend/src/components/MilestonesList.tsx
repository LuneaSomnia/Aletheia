'use client'

import { motion } from 'framer-motion'
import { Trophy, Star, Award, Target, Zap, Crown } from 'lucide-react'

interface Milestone {
  id: string
  title: string
  description: string
  achieved: boolean
  achieved_at?: string
  xp_reward: number
  icon_type: 'trophy' | 'star' | 'award' | 'target' | 'zap' | 'crown'
}

interface MilestonesListProps {
  milestones: Milestone[]
  showAll?: boolean
}

export default function MilestonesList({ milestones, showAll = false }: MilestonesListProps) {
  const getIcon = (iconType: string) => {
    switch (iconType) {
      case 'trophy':
        return Trophy
      case 'star':
        return Star
      case 'award':
        return Award
      case 'target':
        return Target
      case 'zap':
        return Zap
      case 'crown':
        return Crown
      default:
        return Star
    }
  }

  const displayedMilestones = showAll ? milestones : milestones.slice(0, 5)

  return (
    <div className="space-y-4">
      {displayedMilestones.map((milestone, index) => {
        const IconComponent = getIcon(milestone.icon_type)
        
        return (
          <motion.div
            key={milestone.id}
            className={`p-4 rounded-lg border transition-all ${
              milestone.achieved 
                ? 'bg-gradient-to-r from-yellow-50 to-orange-50 border-yellow-200' 
                : 'bg-gray-50 border-gray-200'
            }`}
            initial={{ opacity: 0, x: -20 }}
            animate={{ opacity: 1, x: 0 }}
            transition={{ duration: 0.3, delay: index * 0.1 }}
          >
            <div className="flex items-start space-x-4">
              <div className={`flex-shrink-0 w-12 h-12 rounded-full flex items-center justify-center ${
                milestone.achieved 
                  ? 'bg-gradient-to-r from-yellow-400 to-orange-400 text-white' 
                  : 'bg-gray-200 text-gray-400'
              }`}>
                <IconComponent className="h-6 w-6" />
              </div>
              
              <div className="flex-1">
                <div className="flex items-center justify-between mb-2">
                  <h4 className={`font-semibold ${
                    milestone.achieved ? 'text-yellow-800' : 'text-gray-700'
                  }`}>
                    {milestone.title}
                  </h4>
                  <div className="flex items-center space-x-2">
                    <span className={`px-2 py-1 rounded-full text-xs font-medium ${
                      milestone.achieved 
                        ? 'bg-yellow-100 text-yellow-800' 
                        : 'bg-gray-100 text-gray-600'
                    }`}>
                      {milestone.xp_reward} XP
                    </span>
                    {milestone.achieved && (
                      <span className="text-xs text-yellow-600 font-medium">
                        ✓ Achieved
                      </span>
                    )}
                  </div>
                </div>
                
                <p className={`text-sm ${
                  milestone.achieved ? 'text-yellow-700' : 'text-gray-600'
                }`}>
                  {milestone.description}
                </p>
                
                {milestone.achieved && milestone.achieved_at && (
                  <p className="text-xs text-yellow-600 mt-2">
                    Achieved on {new Date(milestone.achieved_at).toLocaleDateString()}
                  </p>
                )}
              </div>
            </div>
          </motion.div>
        )
      })}
      
      {milestones.length === 0 && (
        <div className="text-center py-8 text-gray-500">
          <Trophy className="h-12 w-12 mx-auto mb-3 text-gray-300" />
          <p>No milestones available yet</p>
          <p className="text-xs mt-1">Complete scenarios to unlock achievements!</p>
        </div>
      )}
      
      {!showAll && milestones.length > 5 && (
        <div className="text-center">
          <button className="text-primary-600 hover:text-primary-700 text-sm font-medium">
            View All Milestones ({milestones.length})
          </button>
        </div>
      )}
    </div>
  )
}