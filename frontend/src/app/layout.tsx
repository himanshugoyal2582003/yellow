import type { Metadata } from 'next'
import './globals.css'

export const metadata: Metadata = {
  title: 'YELLOW · Rush Hour Canteen',
  description: 'Kill the canteen queue with 3-tap pre-ordering and smart pickup slots'
}

export default function RootLayout({ children }: { children: React.ReactNode }) {
  return (
    <html lang="en">
      <body>{children}</body>
    </html>
  )
}
