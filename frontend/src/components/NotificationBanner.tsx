'use client'

import { motion, AnimatePresence } from 'framer-motion'
import { X, CheckCircle, AlertCircle, AlertTriangle, Info } from 'lucide-react'
import { useNotifications } from '@/state/hooks'
import { Notification } from '@/state/store'

export default function NotificationBanner() {
  const { notifications, removeNotification } = useNotifications()

  return (
    <div className="fixed top-4 right-4 z-50 space-y-2 max-w-sm">
      <AnimatePresence>
        {notifications.map((notification) => (
          <NotificationItem
            key={notification.id}
            notification={notification}
            onRemove={removeNotification}
          />
        ))}
      </AnimatePresence>
    </div>
  )
}

interface NotificationItemProps {
  notification: Notification
  onRemove: (id: string) => void
}

function NotificationItem({ notification, onRemove }: NotificationItemProps) {
  const config = getNotificationConfig(notification.type)

  return (
    <motion.div
      initial={{ opacity: 0, x: 300, scale: 0.3 }}
      animate={{ opacity: 1, x: 0, scale: 1 }}
      exit={{ opacity: 0, x: 300, scale: 0.5, transition: { duration: 0.2 } }}
      className={`glass-card p-4 rounded-lg shadow-lg border-l-4 ${config.borderColor} max-w-sm`}
    >
      <div className="flex items-start">
        <div className="flex-shrink-0">
          <config.icon className={`h-5 w-5 ${config.iconColor}`} />
        </div>
        
        <div className="ml-3 flex-1">
          <p className="text-sm font-medium text-gray-900">
            {notification.title}
          </p>
          <p className="mt-1 text-sm text-gray-600">
            {notification.message}
          </p>
        </div>
        
        <div className="ml-4 flex-shrink-0">
          <button
            onClick={() => onRemove(notification.id)}
            className="inline-flex text-gray-400 hover:text-gray-600 focus:outline-none focus:text-gray-600"
          >
            <X className="h-4 w-4" />
          </button>
        </div>
      </div>
    </motion.div>
  )
}

function getNotificationConfig(type: Notification['type']) {
  switch (type) {
    case 'success':
      return {
        icon: CheckCircle,
        iconColor: 'text-green-500',
        borderColor: 'border-green-500'
      }
    case 'error':
      return {
        icon: AlertCircle,
        iconColor: 'text-red-500',
        borderColor: 'border-red-500'
      }
    case 'warning':
      return {
        icon: AlertTriangle,
        iconColor: 'text-yellow-500',
        borderColor: 'border-yellow-500'
      }
    case 'info':
      return {
        icon: Info,
        iconColor: 'text-blue-500',
        borderColor: 'border-blue-500'
      }
    default:
      return {
        icon: Info,
        iconColor: 'text-gray-500',
        borderColor: 'border-gray-500'
      }
  }
}