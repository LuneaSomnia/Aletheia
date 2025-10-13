'use client'

import { useEffect, useMemo, useState } from 'react'
import { Clock } from 'lucide-react'

interface TimerBadgeProps {
  // nanoseconds since epoch (BigInt or number), defaults to Date.now if not provided
  startedAtNs?: bigint | number
  // total duration in seconds (default 10 minutes = 600s)
  totalSeconds?: number
  // optional pause flag (e.g., during escalations)
  paused?: boolean
  className?: string
}

function formatHMS(totalSeconds: number) {
  const s = Math.max(0, Math.floor(totalSeconds))
  const m = Math.floor(s / 60)
  const sec = s % 60
  const mm = m.toString().padStart(2, '0')
  const ss = sec.toString().padStart(2, '0')
  return `${mm}:${ss}`
}

export default function TimerBadge({ startedAtNs, totalSeconds = 600, paused = false, className = '' }: TimerBadgeProps) {
  const startMs = useMemo(() => {
    if (!startedAtNs) return Date.now()
    const n = typeof startedAtNs === 'bigint' ? Number(startedAtNs) : startedAtNs
    // backend stores ns; convert to ms
    return Math.floor(n / 1_000_000)
  }, [startedAtNs])

  const [now, setNow] = useState<number>(Date.now())

  useEffect(() => {
    if (paused) return
    const id = setInterval(() => setNow(Date.now()), 1000)
    return () => clearInterval(id)
  }, [paused])

  const elapsedSec = Math.max(0, Math.floor((now - startMs) / 1000))
  const remaining = Math.max(0, totalSeconds - (paused ? 0 : elapsedSec))

  const isOverdue = remaining === 0
  const urgencyClass = isOverdue
    ? 'bg-red-100 text-red-800 border-red-200'
    : remaining <= 120
      ? 'bg-yellow-100 text-yellow-800 border-yellow-200'
      : 'bg-green-100 text-green-800 border-green-200'

  return (
    <div className={`inline-flex items-center px-3 py-1 border rounded-full text-sm ${urgencyClass} ${className}`}>
      <Clock className="h-4 w-4 mr-1.5" />
      {paused ? (
        <span>Paused</span>
      ) : (
        <span>{isOverdue ? '00:00' : formatHMS(remaining)}</span>
      )}
    </div>
  )
}


