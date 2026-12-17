// Local year tally, day streak and crowns. PRIVACY: this file only ever sees counts, durations,
// whitelisted model labels and dates. It stays on this computer ($.store); only a crown id and a
// streak number (both re-validated by the helper) ever reach Discord.

export type CrownId =
  | 'first_crown'
  | 'streak_3'
  | 'streak_7'
  | 'streak_30'
  | 'marathon'
  | 'agent_commander'
  | 'night_owl'
  | 'thousand_prompts'

// Display names, in unlock-priority order (later = rarer, shown first on the card).
export const CROWNS: { id: CrownId; name: string; how: string }[] = [
  { id: 'first_crown', name: 'First Crown', how: 'your first session with crowned' },
  { id: 'night_owl', name: 'Night Owl', how: 'a prompt between 00:00 and 05:00' },
  { id: 'streak_3', name: '3-Day Streak', how: 'Claude Code 3 days in a row' },
  { id: 'agent_commander', name: 'Agent Commander', how: '10 subagents in one session' },
  { id: 'marathon', name: 'Marathon', how: 'a session of 4 hours or more' },
  { id: 'streak_7', name: '7-Day Streak', how: 'Claude Code 7 days in a row' },
  { id: 'thousand_prompts', name: 'Thousand Prompts', how: '1,000 prompts in one year' },
  { id: 'streak_30', name: '30-Day Streak', how: 'Claude Code 30 days in a row' },
]
const CROWN_IDS = new Set<string>(CROWNS.map(c => c.id))

export type Year = {
  sessions: number
  prompts: number
  tools: number
  agents: number
  activeMinutes: number
  nightTurns: number
  longestSessionMin: number
  maxSessionAgents: number
  models: Record<string, number> // whitelisted labels ("Opus 5.5") -> prompts
  weekdays: number[] // prompts per weekday, 0 = Sunday
}
export type Tally = { v: 1; years: Record<string, Year>; days: string[]; crowns: CrownId[] }

// What one session added since the last flush. Counts are added, the two "max" fields are maxed.
export type Delta = Omit<Year, 'weekdays'> & { weekdays: number[]; days: string[] }

const MAX_DAYS = 400 // enough for a 365-day streak and the year's active days
const MAX_N = 10_000_000

export const emptyYear = (): Year => ({
  sessions: 0, prompts: 0, tools: 0, agents: 0, activeMinutes: 0, nightTurns: 0,
  longestSessionMin: 0, maxSessionAgents: 0, models: {}, weekdays: [0, 0, 0, 0, 0, 0, 0],
})
export const emptyDelta = (): Delta => ({ ...emptyYear(), days: [] })
export const emptyTally = (): Tally => ({ v: 1, years: {}, days: [], crowns: [] })

const num = (v: unknown) => (typeof v === 'number' && Number.isFinite(v) && v >= 0 ? Math.min(Math.floor(v), MAX_N) : 0)
const isDay = (d: unknown): d is string => typeof d === 'string' && /^\d{4}-\d{2}-\d{2}$/.test(d)
const MODEL_LABEL = /^(Opus|Sonnet|Haiku|Fable|Mythos) \d{1,2}(\.\d{1,2})?$/

// Reads whatever $.store gave back into a clean Tally; anything unexpected is dropped.
export function cleanTally(raw: unknown): Tally {
  const t = emptyTally()
  if (!raw || typeof raw !== 'object') return t
  const r = raw as Record<string, any>
  if (Array.isArray(r.days)) t.days = [...new Set(r.days.filter(isDay))].sort().slice(-MAX_DAYS)
  if (Array.isArray(r.crowns)) t.crowns = [...new Set(r.crowns.filter((c: unknown) => typeof c === 'string' && CROWN_IDS.has(c)))] as CrownId[]
  if (r.years && typeof r.years === 'object') {
    for (const [k, y] of Object.entries(r.years as Record<string, any>)) {
      if (!/^\d{4}$/.test(k) || !y || typeof y !== 'object') continue
      const out = emptyYear()
      for (const f of ['sessions', 'prompts', 'tools', 'agents', 'activeMinutes', 'nightTurns', 'longestSessionMin', 'maxSessionAgents'] as const) out[f] = num(y[f])
      if (y.models && typeof y.models === 'object') {
        for (const [m, n] of Object.entries(y.models)) if (MODEL_LABEL.test(m)) out.models[m] = num(n)
      }
      if (Array.isArray(y.weekdays)) out.weekdays = out.weekdays.map((_, i) => num(y.weekdays[i]))
      t.years[k] = out
    }
  }
  return t
}

// Adds a session's delta to the stored tally for `year`. Pure: returns a new Tally.
export function applyDelta(stored: Tally, d: Delta, year: number): Tally {
  const t = cleanTally(stored)
  const y = t.years[String(year)] ?? emptyYear()
  for (const f of ['sessions', 'prompts', 'tools', 'agents', 'activeMinutes', 'nightTurns'] as const) y[f] = Math.min(y[f] + num(d[f]), MAX_N)
  y.longestSessionMin = Math.max(y.longestSessionMin, num(d.longestSessionMin))
  y.maxSessionAgents = Math.max(y.maxSessionAgents, num(d.maxSessionAgents))
  for (const [m, n] of Object.entries(d.models)) if (MODEL_LABEL.test(m)) y.models[m] = Math.min((y.models[m] ?? 0) + num(n), MAX_N)
  y.weekdays = y.weekdays.map((v, i) => Math.min(v + num(d.weekdays[i]), MAX_N))
  t.years[String(year)] = y
  t.days = [...new Set([...t.days, ...d.days.filter(isDay)])].sort().slice(-MAX_DAYS)
  return t
}

