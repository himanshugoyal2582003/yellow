'use client'

import { useEffect, useState } from 'react'

const API = process.env.NEXT_PUBLIC_API_URL || 'http://localhost:3002'

interface MenuItem {
  code: string
  name: string
  category: string
  price: number
  prepMinutes: number
  emoji: string
}

interface SlotView {
  slotId: string
  label: string
  capacity: number
  booked: number
  isFull: boolean
  busyness: 'quiet' | 'moderate' | 'busy' | 'full'
}

interface Order {
  _id: { $oid: string } | string
  studentName: string
  slotId: string
  slotLabel: string
  items: { code: string; name: string; quantity: number; price: number }[]
  total: number
  status: string
}

interface Insights {
  historicalOrderCount: number
  peakSlots: { slot: string; orders: number }[]
  topItemsByDay: { day: string; topItems: { item: string; quantity: number }[] }[]
  cookAhead: { item: string; recommendedQty: number; reason: string }[]
  comboOfTheDay: string
  liveQueueCount: number
}

function getId(id: { $oid: string } | string): string {
  return typeof id === 'string' ? id : id.$oid
}

export default function RushHourPage() {
  const [tab, setTab] = useState<'student' | 'kitchen' | 'insights'>('student')
  const [menu, setMenu] = useState<MenuItem[]>([])
  const [slots, setSlots] = useState<SlotView[]>([])
  const [cart, setCart] = useState<Record<string, number>>({})
  const [selectedSlot, setSelectedSlot] = useState<string>('13:00')
  const [studentName, setStudentName] = useState<string>('Aarav')
  const [ticket, setTicket] = useState<Order | null>(null)
  const [slotError, setSlotError] = useState<{ message: string; suggestedSlot?: SlotView } | null>(null)
  const [kitchenData, setKitchenData] = useState<{ orders: Order[]; cookNext: { item: string; quantity: number }[] }>({ orders: [], cookNext: [] })
  const [insights, setInsights] = useState<Insights | null>(null)
  const [chatOpen, setChatOpen] = useState(false)
  const [chatInput, setChatInput] = useState('')
  const [chatLoading, setChatLoading] = useState(false)
  const [chatMessages, setChatMessages] = useState<{ role: 'user' | 'ai'; text: string }[]>([
    { role: 'ai', text: 'Hi! Ask me about quiet pickup slots, today’s combo, or cook-ahead tips.' }
  ])

  async function sendChat(preset?: string) {
    const msg = (preset || chatInput).trim()
    if (!msg) return
    setChatInput('')
    setChatMessages(prev => [...prev, { role: 'user', text: msg }])
    setChatLoading(true)
    try {
      const res = await fetch(`${API}/api/chat`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ message: msg })
      })
      const data = await res.json()
      setChatMessages(prev => [...prev, { role: 'ai', text: data.reply || data.error || 'No response.' }])
    } catch {
      setChatMessages(prev => [...prev, { role: 'ai', text: 'Backend unreachable. Connect your Render API URL.' }])
    } finally {
      setChatLoading(false)
    }
  }

  async function refreshAll() {
    const [mRes, sRes, kRes, iRes] = await Promise.all([
      fetch(`${API}/api/menu`),
      fetch(`${API}/api/slots`),
      fetch(`${API}/api/orders/kitchen`),
      fetch(`${API}/api/insights`)
    ])
    setMenu(await mRes.json())
    setSlots(await sRes.json())
    setKitchenData(await kRes.json())
    setInsights(await iRes.json())
  }

  useEffect(() => {
    refreshAll()
  }, [])

  function addToCart(code: string, delta: number) {
    setCart(prev => {
      const next = { ...prev }
      const val = (next[code] || 0) + delta
      if (val <= 0) delete next[code]
      else next[code] = val
      return next
    })
  }

  async function placeOrder(overrideSlotId?: string) {
    const slotToUse = overrideSlotId || selectedSlot
    const items = Object.entries(cart).map(([code, quantity]) => ({ code, quantity }))
    if (items.length === 0) return

    setSlotError(null)
    const res = await fetch(`${API}/api/orders`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ studentName, slotId: slotToUse, items })
    })

    const data = await res.json()
    if (res.status === 409) {
      setSlotError({ message: data.error, suggestedSlot: data.suggestedSlot })
      await refreshAll()
      return
    }
    if (res.ok) {
      setTicket(data)
      setCart({})
      await refreshAll()
    }
  }

  async function updateStatus(id: string, status: string) {
    await fetch(`${API}/api/orders/${id}/status`, {
      method: 'PATCH',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ status })
    })
    await refreshAll()
  }

  async function resetSlots() {
    await fetch(`${API}/api/slots/reset`, { method: 'POST' })
    setSlotError(null)
    await refreshAll()
  }

  const cartTotal = menu.reduce((sum, m) => sum + (cart[m.code] || 0) * m.price, 0)
  const cartCount = Object.values(cart).reduce((a, b) => a + b, 0)

  return (
    <div className="wrap">
      <header style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', flexWrap: 'wrap', gap: 16, marginBottom: 24 }}>
        <div>
          <div style={{ fontSize: 12, fontWeight: 800, color: 'var(--amber)', letterSpacing: '0.08em' }}>YELLOW · CANTEEN PRE-ORDER</div>
          <h1 style={{ margin: '4px 0', fontSize: 30 }}>Rush Hour</h1>
          <p style={{ margin: 0, color: 'var(--muted)', fontSize: 14 }}>Order in 3 taps. Pick a quiet slot. Skip the 1 pm queue.</p>
        </div>
        <div style={{ display: 'flex', gap: 8, alignItems: 'center', flexWrap: 'wrap' }}>
          <div className="card" style={{ padding: '8px 14px', display: 'flex', alignItems: 'center', gap: 8 }}>
            <span style={{ fontSize: 12, color: 'var(--muted)', fontWeight: 700 }}>LIVE QUEUE</span>
            <strong style={{ fontSize: 18, color: 'var(--amber)' }}>{insights?.liveQueueCount ?? 0}</strong>
          </div>
          <button className={`btn ${tab === 'student' ? 'btn-dark' : 'btn-ghost'}`} onClick={() => setTab('student')}>Student (3-Tap)</button>
          <button className={`btn ${tab === 'kitchen' ? 'btn-dark' : 'btn-ghost'}`} onClick={() => setTab('kitchen')}>Kitchen Screen</button>
          <button className={`btn ${tab === 'insights' ? 'btn-dark' : 'btn-ghost'}`} onClick={() => setTab('insights')}>30-Day Insights</button>
        </div>
      </header>

      {tab === 'student' && (
        <div style={{ display: 'grid', gridTemplateColumns: '1.3fr 1fr', gap: 20, alignItems: 'start' }}>
          <section className="card">
            <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: 12 }}>
              <h2 style={{ margin: 0 }}>1. Tap Your Food</h2>
              {insights && (
                <button
                  className="btn btn-amber"
                  style={{ fontSize: 12, padding: '6px 12px' }}
                  onClick={() => setCart({ samosa: 1, cold_coffee: 1 })}
                >
                  ⚡ {insights.comboOfTheDay}
                </button>
              )}
            </div>
            <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fill, minmax(200px, 1fr))', gap: 12 }}>
              {menu.map(item => {
                const qty = cart[item.code] || 0
                return (
                  <div key={item.code} style={{ border: '1px solid var(--border)', borderRadius: 12, padding: 14, background: qty > 0 ? '#fefce8' : '#fff' }}>
                    <div style={{ fontSize: 28 }}>{item.emoji}</div>
                    <div style={{ fontWeight: 700, marginTop: 4 }}>{item.name}</div>
                    <div style={{ fontSize: 13, color: 'var(--muted)', marginBottom: 10 }}>₹{item.price} · {item.prepMinutes} min</div>
                    <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
                      <button className="btn btn-ghost" style={{ padding: '4px 10px' }} onClick={() => addToCart(item.code, -1)}>-</button>
                      <strong>{qty}</strong>
                      <button className="btn btn-amber" style={{ padding: '4px 10px' }} onClick={() => addToCart(item.code, 1)}>+</button>
                    </div>
                  </div>
                )
              })}
            </div>
          </section>

          <section className="card">
            <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
              <h2 style={{ marginTop: 0 }}>2. Pick a 15-Min Slot</h2>
              <button className="btn btn-ghost" style={{ fontSize: 11, padding: '4px 8px' }} onClick={resetSlots}>Reset Slots</button>
            </div>

            <div style={{ marginBottom: 12 }}>
              <label style={{ fontSize: 12, fontWeight: 700, color: 'var(--muted)' }}>Student Name</label>
              <input
                value={studentName}
                onChange={e => setStudentName(e.target.value)}
                style={{ width: '100%', padding: '8px 10px', borderRadius: 8, border: '1px solid #d6d3d1', marginTop: 4 }}
              />
            </div>

            <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 8, marginBottom: 16 }}>
              {slots.map(s => {
                const active = selectedSlot === s.slotId
                const badgeBg = s.isFull ? '#fee2e2' : s.busyness === 'busy' ? '#ffedd5' : s.busyness === 'moderate' ? '#fef3c7' : '#d1fae5'
                const badgeFg = s.isFull ? '#b91c1c' : s.busyness === 'busy' ? '#c2410c' : s.busyness === 'moderate' ? '#b45309' : '#047857'
                return (
                  <button
                    key={s.slotId}
                    onClick={() => setSelectedSlot(s.slotId)}
                    style={{
                      textAlign: 'left',
                      padding: 10,
                      borderRadius: 10,
                      border: active ? '2px solid var(--ink)' : '1px solid var(--border)',
                      background: s.isFull ? '#fff1f2' : active ? '#fef3c7' : '#fff',
                      cursor: 'pointer'
                    }}
                  >
                    <div style={{ fontWeight: 700, fontSize: 13 }}>{s.label}</div>
                    <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginTop: 4 }}>
                      <span style={{ fontSize: 11, color: 'var(--muted)' }}>{s.booked}/{s.capacity}</span>
                      <span className="badge" style={{ background: badgeBg, color: badgeFg }}>{s.busyness}</span>
                    </div>
                  </button>
                )
              })}
            </div>

            {slotError && (
              <div style={{ background: '#fee2e2', border: '1px solid #fca5a5', borderRadius: 12, padding: 12, marginBottom: 14 }}>
                <strong style={{ color: '#b91c1c' }}>{slotError.message}</strong>
                {slotError.suggestedSlot && (
                  <div style={{ marginTop: 8 }}>
                    <button
                      className="btn btn-dark"
                      style={{ fontSize: 12, padding: '6px 12px' }}
                      onClick={() => {
                        setSelectedSlot(slotError.suggestedSlot!.slotId)
                        placeOrder(slotError.suggestedSlot!.slotId)
                      }}
                    >
                      Book Next Available: {slotError.suggestedSlot.label}
                    </button>
                  </div>
                )}
              </div>
            )}

            <button
              className="btn btn-amber"
              style={{ width: '100%', padding: 14, fontSize: 16 }}
              disabled={cartCount === 0}
              onClick={() => placeOrder()}
            >
              3. Place Order ({cartCount} items · ₹{cartTotal})
            </button>

            {ticket && (
              <div style={{ marginTop: 16, background: '#ecfdf5', border: '1px solid #6ee7b7', borderRadius: 12, padding: 14 }}>
                <div style={{ fontSize: 12, fontWeight: 800, color: '#047857' }}>PICKUP TICKET CONFIRMED</div>
                <div style={{ fontWeight: 700, fontSize: 18, margin: '4px 0' }}>{ticket.slotLabel}</div>
                <div style={{ fontSize: 13 }}>{ticket.studentName} · ₹{ticket.total}</div>
              </div>
            )}
          </section>
        </div>
      )}

      {tab === 'kitchen' && (
        <div style={{ display: 'grid', gridTemplateColumns: '320px 1fr', gap: 20, alignItems: 'start' }}>
          <section className="card">
            <h2 style={{ marginTop: 0 }}>Cook Next</h2>
            {kitchenData.cookNext.length === 0 ? (
              <p style={{ color: 'var(--muted)', fontSize: 14 }}>No active items in queue.</p>
            ) : (
              kitchenData.cookNext.map(c => (
                <div key={c.item} style={{ display: 'flex', justifyContent: 'space-between', padding: '8px 0', borderBottom: '1px solid #f5f5f4' }}>
                  <span>{c.item}</span>
                  <strong>× {c.quantity}</strong>
                </div>
              ))
            )}
            {insights && (
              <div style={{ marginTop: 20 }}>
                <h3 style={{ fontSize: 14 }}>Cook-Ahead Suggestions</h3>
                {insights.cookAhead.map(ca => (
                  <div key={ca.item} style={{ background: '#fffbeb', padding: 10, borderRadius: 10, marginBottom: 8, fontSize: 13 }}>
                    <strong>{ca.item}: prep {ca.recommendedQty}</strong>
                    <div style={{ fontSize: 11, color: 'var(--muted)' }}>{ca.reason}</div>
                  </div>
                ))}
              </div>
            )}
          </section>

          <section className="card">
            <h2 style={{ marginTop: 0 }}>Active Kitchen Orders</h2>
            <div style={{ display: 'grid', gap: 10 }}>
              {kitchenData.orders.map(o => {
                const oid = getId(o._id)
                return (
                  <div key={oid} style={{ border: '1px solid var(--border)', borderRadius: 12, padding: 14, display: 'flex', justifyContent: 'space-between', alignItems: 'center', flexWrap: 'wrap', gap: 10 }}>
                    <div>
                      <span className="badge" style={{ background: '#fef3c7', color: '#b45309', marginRight: 8 }}>{o.slotLabel}</span>
                      <strong>{o.studentName}</strong>
                      <div style={{ fontSize: 13, marginTop: 4 }}>
                        {o.items.map(it => `${it.quantity}× ${it.name}`).join(', ')}
                      </div>
                    </div>
                    <div style={{ display: 'flex', gap: 6, alignItems: 'center' }}>
                      <span className="badge" style={{ background: '#f5f5f4' }}>{o.status}</span>
                      {o.status === 'queued' && <button className="btn btn-amber" style={{ padding: '6px 10px', fontSize: 12 }} onClick={() => updateStatus(oid, 'preparing')}>Start</button>}
                      {o.status === 'preparing' && <button className="btn btn-green" style={{ padding: '6px 10px', fontSize: 12 }} onClick={() => updateStatus(oid, 'ready')}>Ready</button>}
                      {o.status === 'ready' && <button className="btn btn-dark" style={{ padding: '6px 10px', fontSize: 12 }} onClick={() => updateStatus(oid, 'picked_up')}>Picked Up</button>}
                    </div>
                  </div>
                )
              })}
            </div>
          </section>
        </div>
      )}

      {tab === 'insights' && insights && (
        <div style={{ display: 'grid', gridTemplateColumns: '1fr 1.5fr', gap: 20 }}>
          <section className="card">
            <h2 style={{ marginTop: 0 }}>Peak 15-Min Slots ({insights.historicalOrderCount} orders)</h2>
            {insights.peakSlots.map(ps => (
              <div key={ps.slot} style={{ display: 'flex', justifyContent: 'space-between', padding: '9px 12px', background: '#fffbeb', borderRadius: 10, marginBottom: 8 }}>
                <strong>{ps.slot}</strong>
                <span>{ps.orders} orders</span>
              </div>
            ))}
          </section>
          <section className="card">
            <h2 style={{ marginTop: 0 }}>Top 5 Items by Day of Week</h2>
            <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fill, minmax(220px, 1fr))', gap: 12 }}>
              {insights.topItemsByDay.map(d => (
                <div key={d.day} style={{ border: '1px solid var(--border)', borderRadius: 12, padding: 12 }}>
                  <div style={{ fontWeight: 800, marginBottom: 6 }}>{d.day}</div>
                  {d.topItems.map((it, idx) => (
                    <div key={it.item} style={{ fontSize: 12, display: 'flex', justifyContent: 'space-between', marginBottom: 3 }}>
                      <span>{idx + 1}. {it.item}</span>
                      <strong>{it.quantity}</strong>
                    </div>
                  ))}
                </div>
              ))}
            </div>
          </section>
        </div>
      )}

      <button
        onClick={() => setChatOpen(!chatOpen)}
        style={{
          position: 'fixed', right: 22, bottom: 22, zIndex: 50, border: 'none', borderRadius: 999,
          padding: '12px 18px', background: 'var(--amber-bright)', color: '#1c1917', fontWeight: 800,
          cursor: 'pointer', boxShadow: '0 8px 24px rgba(217,119,6,0.35)'
        }}
      >
        {chatOpen ? '✕ Close' : '✨ Ask Gemini'}
      </button>
      {chatOpen && (
        <div className="card" style={{ position: 'fixed', right: 22, bottom: 76, width: 340, maxWidth: 'calc(100vw - 44px)', zIndex: 50, display: 'flex', flexDirection: 'column', gap: 10 }}>
          <strong style={{ fontSize: 14, borderBottom: '1px solid var(--border)', paddingBottom: 8 }}>✨ Gemini Rush Hour Assistant</strong>
          <div style={{ maxHeight: 240, overflowY: 'auto', display: 'flex', flexDirection: 'column', gap: 8 }}>
            {chatMessages.map((m, i) => (
              <div key={i} style={{
                padding: '8px 11px', borderRadius: 10, fontSize: 13, whiteSpace: 'pre-wrap',
                alignSelf: m.role === 'user' ? 'flex-end' : 'flex-start',
                background: m.role === 'user' ? 'var(--amber-bright)' : '#f5f5f4'
              }}>{m.text}</div>
            ))}
            {chatLoading && <div style={{ padding: '8px 11px', borderRadius: 10, fontSize: 13, background: '#f5f5f4', alignSelf: 'flex-start' }}>Thinking...</div>}
          </div>
          <div style={{ display: 'flex', gap: 6 }}>
            <button type="button" className="btn btn-ghost" style={{ fontSize: 11, padding: '4px 8px' }} onClick={() => sendChat('Which lunch slot is quietest?')}>Quietest slot?</button>
            <button type="button" className="btn btn-ghost" style={{ fontSize: 11, padding: '4px 8px' }} onClick={() => sendChat('What should the kitchen cook ahead?')}>Cook ahead?</button>
          </div>
          <form onSubmit={e => { e.preventDefault(); sendChat(); }} style={{ display: 'flex', gap: 6 }}>
            <input value={chatInput} onChange={e => setChatInput(e.target.value)} placeholder="Ask Gemini..." style={{ flex: 1, padding: '8px 10px', border: '1px solid #d6d3d1', borderRadius: 9, fontSize: 13 }} />
            <button className="btn btn-dark" type="submit" disabled={chatLoading}>Send</button>
          </form>
        </div>
      )}
    </div>
  )
}
