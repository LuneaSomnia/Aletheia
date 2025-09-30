'use client'

import { motion } from 'framer-motion'
import { CircleCheck as CheckCircle, Clock, Target, Star } from 'lucide-react'

interface MiniTask {
  id: string
  title: string
  description: string
  completed: boolean
  xp_reward: number
  difficulty: 'easy' | 'medium' | 'hard'
}

interface MiniTasksListProps {
  tasks: MiniTask[]
  onTaskComplete?: (taskId: string) => void
}

export default function MiniTasksList({ tasks, onTaskComplete }: MiniTasksListProps) {
  const getDifficultyColor = (difficulty: string) => {
    switch (difficulty) {
      case 'easy':
        return 'text-green-600 bg-green-50'
      case 'medium':
        return 'text-yellow-600 bg-yellow-50'
      case 'hard':
        return 'text-red-600 bg-red-50'
      default:
        return 'text-gray-600 bg-gray-50'
    }
  }

  return (
    <div className="space-y-3">
      {tasks.map((task, index) => (
        <motion.div
          key={task.id}
          className={`p-4 rounded-lg border transition-all cursor-pointer ${
            task.completed 
              ? 'bg-green-50 border-green-200' 
              : 'bg-white border-gray-200 hover:border-primary-300'
          }`}
          initial={{ opacity: 0, y: 10 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.3, delay: index * 0.1 }}
          onClick={() => !task.completed && onTaskComplete?.(task.id)}
        >
          <div className="flex items-start justify-between">
            <div className="flex items-start space-x-3 flex-1">
              <div className="flex-shrink-0 mt-1">
                {task.completed ? (
                  <CheckCircle className="h-5 w-5 text-green-500" />
                ) : (
                  <Clock className="h-5 w-5 text-gray-400" />
                )}
              </div>
              
              <div className="flex-1">
                <h4 className={`font-medium ${
                  task.completed ? 'text-green-800 line-through' : 'text-gray-900'
                }`}>
                  {task.title}
                </h4>
                <p className={`text-sm mt-1 ${
                  task.completed ? 'text-green-600' : 'text-gray-600'
                }`}>
                  {task.description}
                </p>
              </div>
            </div>
            
            <div className="flex items-center space-x-2 ml-4">
              <span className={`px-2 py-1 rounded-full text-xs font-medium ${getDifficultyColor(task.difficulty)}`}>
                {task.difficulty}
              </span>
              <div className="flex items-center text-purple-600">
                <Star className="h-3 w-3 mr-1" />
                <span className="text-xs font-medium">{task.xp_reward}</span>
              </div>
            </div>
          </div>
        </motion.div>
      ))}
      
      {tasks.length === 0 && (
        <div className="text-center py-8 text-gray-500">
          <Target className="h-12 w-12 mx-auto mb-3 text-gray-300" />
          <p>No tasks available at the moment</p>
        </div>
      )}
    </div>
  )
}