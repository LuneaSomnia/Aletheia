export const CLAIM_CATEGORIES = [
  'Politics',
  'Health', 
  'Science',
  'Technology',
  'Environment',
  'Economics',
  'Social',
  'Other'
] as const

export const VERDICT_CATEGORIES = [
  'True',
  'False',
  'PartiallyTrue', 
  'Misleading',
  'Unverifiable',
  'SatireParody'
] as const

export const CLAIM_STATUSES = [
  'Submitted',
  'Assigned',
  'InProgress',
  'Completed',
  'Escalated',
  'Flagged'
] as const

export const ALETHEIAN_RANKS = [
  'Novice',
  'Apprentice',
  'Journeyman',
  'Expert',
  'Master'
] as const

export const ESCALATION_REASONS = [
  'DisagreeWithVerdict',
  'InappropriateContent',
  'BiasedAnalysis',
  'InsufficientEvidence',
  'TechnicalIssue',
  'Other'
] as const

export const PAYMENT_STATUSES = [
  'Pending',
  'Completed',
  'Failed',
  'Refunded'
] as const

export const COMMISSION_RATE = 0.10 // 10%

export const XP_REWARDS = {
  COMPLETE_SCENARIO: 100,
  PERFECT_SCORE: 50,
  DAILY_STREAK: 25,
  MILESTONE: 200
} as const

export const LEVEL_THRESHOLDS = [
  0,     // Level 1
  500,   // Level 2
  1200,  // Level 3
  2000,  // Level 4
  3000,  // Level 5
  4500,  // Level 6
  6500,  // Level 7
  9000,  // Level 8
  12000, // Level 9
  16000  // Level 10
] as const

export const REPUTATION_THRESHOLDS = {
  NOVICE: 0,
  APPRENTICE: 50,
  JOURNEYMAN: 200,
  EXPERT: 500,
  MASTER: 1000
} as const

export const VERDICT_COLORS = {
  True: 'text-green-600 bg-green-50 border-green-200',
  False: 'text-red-600 bg-red-50 border-red-200',
  PartiallyTrue: 'text-yellow-600 bg-yellow-50 border-yellow-200',
  Misleading: 'text-orange-600 bg-orange-50 border-orange-200',
  Unverifiable: 'text-gray-600 bg-gray-50 border-gray-200',
  SatireParody: 'text-purple-600 bg-purple-50 border-purple-200'
} as const

export const STATUS_COLORS = {
  Submitted: 'text-blue-600 bg-blue-50 border-blue-200',
  Assigned: 'text-indigo-600 bg-indigo-50 border-indigo-200',
  InProgress: 'text-yellow-600 bg-yellow-50 border-yellow-200',
  Completed: 'text-green-600 bg-green-50 border-green-200',
  Escalated: 'text-red-600 bg-red-50 border-red-200',
  Flagged: 'text-red-600 bg-red-50 border-red-200'
} as const