// Adds delta `b` into delta `a` (used to put a delta back when saving failed).
export function mergeDelta(a: Delta, b: Delta): Delta {
  const out = { ...a, models: { ...a.models }, weekdays: [...a.weekdays], days: [...a.days, ...b.days] }
  for (const f of ['sessions', 'prompts', 'tools', 'agents', 'activeMinutes', 'nightTurns'] as const) out[f] += b[f]
  out.longestSessionMin = Math.max(a.longestSessionMin, b.longestSessionMin)
  out.maxSessionAgents = Math.max(a.maxSessionAgents, b.maxSessionAgents)
  for (const [m, n] of Object.entries(b.models)) out.models[m] = (out.models[m] ?? 0) + n
  out.weekdays = out.weekdays.map((v, i) => v + (b.weekdays[i] ?? 0))
  return out
}

// Local calendar date of a timestamp, "YYYY-MM-DD".
export function dayKey(ms: number): string {
  const d = new Date(ms)
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`
}

function prevDay(day: string): string {
  const [y, m, d] = day.split('-').map(Number) as [number, number, number]
  return dayKey(new Date(y, m - 1, d - 1, 12).getTime())
}

// Consecutive days up to today (or up to yesterday, so a streak survives until you skip a whole day).
export function streak(days: string[], today: string): number {
  const set = new Set(days)
  let cur = set.has(today) ? today : prevDay(today)
  let n = 0
  while (set.has(cur) && n < 999) {
    n++
    cur = prevDay(cur)
  }
  return n
}

// Every crown the tally qualifies for (already unlocked ones included).
export function earned(t: Tally, year: number, currentStreak: number): CrownId[] {
  const y = t.years[String(year)] ?? emptyYear()
  const all = Object.values(t.years)
  const out = new Set<CrownId>(t.crowns)
  if (all.some(v => v.sessions > 0)) out.add('first_crown')
  if (all.some(v => v.nightTurns > 0)) out.add('night_owl')
  if (currentStreak >= 3) out.add('streak_3')
  if (currentStreak >= 7) out.add('streak_7')
  if (currentStreak >= 30) out.add('streak_30')
  if (all.some(v => v.maxSessionAgents >= 10)) out.add('agent_commander')
  if (all.some(v => v.longestSessionMin >= 240)) out.add('marathon')
  if (y.prompts >= 1000 || all.some(v => v.prompts >= 1000)) out.add('thousand_prompts')
  return CROWNS.map(c => c.id).filter(id => out.has(id))
}

// What the Discord badge shows: a streak of 2+ days wins, else the rarest crown. Undefined = no badge.
export function badge(crowns: CrownId[], currentStreak: number): { crown?: CrownId; streak?: number } | undefined {
  if (currentStreak >= 2) return { streak: Math.min(currentStreak, 999) }
  const rarest = [...CROWNS].reverse().find(c => crowns.includes(c.id))
  return rarest ? { crown: rarest.id } : undefined
}

export const crownName = (id: CrownId) => CROWNS.find(c => c.id === id)?.name ?? id

// The year's favourite model label, or undefined.
export function topModel(y: Year): string | undefined {
  let best: string | undefined
  for (const [m, n] of Object.entries(y.models)) if (n > 0 && (!best || n > y.models[best]!)) best = m
  return best
}

const WEEKDAYS = ['Sunday', 'Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday']
export function busiestWeekday(y: Year): string | undefined {
  const max = Math.max(...y.weekdays)
  return max > 0 ? WEEKDAYS[y.weekdays.indexOf(max)] : undefined
}

export const activeDays = (t: Tally, year: number) => t.days.filter(d => d.startsWith(`${year}-`)).length

// The plain-text recap for /presence wrapped.
export function wrappedText(t: Tally, year: number, currentStreak: number): string {
  const y = t.years[String(year)] ?? emptyYear()
  const fmt = (n: number) => n.toLocaleString('en-US')
  const hours = Math.round(y.activeMinutes / 6) / 10
  const crowns = earned(t, year, currentStreak)
  const lines = [
    `👑 Your ${year} in Claude Code`,
    '',
    `  Sessions          ${fmt(y.sessions)}`,
    `  Prompts           ${fmt(y.prompts)}`,
    `  Tool calls        ${fmt(y.tools)}`,
    `  Subagents         ${fmt(y.agents)}`,
    `  Hours with Claude ${hours}`,
    `  Active days       ${activeDays(t, year)}`,
    `  Current streak    ${currentStreak} day${currentStreak === 1 ? '' : 's'}`,
    `  Longest session   ${Math.floor(y.longestSessionMin / 60)}h ${String(y.longestSessionMin % 60).padStart(2, '0')}m`,
  ]
  const model = topModel(y)
  if (model) lines.push(`  Favourite model   ${model}`)
  const day = busiestWeekday(y)
  if (day) lines.push(`  Busiest day       ${day}`)
  lines.push('', `  Crowns            ${crowns.length}/${CROWNS.length}${crowns.length ? ': ' + crowns.map(crownName).join(', ') : ''}`)
  lines.push('', 'Counted since you installed crowned v0.4, only on this computer. Nothing here was sent anywhere.')
  return lines.join('\n')
}
