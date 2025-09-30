import type { Metadata } from 'next'
import { Inter } from 'next/font/google'
import { ReactNode } from 'react'
import './globals.css'
import NotificationBanner from '@/components/NotificationBanner'

const inter = Inter({ subsets: ['latin'] })

export const metadata: Metadata = {
  title: 'Aletheia - Truth Through Verification',
  description: 'A decentralized fact-checking platform powered by expert Aletheians',
  keywords: 'fact-checking, verification, truth, misinformation, blockchain, ICP',
  authors: [{ name: 'Aletheia Team' }],
  openGraph: {
    title: 'Aletheia - Truth Through Verification',
    description: 'A decentralized fact-checking platform powered by expert Aletheians',
    type: 'website',
  },
}

export default function RootLayout({
  children,
}: {
  children: React.ReactNode
}) {
  return (
    <html lang="en">
      <body className={`${inter.className} antialiased`}>
        <div id="root" className="relative">
          {children}
          <NotificationBanner />
        </div>
      </body>
    </html>
  )
}