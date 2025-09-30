import { useEffect } from 'react'
import { useAuthStore, useProfileStore, useUIStore } from './store'
import { authClient } from '@/services/auth'
import { aletheianClient } from '@/services/aletheian'
import { userClient } from '@/services/user'
import { UserRole } from '@/services/auth'

// Auth hooks
export const useAuth = () => {
  const { user, sessionToken, isAuthenticated, isLoading, setUser, setSessionToken, setLoading, logout } = useAuthStore()

  const login = async (email: string, password: string) => {
    setLoading(true)
    try {
      const token = await authClient.login(email, password)
      setSessionToken(token)
      
      const currentUser = await authClient.getCurrentUser()
      setUser(currentUser)
      
      return currentUser
    } catch (error) {
      throw error
    } finally {
      setLoading(false)
    }
  }

  const register = async (email: string, password: string, role: UserRole = 'User') => {
    setLoading(true)
    try {
      const newUser = await authClient.register(email, password, role)
      
      // Auto-login after registration
      const token = await authClient.login(email, password) 
      setSessionToken(token)
      setUser(newUser)
      
      return newUser
    } catch (error) {
      throw error
    } finally {
      setLoading(false)
    }
  }

  const logoutUser = async () => {
    setLoading(true)
    try {
      await authClient.logout()
      logout()
    } catch (error) {
      // Even if logout fails on backend, clear local state
      logout()
    } finally {
      setLoading(false)
    }
  }

  const validateSession = async () => {
    if (!sessionToken) return false
    
    try {
      const isValid = await authClient.validateSession()
      if (!isValid) {
        logout()
        return false
      }
      
      if (!user) {
        const currentUser = await authClient.getCurrentUser()
        setUser(currentUser)
      }
      
      return true
    } catch (error) {
      logout()
      return false
    }
  }

  return {
    user,
    sessionToken,
    isAuthenticated,
    isLoading,
    login,
    register,
    logout: logoutUser,
    validateSession,
  }
}

// Profile hooks
export const useProfile = () => {
  const { aletheianProfile, userProgress, setAletheianProfile, setUserProgress } = useProfileStore()
  const { user } = useAuthStore()

  const loadAletheianProfile = async () => {
    if (!user || user.role !== 'Aletheian') return null
    
    try {
      const profile = await aletheianClient.getProfile(user.id)
      setAletheianProfile(profile)
      return profile
    } catch (error) {
      console.error('Failed to load Aletheian profile:', error)
      // Create a default profile for development
      const defaultProfile = {
        user_id: user.id,
        specializations: ['Health', 'Science'],
        reputation_score: 150,
        total_claims_processed: 5,
        accuracy_rate: 0.94,
        rank: 'Apprentice' as const,
        badges: ['First Verification'],
        warnings: 0,
        is_approved: true,
        stripe_account_id: 'acct_test123'
      }
      setAletheianProfile(defaultProfile)
      return null
    }
  }

  const loadUserProgress = async () => {
    if (!user) return null
    
    try {
      const progress = await userClient.getUserProgress(user.id)
      setUserProgress(progress)
      return progress
    } catch (error) {
      console.error('Failed to load user progress:', error)
      return null
    }
  }

  const createAletheianProfile = async (specializations: string[]) => {
    if (!user) throw new Error('User not authenticated')
    
    try {
      const profile = await aletheianClient.createProfile(user.id, specializations)
      setAletheianProfile(profile)
      return profile
    } catch (error) {
      throw error
    }
  }

  return {
    aletheianProfile,
    userProgress,
    loadAletheianProfile,
    loadUserProgress,
    createAletheianProfile,
  }
}

// Notification hooks
export const useNotifications = () => {
  const { notifications, addNotification, removeNotification, clearNotifications } = useUIStore()

  const showSuccess = (title: string, message: string, duration?: number) => {
    addNotification({ type: 'success', title, message, duration })
  }

  const showError = (title: string, message: string, duration?: number) => {
    addNotification({ type: 'error', title, message, duration })
  }

  const showWarning = (title: string, message: string, duration?: number) => {
    addNotification({ type: 'warning', title, message, duration })
  }

  const showInfo = (title: string, message: string, duration?: number) => {
    addNotification({ type: 'info', title, message, duration })
  }

  return {
    notifications,
    showSuccess,
    showError,
    showWarning,
    showInfo,
    removeNotification,
    clearNotifications,
  }
}

// Auto-load user data on auth change
export const useAutoLoadUserData = () => {
  const { user, isAuthenticated } = useAuthStore()
  const { loadAletheianProfile, loadUserProgress } = useProfile()

  useEffect(() => {
    if (isAuthenticated && user) {
      // Load user progress for all users
      loadUserProgress()
      
      // Load Aletheian profile if user is an Aletheian
      if (user.role === 'Aletheian') {
        loadAletheianProfile()
      }
    }
  }, [isAuthenticated, user, loadAletheianProfile, loadUserProgress])
}

// Session validation hook
export const useSessionValidation = () => {
  const { validateSession } = useAuth()

  useEffect(() => {
    // Validate session on app load
    validateSession()

    // Set up periodic session validation
    const interval = setInterval(() => {
      validateSession()
    }, 5 * 60 * 1000) // Check every 5 minutes

    return () => clearInterval(interval)
  }, [validateSession])
}

// Theme hook
export const useTheme = () => {
  const { theme, setTheme } = useUIStore()

  const toggleTheme = () => {
    setTheme(theme === 'light' ? 'dark' : 'light')
  }

  useEffect(() => {
    // Apply theme to document
    document.documentElement.classList.toggle('dark', theme === 'dark')
  }, [theme])

  return {
    theme,
    setTheme,
    toggleTheme,
  }
}

// Sidebar hook
export const useSidebar = () => {
  const { sidebarOpen, setSidebarOpen } = useUIStore()

  const toggleSidebar = () => {
    setSidebarOpen(!sidebarOpen)
  }

  const closeSidebar = () => {
    setSidebarOpen(false)
  }

  const openSidebar = () => {
    setSidebarOpen(true)
  }

  return {
    sidebarOpen,
    toggleSidebar,
    closeSidebar,
    openSidebar,
  }
}