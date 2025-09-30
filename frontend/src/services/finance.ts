import { Actor, HttpAgent } from '@dfinity/agent'
import { Principal } from '@dfinity/principal'

// TODO: Import generated types from candid
interface PaymentRecord {
  id: string
  aletheian_id: string
  amount: number
  commission: number
  net_amount: number
  stripe_payment_intent_id: string
  status: PaymentStatus
  created_at: bigint
}

type PaymentStatus = 'Pending' | 'Completed' | 'Failed' | 'Refunded'

interface FinanceService {
  create_payment_record: (aletheian_id: string, amount: number, stripe_payment_intent_id: string) => Promise<{ Ok: PaymentRecord } | { Err: any }>
  update_payment_status: (payment_id: string, status: any) => Promise<{ Ok: PaymentRecord } | { Err: any }>
  get_payment_record: (payment_id: string) => Promise<{ Ok: PaymentRecord } | { Err: any }>
  get_aletheian_payments: (aletheian_id: string) => Promise<PaymentRecord[]>
  get_aletheian_earnings: (aletheian_id: string) => Promise<number>
  calculate_commission: (amount: number) => Promise<number>
}

class FinanceClient {
  private actor: FinanceService | null = null
  private agent: HttpAgent | null = null

  async init() {
    const host = process.env.NEXT_PUBLIC_IC_HOST || 'http://localhost:4943'
    this.agent = new HttpAgent({ host })

    // Fetch root key for local development
    if (process.env.NEXT_PUBLIC_DFX_NETWORK === 'local') {
      await this.agent.fetchRootKey()
    }

    const canisterId = process.env.NEXT_PUBLIC_FINANCE_CANISTER_ID
    if (!canisterId) {
      throw new Error('Finance canister ID not configured')
    }

    // TODO: Replace with generated IDL
    this.actor = Actor.createActor({} as any, {
      agent: this.agent,
      canisterId: Principal.fromText(canisterId),
    }) as FinanceService
  }

  async createPaymentRecord(
    aletheianId: string,
    amount: number,
    stripePaymentIntentId: string
  ) {
    if (!this.actor) await this.init()
    
    const result = await this.actor!.create_payment_record(
      aletheianId,
      amount,
      stripePaymentIntentId
    )
    
    if ('Err' in result) {
      throw new Error(result.Err.message)
    }
    
    return result.Ok
  }

  async updatePaymentStatus(paymentId: string, status: PaymentStatus) {
    if (!this.actor) await this.init()
    
    const result = await this.actor!.update_payment_status(
      paymentId,
      { [status]: null }
    )
    
    if ('Err' in result) {
      throw new Error(result.Err.message)
    }
    
    return result.Ok
  }

  async getPaymentRecord(paymentId: string) {
    if (!this.actor) await this.init()
    
    const result = await this.actor!.get_payment_record(paymentId)
    
    if ('Err' in result) {
      throw new Error(result.Err.message)
    }
    
    return result.Ok
  }

  async getAletheianPayments(aletheianId: string) {
    if (!this.actor) await this.init()
    
    return await this.actor!.get_aletheian_payments(aletheianId)
  }

  async getAletheianEarnings(aletheianId: string) {
    if (!this.actor) await this.init()
    
    return await this.actor!.get_aletheian_earnings(aletheianId)
  }

  async calculateCommission(amount: number) {
    if (!this.actor) await this.init()
    
    return await this.actor!.calculate_commission(amount)
  }

  // Stripe integration methods
  async createPaymentIntent(amount: number, aletheianId: string) {
    // This would typically call a backend endpoint that creates a Stripe payment intent
    const response = await fetch('/api/create-payment-intent', {
      method: 'POST',
      headers: {
        'Content-Type': 'application/json',
      },
      body: JSON.stringify({
        amount: Math.round(amount * 100), // Convert to cents
        aletheian_id: aletheianId,
      }),
    })

    if (!response.ok) {
      throw new Error('Failed to create payment intent')
    }

    return await response.json()
  }

  async confirmPayment(paymentIntentId: string) {
    // This would typically call a backend endpoint to confirm the payment
    const response = await fetch('/api/confirm-payment', {
      method: 'POST',
      headers: {
        'Content-Type': 'application/json',
      },
      body: JSON.stringify({
        payment_intent_id: paymentIntentId,
      }),
    })

    if (!response.ok) {
      throw new Error('Failed to confirm payment')
    }

    return await response.json()
  }
}

export const financeClient = new FinanceClient()
export type { PaymentRecord, PaymentStatus }