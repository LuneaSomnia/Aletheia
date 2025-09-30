export function formatDate(timestamp: bigint | number): string {
  const date = new Date(Number(timestamp) / 1000000) // Convert nanoseconds to milliseconds
  return date.toLocaleDateString('en-US', {
    year: 'numeric',
    month: 'short',
    day: 'numeric',
    hour: '2-digit',
    minute: '2-digit'
  })
}

export function formatRelativeTime(timestamp: bigint | number): string {
  const now = Date.now()
  const date = new Date(Number(timestamp) / 1000000)
  const diffMs = now - date.getTime()
  
  const diffMinutes = Math.floor(diffMs / (1000 * 60))
  const diffHours = Math.floor(diffMs / (1000 * 60 * 60))
  const diffDays = Math.floor(diffMs / (1000 * 60 * 60 * 24))
  
  if (diffMinutes < 1) return 'Just now'
  if (diffMinutes < 60) return `${diffMinutes}m ago`
  if (diffHours < 24) return `${diffHours}h ago`
  if (diffDays < 7) return `${diffDays}d ago`
  
  return formatDate(timestamp)
}

export function formatCurrency(amount: number): string {
  return new Intl.NumberFormat('en-US', {
    style: 'currency',
    currency: 'USD'
  }).format(amount)
}

export function formatPercentage(value: number, decimals: number = 1): string {
  return `${(value * 100).toFixed(decimals)}%`
}

export function formatNumber(value: number): string {
  return new Intl.NumberFormat('en-US').format(value)
}

export function truncateText(text: string, maxLength: number): string {
  if (text.length <= maxLength) return text
  return text.substring(0, maxLength) + '...'
}

export function formatConfidenceScore(score: number): string {
  return `${Math.round(score * 100)}%`
}

export function formatReputationScore(score: number): string {
  return score.toFixed(1)
}

export function formatXP(xp: number): string {
  if (xp >= 1000000) return `${(xp / 1000000).toFixed(1)}M XP`
  if (xp >= 1000) return `${(xp / 1000).toFixed(1)}K XP`
  return `${xp} XP`
}

export function calculateLevel(xp: number): number {
  const thresholds = [0, 500, 1200, 2000, 3000, 4500, 6500, 9000, 12000, 16000]
  
  for (let i = thresholds.length - 1; i >= 0; i--) {
    if (xp >= thresholds[i]) {
      return i + 1
    }
  }
  
  return 1
}

export function getXPForNextLevel(currentXP: number): number {
  const thresholds = [0, 500, 1200, 2000, 3000, 4500, 6500, 9000, 12000, 16000]
  const currentLevel = calculateLevel(currentXP)
  
  if (currentLevel >= thresholds.length) {
    return 0 // Max level reached
  }
  
  return thresholds[currentLevel] - currentXP
}

export function formatClaimCategory(category: string): string {
  switch (category) {
    case 'Politics': return 'Politics'
    case 'Health': return 'Health & Medicine'
    case 'Science': return 'Science & Research'
    case 'Technology': return 'Technology'
    case 'Environment': return 'Environment & Climate'
    case 'Economics': return 'Economics & Finance'
    case 'Social': return 'Social Issues'
    case 'Other': return 'Other'
    default: return category
  }
}

export function formatVerdictCategory(category: string): string {
  switch (category) {
    case 'True': return 'True'
    case 'False': return 'False'
    case 'PartiallyTrue': return 'Partially True'
    case 'Misleading': return 'Misleading'
    case 'Unverifiable': return 'Unverifiable'
    case 'SatireParody': return 'Satire/Parody'
    default: return category
  }
}

export function formatAletheianRank(rank: string): string {
  switch (rank) {
    case 'Novice': return 'Novice'
    case 'Apprentice': return 'Apprentice'
    case 'Journeyman': return 'Journeyman'
    case 'Expert': return 'Expert'
    case 'Master': return 'Master'
    default: return rank
  }
}