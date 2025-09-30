import { create } from 'zustand'
import { persist } from 'zustand/middleware'
import { User } from '@/services/auth'
import { AletheianProfile } from '@/services/aletheian'
import { UserProgress } from '@/services/user'

interface AuthState {
  user: User | null
  sessionToken: string | null
  isAuthenticated: boolean
  isLoading: boolean
  setUser: (user: User | null) => void
  setSessionToken: (token: string | null) => void
  setLoading: (loading: boolean) => void
  logout: () => void
}

interface ProfileState {
  aletheianProfile: AletheianProfile | null
  userProgress: UserProgress | null
  setAletheianProfile: (profile: AletheianProfile | null) => void
  setUserProgress: (progress: UserProgress | null) => void
}

interface UIState {
  theme: 'light' | 'dark'
  sidebarOpen: boolean
  notifications: Notification[]
  setTheme: (theme: 'light' | 'dark') => void
  setSidebarOpen: (open: boolean) => void
  addNotification: (notification: Omit<Notification, 'id' | 'timestamp'>) => void
  removeNotification: (id: string) => void
  clearNotifications: () => void
}

interface Notification {
  id: string
  type: 'success' | 'error' | 'warning' | 'info'
  title: string
  message: string
  timestamp: number
  duration?: number
}

// Auth Store
export const useAuthStore = create<AuthState>()(
  persist(
    (set) => ({
      user: null,
      sessionToken: null,
      isAuthenticated: false,
      isLoading: false,
      setUser: (user) => set({ user, isAuthenticated: !!user }),
      setSessionToken: (sessionToken) => set({ sessionToken }),
      setLoading: (isLoading) => set({ isLoading }),
      logout: () => set({ 
        user: null, 
        sessionToken: null, 
        isAuthenticated: false 
      }),
    }),
    {
      name: 'aletheia-auth',
      partialize: (state) => ({
        user: state.user,
        sessionToken: state.sessionToken,
        isAuthenticated: state.isAuthenticated,
      }),
    }
  )
)

// Profile Store
export const useProfileStore = create<ProfileState>((set) => ({
  aletheianProfile: null,
  userProgress: null,
  setAletheianProfile: (aletheianProfile) => set({ aletheianProfile }),
  setUserProgress: (userProgress) => set({ userProgress }),
}))

// UI Store
export const useUIStore = create<UIState>()(
  persist(
    (set, get) => ({
      theme: 'light',
      sidebarOpen: false,
      notifications: [],
      setTheme: (theme) => set({ theme }),
      setSidebarOpen: (sidebarOpen) => set({ sidebarOpen }),
      addNotification: (notification) => {
        const id = Math.random().toString(36).substr(2, 9)
        const timestamp = Date.now()
        const newNotification = { ...notification, id, timestamp }
        
        set((state) => ({
          notifications: [...state.notifications, newNotification]
        }))

        // Auto-remove notification after duration
        if (notification.duration !== 0) {
          setTimeout(() => {
            get().removeNotification(id)
          }, notification.duration || 5000)
        }
      },
      removeNotification: (id) => set((state) => ({
        notifications: state.notifications.filter(n => n.id !== id)
      })),
      clearNotifications: () => set({ notifications: [] }),
    }),
    {
      name: 'aletheia-ui',
      partialize: (state) => ({
        theme: state.theme,
        sidebarOpen: state.sidebarOpen,
      }),
    }
  )
)

// Claim Store
interface ClaimState {
  currentClaim: any | null
  userClaims: any[]
  assignedClaims: any[]
  availableClaims: any[]
  setCurrentClaim: (claim: any | null) => void
  setUserClaims: (claims: any[]) => void
  setAssignedClaims: (claims: any[]) => void
  setAvailableClaims: (claims: any[]) => void
  addClaim: (claim: any) => void
  updateClaim: (claimId: string, updates: Partial<any>) => void
}

export const useClaimStore = create<ClaimState>((set, get) => ({
  currentClaim: null,
  userClaims: [],
  assignedClaims: [],
  availableClaims: [],
  setCurrentClaim: (currentClaim) => set({ currentClaim }),
  setUserClaims: (userClaims) => set({ userClaims }),
  setAssignedClaims: (assignedClaims) => set({ assignedClaims }),
  setAvailableClaims: (availableClaims) => set({ availableClaims }),
  addClaim: (claim) => set((state) => ({
    userClaims: [...state.userClaims, claim]
  })),
  updateClaim: (claimId, updates) => set((state) => ({
    userClaims: state.userClaims.map(claim => 
      claim.id === claimId ? { ...claim, ...updates } : claim
    ),
    assignedClaims: state.assignedClaims.map(claim => 
      claim.id === claimId ? { ...claim, ...updates } : claim
    ),
    availableClaims: state.availableClaims.map(claim => 
      claim.id === claimId ? { ...claim, ...updates } : claim
    ),
    currentClaim: state.currentClaim?.id === claimId 
      ? { ...state.currentClaim, ...updates } 
      : state.currentClaim
  }))
}))

// Learning Store
interface LearningState {
  scenarios: any[]
  currentScenario: any | null
  leaderboard: any[]
  setScenarios: (scenarios: any[]) => void
  setCurrentScenario: (scenario: any | null) => void
  setLeaderboard: (leaderboard: any[]) => void
}

export const useLearningStore = create<LearningState>((set) => ({
  scenarios: [],
  currentScenario: null,
  leaderboard: [],
  setScenarios: (scenarios) => set({ scenarios }),
  setCurrentScenario: (currentScenario) => set({ currentScenario }),
  setLeaderboard: (leaderboard) => set({ leaderboard }),
}))

export type { Notification }