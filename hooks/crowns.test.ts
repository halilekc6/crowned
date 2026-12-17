import { expect, test } from 'claude-code/testing'

import { mockEngine } from './mock-engine'
import { userButton } from './register'

const START = { cwd: '/x', surface: 'terminal', isInteractive: true } as const
const lastStatus = (writes: { path: string; text: string }[]) =>
  JSON.parse(writes.filter(w => w.path === '/data/session-abc.json').at(-1)!.text)

test('a session is counted in the local tally once, also after a reload runs session.start again', async ($, on) => {
  const { stored } = mockEngine(on)
  await $.session.start(START)
  await $.session.start(START)
  const t = stored.tally as any
  const year = String(new Date(1000).getFullYear())
  expect(t.years[year].sessions).toBe(1)
  expect(t.crowns).toContain('first_crown')
})

test('prompts, tools and agents go into the tally; the status gets a crown badge, never a tool name', async ($, on) => {
  const { writes, stored } = mockEngine(on)
  on('turn.start', (_: unknown, e: any) => ({ turnId: e.turnId }) as any)
  on('turn.complete', () => ({ text: '' }) as any)
  on('tool.call', () => ({ result: {} }) as any)
  on('session.model', () => ({ value: 'claude-opus-5-5' }))
  await $.session.start(START)
  await $.turn.start({ text: 'top secret plan', turnId: 't1' })
  await $.tool.call({ tool: 'Agent', prompt: 'secret', description: 'secret' } as any)
  await $.tool.call({ tool: 'Read', file_path: '/Users/me/secret.txt' } as any)
  await $.turn.complete({ answer: 'secret answer', durationMs: 5, isAborted: false, turnId: 't1', reason: 'answer' })
  const y = (stored.tally as any).years[String(new Date(1000).getFullYear())]
  expect(y.prompts).toBe(1)
  expect(y.tools).toBe(2)
  expect(y.agents).toBe(1)
  expect(y.models).toEqual({ 'Opus 5.5': 1 })
  const st = lastStatus(writes)
  expect(st.badge).toBeDefined()
  const all = writes.map(w => w.text).join('\n')
  expect(all).not.toContain('secret')
  expect(JSON.stringify(stored)).not.toContain('secret')
})

test('/presence crowns and /presence wrapped answer with local numbers', async ($, on) => {
  mockEngine(on)
  await $.session.start(START)
  const crowns = (await $.command.run({ command: 'presence', args: 'crowns' })).text
  expect(crowns).toContain('First Crown')
  const wrapped = (await $.command.run({ command: 'presence', args: 'wrapped' })).text
  expect(wrapped).toContain('in Claude Code')
  expect(wrapped).toContain('Nothing here was sent anywhere')
})

test('show_crowns off keeps the badge out of the status file', { options: { show_crowns: false } }, async ($, on) => {
  const { writes } = mockEngine(on)
  await $.session.start(START)
  expect(lastStatus(writes).badge).toBeUndefined()
})

test('the second button is only taken from valid https config', async () => {
  expect(userButton('Watch on Twitch', 'https://twitch.tv/me')).toEqual({ label: 'Watch on Twitch', url: 'https://twitch.tv/me' })
  expect(userButton('', 'https://twitch.tv/me')).toBe(undefined)
  expect(userButton('x', 'http://twitch.tv/me')).toBe(undefined)
  expect(userButton('x', 'javascript:alert(1)')).toBe(undefined)
  expect(userButton('x', 'https://localhost')).toBe(undefined)
  expect(userButton('a'.repeat(33), 'https://twitch.tv/me')).toBe(undefined)
  expect(userButton(undefined, undefined)).toBe(undefined)
})
