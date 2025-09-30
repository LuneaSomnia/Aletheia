import { Actor, HttpAgent } from '@dfinity/agent'
import { Principal } from '@dfinity/principal'

// TODO: Import generated types from candid
interface AletheianProfile {
  user_id: string
  specializations: string[]
  reputation_score: number
  total_claims_processed: number
  accuracy_rate: number
  rank: AletheianRank
  badges: string[]
  warnings: number
  is_approved: boolean
  stripe_account_id?: string
}

type AletheianRank = 'Novice' | 'Apprentice' | 'Journeyman' | 'Expert' | 'Master'

interface AletheianService {
  create_aletheian_profile: (user_id: string, specializations: string[]) => Promise<{ Ok: AletheianProfile } | { Err: any }>
  get_aletheian_profile: (user_id: string) => Promise<{ Ok: AletheianProfile } | { Err: any }>
  update_aletheian_profile: (profile: AletheianProfile) => Promise<{ Ok: AletheianProfile } | { Err: any }>
  approve_aletheian: (user_id: string, approved: boolean) => Promise<{ Ok: AletheianProfile } | { Err: any }>
  update_reputation: (user_id: string, score_delta: number) => Promise<{ Ok: AletheianProfile } | { Err: any }>
  add_warning: (user_id: string) => Promise<{ Ok: AletheianProfile } | { Err: any }>
  add_badge: (user_id: string, badge: string) => Promise<{ Ok: AletheianProfile } | { Err: any }>
  get_approved_aletheians: () => Promise<AletheianProfile[]>
  get_pending_aletheians: () => Promise<AletheianProfile[]>
}

class AletheianClient {
  private actor: AletheianService | null = null
  private agent: HttpAgent | null = null

  async init() {
    const host = process.env.NEXT_PUBLIC_IC_HOST || 'http://localhost:4943'
    this.agent = new HttpAgent({ host })

    // Fetch root key for local development
    if (process.env.NEXT_PUBLIC_DFX_NETWORK === 'local') {
      await this.agent.fetchRootKey()
    }

    const canisterId = process.env.NEXT_PUBLIC_ALETHEIAN_CANISTER_ID
    if (!canisterId) {
      throw new Error('Aletheian canister ID not configured')
    }

    // TODO: Replace with generated IDL
    this.actor = Actor.createActor({} as any, {
      agent: this.agent,
      canisterId: Principal.fromText(canisterId),
    }) as AletheianService
  }

  async createProfile(userId: string, specializations: string[]) {
    // Mock profile creation for development
    const mockProfile: AletheianProfile = {
      user_id: userId,
      specializations,
      reputation_score: 0,
      total_claims_processed: 0,
      accuracy_rate: 0,
      rank: 'Novice',
      badges: [],
      warnings: 0,
      is_approved: false,
      stripe_account_id: undefined
    }
    
    return mockProfile
  }

  async getProfile(userId: string) {
    // Mock profile retrieval for development
    const mockProfile: AletheianProfile = {
      user_id: userId,
      specializations: ['Health', 'Science'],
      reputation_score: 150,
      total_claims_processed: 5,
      accuracy_rate: 0.94,
      rank: 'Apprentice',
      badges: ['First Verification', 'Accuracy Expert'],
      warnings: 0,
      is_approved: true,
      stripe_account_id: 'acct_test123'
    }
    
    return mockProfile
  }

  async updateProfile(profile: AletheianProfile) {
    // Mock profile update for development
    return profile
  }

  async getApprovedAletheians() {
    // Mock approved aletheians for development
    return []
  }

  async getPendingAletheians() {
    // Mock pending aletheians for development
    return []
  }

  async approveAletheian(userId: string, approved: boolean) {
    // Mock aletheian approval for development
    const mockProfile: AletheianProfile = {
      user_id: userId,
      specializations: ['Health'],
      reputation_score: 0,
      total_claims_processed: 0,
      accuracy_rate: 0,
      rank: 'Novice',
      badges: [],
      warnings: 0,
      is_approved: approved,
      stripe_account_id: undefined
    }
    
    return mockProfile
  }

  async addBadge(userId: string, badge: string) {
    // Mock badge addition for development
    const mockProfile: AletheianProfile = {
      user_id: userId,
      specializations: ['Health'],
      reputation_score: 100,
      total_claims_processed: 3,
      accuracy_rate: 0.9,
      rank: 'Apprentice',
      badges: [badge],
      warnings: 0,
      is_approved: true,
      stripe_account_id: 'acct_test123'
    }
    
    return mockProfile
  }

  async addWarning(userId: string) {
    // Mock warning addition for development
    const mockProfile: AletheianProfile = {
      user_id: userId,
      specializations: ['Health'],
      reputation_score: 80,
      total_claims_processed: 3,
      accuracy_rate: 0.85,
      rank: 'Apprentice',
      badges: [],
      warnings: 1,
      is_approved: true,
      stripe_account_id: 'acct_test123'
    }
    
    return mockProfile
  }
}

export const aletheianClient = new AletheianClient()
export type { AletheianProfile, AletheianRank }