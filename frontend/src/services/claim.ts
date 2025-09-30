import { Actor, HttpAgent } from '@dfinity/agent'
import { Principal } from '@dfinity/principal'
import { _SERVICE as ClaimService } from '../../../shared/generated/claim/claim.did.js'

interface Claim {
  id: string
  user_id: string
  content: string
  source?: string
  context?: string
  category: ClaimCategory
  media_urls: string[]
  status: ClaimStatus
  created_at: bigint
  assigned_aletheian?: string
  verdict?: Verdict
  flagged: boolean
  version: number
}

interface Verdict {
  id: string
  claim_id: string
  aletheian_id: string
  category: VerdictCategory
  confidence_score: number
  evidence: Evidence[]
  summary: string
  reasoning: string
  created_at: bigint
  version: number
  flagged: boolean
}

interface Evidence {
  source_url: string
  description: string
  credibility_score: number
  relevance_score: number
}

type ClaimCategory = 'Politics' | 'Health' | 'Science' | 'Technology' | 'Environment' | 'Economics' | 'Social' | 'Other'
type ClaimStatus = 'Submitted' | 'Assigned' | 'InProgress' | 'Completed' | 'Escalated' | 'Flagged'
type VerdictCategory = 'True' | 'False' | 'PartiallyTrue' | 'Misleading' | 'Unverifiable' | 'SatireParody'

class ClaimClient {
  private actor: ClaimService | null = null
  private agent: HttpAgent | null = null

  async init() {
    const host = process.env.NEXT_PUBLIC_IC_HOST || 'http://localhost:4943'
    this.agent = new HttpAgent({ host })

    // Fetch root key for local development
    if (process.env.NEXT_PUBLIC_DFX_NETWORK === 'local') {
      await this.agent.fetchRootKey()
    }

    // Use local canister ID for development
    const canisterId = process.env.NEXT_PUBLIC_CLAIM_CANISTER_ID || 'rrkah-fqaaa-aaaah-qcaiq-cai'

    // Mock IDL factory for development
    const mockIdlFactory = () => ({})
    this.actor = Actor.createActor(mockIdlFactory, {
      agent: this.agent,
      canisterId: Principal.fromText(canisterId),
    }) as any
  }

  async submitClaim(
    userId: string,
    content: string,
    source?: string,
    context?: string,
    category: ClaimCategory = 'Other',
    mediaUrls: string[] = []
  ) {
    // Mock claim submission for development
    const mockClaim: Claim = {
      id: `claim_${Date.now()}`,
      user_id: userId,
      content,
      source,
      context,
      category,
      media_urls: mediaUrls,
      status: 'Submitted',
      created_at: BigInt(Date.now() * 1000000),
      flagged: false,
      version: 1
    }
    
    return mockClaim
  }

  async getClaim(claimId: string) {
    // Mock claim retrieval for development
    const mockClaim: Claim = {
      id: claimId,
      user_id: 'user_123',
      content: 'Mock claim content for testing',
      category: 'Other',
      media_urls: [],
      status: 'Submitted',
      created_at: BigInt(Date.now() * 1000000),
      flagged: false,
      version: 1
    }
    
    return mockClaim
  }

  async getUserClaims(userId: string) {
    // Mock user claims for development
    return []
  }

  async getAssignedClaims(aletheianId: string) {
    // Mock assigned claims for development
    return []
  }

  async getAvailableClaims() {
    // Mock available claims for development
    return []
  }

  async assignClaim(claimId: string, aletheianId: string) {
    // Mock claim assignment for development
    const mockClaim: Claim = {
      id: claimId,
      user_id: 'user_123',
      content: 'Mock assigned claim',
      category: 'Other',
      media_urls: [],
      status: 'Assigned',
      created_at: BigInt(Date.now() * 1000000),
      assigned_aletheian: aletheianId,
      flagged: false,
      version: 1
    }
    
    return mockClaim
  }

  async submitVerdict(verdict: Verdict) {
    // Mock verdict submission for development
    return verdict
  }

  async flagClaim(claimId: string, flagged: boolean) {
    // Mock claim flagging for development
    const mockClaim: Claim = {
      id: claimId,
      user_id: 'user_123',
      content: 'Mock flagged claim',
      category: 'Other',
      media_urls: [],
      status: 'Flagged',
      created_at: BigInt(Date.now() * 1000000),
      flagged,
      version: 1
    }
    
    return mockClaim
  }
}

export const claimClient = new ClaimClient()
export type { Claim, Verdict, Evidence, ClaimCategory, ClaimStatus, VerdictCategory }