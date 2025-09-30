import { Actor, HttpAgent } from '@dfinity/agent'
import { Principal } from '@dfinity/principal'
import { _SERVICE as AuthService } from '../../../shared/generated/auth/auth.did.js'

export type UserRole = 'User' | 'Aletheian' | 'Admin'

interface User {
  id: string
  email: string
  role: UserRole
  created_at: bigint
  is_active: boolean
}

class AuthClient {
  private actor: AuthService | null = null
  private agent: HttpAgent | null = null

  async init() {
    const host = process.env.NEXT_PUBLIC_IC_HOST || 'http://localhost:4943'
    this.agent = new HttpAgent({ host })

    // Fetch root key for local development
    if (process.env.NEXT_PUBLIC_DFX_NETWORK === 'local') {
      await this.agent.fetchRootKey()
    }

    // Use local canister ID for development
    const canisterId = process.env.NEXT_PUBLIC_AUTH_CANISTER_ID || 'rdmx6-jaaaa-aaaah-qcaiq-cai'

    // Mock IDL factory for development
    const mockIdlFactory = () => ({})
    this.actor = Actor.createActor(mockIdlFactory, {
      agent: this.agent,
      canisterId: Principal.fromText(canisterId),
    }) as any
  }

  async register(email: string, password: string, role: UserRole = 'User') {
    // Mock registration for development
    const mockUser: User = {
      id: `user_${email.replace('@', '_').replace('.', '_')}`,
      email,
      role,
      created_at: BigInt(Date.now() * 1000000),
      is_active: true
    }
    
    return mockUser
  }

  async login(email: string, password: string) {
    // Mock login for development
    const sessionToken = `session_${email}_${Date.now()}`
    localStorage.setItem('aletheia_session', sessionToken)
    return sessionToken
    
  }

  async logout() {
    const sessionToken = localStorage.getItem('aletheia_session')
    if (!sessionToken) return

    localStorage.removeItem('aletheia_session')
  }

  async getCurrentUser() {
    const sessionToken = localStorage.getItem('aletheia_session')
    if (!sessionToken) return null

    // Mock user data from session token
    const parts = sessionToken.split('_')
    const email = parts.length > 1 ? parts[1] : 'test@example.com'
    const role = email.includes('aletheian') ? 'Aletheian' : 'User'
    const mockUser: User = {
      id: `user_${email.replace('@', '_').replace('.', '_')}`,
      email,
      role,
      created_at: BigInt(Date.now() * 1000000),
      is_active: true
    }
    
    return mockUser
  }

  async validateSession() {
    const sessionToken = localStorage.getItem('aletheia_session')
    if (!sessionToken) return false

    return true
  }

  getSessionToken() {
    return localStorage.getItem('aletheia_session')
  }
}

export const authClient = new AuthClient()
export type { User }