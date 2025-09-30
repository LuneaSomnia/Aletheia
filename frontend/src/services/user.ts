import { Actor, HttpAgent } from '@dfinity/agent'
import { Principal } from '@dfinity/principal'

// TODO: Import generated types from candid
interface UserProgress {
  user_id: string
  total_xp: number
  level: number
  completed_scenarios: string[]
  milestones_achieved: string[]
  current_streak: number
  best_streak: number
}

interface UserService {
  create_user_profile: (user: any) => Promise<{ Ok: any } | { Err: any }>
  get_user_profile: (user_id: string) => Promise<{ Ok: any } | { Err: any }>
  update_user_profile: (user: any) => Promise<{ Ok: any } | { Err: any }>
  get_user_progress: (user_id: string) => Promise<{ Ok: UserProgress } | { Err: any }>
  update_user_progress: (progress: UserProgress) => Promise<{ Ok: UserProgress } | { Err: any }>
  list_users: (limit?: number, offset?: number) => Promise<any[]>
}

class UserClient {
  private actor: UserService | null = null
  private agent: HttpAgent | null = null

  async init() {
    const host = process.env.NEXT_PUBLIC_IC_HOST || 'http://localhost:4943'
    this.agent = new HttpAgent({ host })

    // Fetch root key for local development
    if (process.env.NEXT_PUBLIC_DFX_NETWORK === 'local') {
      await this.agent.fetchRootKey()
    }

    const canisterId = process.env.NEXT_PUBLIC_USER_CANISTER_ID
    if (!canisterId) {
      throw new Error('User canister ID not configured')
    }

    // TODO: Replace with generated IDL
    this.actor = Actor.createActor({} as any, {
      agent: this.agent,
      canisterId: Principal.fromText(canisterId),
    }) as UserService
  }

  async createProfile(user: any) {
    // Mock profile creation for development
    return user
  }

  async getProfile(userId: string) {
    // Mock profile retrieval for development
    return null
  }

  async updateProfile(user: any) {
    // Mock profile update for development
    return user
  }

  async getUserProgress(userId: string) {
    // Mock user progress for development
    return {
      user_id: userId,
      total_xp: 750,
      level: 2,
      completed_scenarios: ['scenario_1', 'scenario_2'],
      milestones_achieved: ['first_scenario'],
      current_streak: 3,
      best_streak: 5,
    }
  }

  async updateUserProgress(progress: UserProgress) {
    // Mock progress update for development
    return progress
  }

  async listUsers(limit?: number, offset?: number) {
    // Mock user list for development
    return []
  }
}

export const userClient = new UserClient()
export type { UserProgress }