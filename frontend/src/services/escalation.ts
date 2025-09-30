import { Actor, HttpAgent } from '@dfinity/agent'
import { Principal } from '@dfinity/principal'

// TODO: Import generated types from candid
interface Escalation {
  id: string
  claim_id: string
  escalated_by: string
  reason: EscalationReason
  description: string
  status: EscalationStatus
  created_at: bigint
  resolved_at?: bigint
  resolution?: string
}

type EscalationReason = 'DisagreeWithVerdict' | 'InappropriateContent' | 'BiasedAnalysis' | 'InsufficientEvidence' | 'TechnicalIssue' | 'Other'
type EscalationStatus = 'Open' | 'UnderReview' | 'Resolved' | 'Dismissed'

interface EscalationService {
  create_escalation: (claim_id: string, escalated_by: string, reason: any, description: string) => Promise<{ Ok: Escalation } | { Err: any }>
  get_escalation: (escalation_id: string) => Promise<{ Ok: Escalation } | { Err: any }>
  update_escalation_status: (escalation_id: string, status: any, resolution?: string) => Promise<{ Ok: Escalation } | { Err: any }>
  get_claim_escalations: (claim_id: string) => Promise<Escalation[]>
  get_user_escalations: (user_id: string) => Promise<Escalation[]>
  get_open_escalations: () => Promise<Escalation[]>
  get_escalations_under_review: () => Promise<Escalation[]>
}

class EscalationClient {
  private actor: EscalationService | null = null
  private agent: HttpAgent | null = null

  async init() {
    const host = process.env.NEXT_PUBLIC_IC_HOST || 'http://localhost:4943'
    this.agent = new HttpAgent({ host })

    // Fetch root key for local development
    if (process.env.NEXT_PUBLIC_DFX_NETWORK === 'local') {
      await this.agent.fetchRootKey()
    }

    const canisterId = process.env.NEXT_PUBLIC_ESCALATION_CANISTER_ID
    if (!canisterId) {
      throw new Error('Escalation canister ID not configured')
    }

    // TODO: Replace with generated IDL
    this.actor = Actor.createActor({} as any, {
      agent: this.agent,
      canisterId: Principal.fromText(canisterId),
    }) as EscalationService
  }

  async createEscalation(
    claimId: string,
    escalatedBy: string,
    reason: EscalationReason,
    description: string
  ) {
    // Mock escalation creation for development
    const mockEscalation: Escalation = {
      id: `escalation_${Date.now()}`,
      claim_id: claimId,
      escalated_by: escalatedBy,
      reason,
      description,
      status: 'Open',
      created_at: BigInt(Date.now() * 1000000)
    }
    
    return mockEscalation
  }

  async getEscalation(escalationId: string) {
    // Mock escalation retrieval for development
    const mockEscalation: Escalation = {
      id: escalationId,
      claim_id: 'claim_123',
      escalated_by: 'user_456',
      reason: 'DisagreeWithVerdict',
      description: 'Mock escalation description',
      status: 'Open',
      created_at: BigInt(Date.now() * 1000000)
    }
    
    return mockEscalation
  }

  async updateEscalationStatus(
    escalationId: string,
    status: EscalationStatus,
    resolution?: string
  ) {
    // Mock escalation status update for development
    const mockEscalation: Escalation = {
      id: escalationId,
      claim_id: 'claim_123',
      escalated_by: 'user_456',
      reason: 'DisagreeWithVerdict',
      description: 'Mock escalation description',
      status,
      created_at: BigInt(Date.now() * 1000000),
      resolved_at: status === 'Resolved' ? BigInt(Date.now() * 1000000) : undefined,
      resolution
    }
    
    return mockEscalation
  }

  async getClaimEscalations(claimId: string) {
    // Mock claim escalations for development
    return []
  }

  async getUserEscalations(userId: string) {
    // Mock user escalations for development
    return []
  }

  async getOpenEscalations() {
    // Mock open escalations for development
    return []
  }

  async getEscalationsUnderReview() {
    // Mock escalations under review for development
    return []
  }
}

export const escalationClient = new EscalationClient()
export type { Escalation, EscalationReason, EscalationStatus }