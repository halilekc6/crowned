import { expect, test } from 'claude-code/testing'

import {
  CROWNS, activeDays, applyDelta, mergeDelta, badge, cleanTally, dayKey, earned, emptyDelta, emptyTally, streak, topModel, wrappedText,
} from './tally'

const day = (y: number, m: number, d: number) => dayKey(new Date(y, m - 1, d, 12).getTime())

test('applyDelta adds counts, maxes the max fields and merges days', async () => {
  const a = { ...emptyDelta(), sessions: 1, prompts: 5, tools: 9, agents: 2, longestSessionMin: 30, maxSessionAgents: 2, days: [day(2026, 12, 1)] }
  a.models['Opus 5.5'] = 5
  a.weekdays[2] = 5
  const b = { ...emptyDelta(), prompts: 3, longestSessionMin: 10, maxSessionAgents: 7, days: [day(2026, 12, 1), day(2026, 12, 2)] }
  b.models['Opus 5.5'] = 1
  b.models['Sonnet 5'] = 2
  const t = applyDelta(applyDelta(emptyTally(), a, 2026), b, 2026)
  const y = t.years['2026']!
  expect(y.sessions).toBe(1)
  expect(y.prompts).toBe(8)
  expect(y.tools).toBe(9)
  expect(y.longestSessionMin).toBe(30)
  expect(y.maxSessionAgents).toBe(7)
  expect(y.models).toEqual({ 'Opus 5.5': 6, 'Sonnet 5': 2 })
  expect(y.weekdays[2]).toBe(5)
  expect(t.days).toEqual([day(2026, 12, 1), day(2026, 12, 2)])
  expect(topModel(y)).toBe('Opus 5.5')
  expect(activeDays(t, 2026)).toBe(2)
})

test('cleanTally drops anything that is not a count, a date, a model label or a crown id', async () => {
  const t = cleanTally({
    years: { 2026: { prompts: 4, tools: -3, agents: 'x', models: { 'Opus 5.5': 2, '/Users/me/secret': 9, 'GPT 5': 1 } }, evil: { prompts: 1 } },
    days: ['2026-12-01', 'my-project', 42],
    crowns: ['marathon', 'hacked'],
  })
  expect(t.years['2026']!.prompts).toBe(4)
  expect(t.years['2026']!.tools).toBe(0)
  expect(t.years['2026']!.agents).toBe(0)
  expect(t.years['2026']!.models).toEqual({ 'Opus 5.5': 2 })
  expect(Object.keys(t.years)).toEqual(['2026'])
  expect(t.days).toEqual(['2026-12-01'])
  expect(t.crowns).toEqual(['marathon'])
  expect(cleanTally(null)).toEqual(emptyTally())
  expect(cleanTally('junk')).toEqual(emptyTally())
})

test('streak counts consecutive days and survives until a whole day is skipped', async () => {
  const days = [day(2026, 12, 13), day(2026, 12, 14), day(2026, 12, 15), day(2026, 12, 16)]
  expect(streak(days, day(2026, 12, 16))).toBe(4)
  expect(streak(days, day(2026, 12, 17))).toBe(4) // not yet worked today: still alive
  expect(streak(days, day(2026, 12, 18))).toBe(0)
  expect(streak([], day(2026, 12, 18))).toBe(0)
  // across a month and a year boundary
  expect(streak([day(2026, 12, 31), day(2027, 1, 1)], day(2027, 1, 1))).toBe(2)
  expect(streak([day(2026, 11, 30), day(2026, 12, 1)], day(2026, 12, 1))).toBe(2)
})

test('crowns unlock from the tally and the badge picks the streak, else the rarest crown', async () => {
  const d = { ...emptyDelta(), sessions: 1, prompts: 1000, nightTurns: 1, longestSessionMin: 250, maxSessionAgents: 10 }
  const t = applyDelta(emptyTally(), d, 2026)
  expect(earned(t, 2026, 0)).toEqual(['first_crown', 'night_owl', 'agent_commander', 'marathon', 'thousand_prompts'])
  expect(earned(t, 2026, 30)).toEqual(CROWNS.map(c => c.id))
  expect(earned(emptyTally(), 2026, 0)).toEqual([])
  expect(badge(['first_crown', 'marathon'], 1)).toEqual({ crown: 'marathon' })
  expect(badge(['first_crown'], 5)).toEqual({ streak: 5 })
  expect(badge(['first_crown'], 5000)).toEqual({ streak: 999 })
  expect(badge([], 0)).toBe(undefined)
})

test('wrappedText shows only numbers, dates, a model label and crown names', async () => {
  const d = { ...emptyDelta(), sessions: 12, prompts: 1234, tools: 5000, agents: 40, activeMinutes: 754, longestSessionMin: 125 }
  d.models['Opus 5.5'] = 1000
  d.weekdays[3] = 900
  const t = applyDelta(emptyTally(), d, 2026)
  const text = wrappedText(t, 2026, 3)
  expect(text).toContain('Your 2026 in Claude Code')
  expect(text).toContain('1,234')
  expect(text).toContain('12.6')
  expect(text).toContain('2h 05m')
  expect(text).toContain('Opus 5.5')
  expect(text).toContain('Wednesday')
  expect(text).toContain('Nothing here was sent anywhere')
})

test('mergeDelta puts an unsaved delta back without losing counts', async () => {
  const a = { ...emptyDelta(), prompts: 2, longestSessionMin: 5, days: ['2026-12-01'] }
  a.models['Opus 5.5'] = 2
  const b = { ...emptyDelta(), prompts: 1, longestSessionMin: 9, days: ['2026-12-02'] }
  b.models['Opus 5.5'] = 1
  b.weekdays[1] = 1
  const m = mergeDelta(a, b)
  expect(m.prompts).toBe(3)
  expect(m.longestSessionMin).toBe(9)
  expect(m.models['Opus 5.5']).toBe(3)
  expect(m.weekdays[1]).toBe(1)
  expect(m.days).toEqual(['2026-12-01', '2026-12-02'])
  expect(a.prompts).toBe(2) // inputs untouched
})
