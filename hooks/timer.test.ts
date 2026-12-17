import { expect, test } from 'claude-code/testing'

import { mockEngine } from './mock-engine'
import { nextDay } from './register'

const START = { cwd: '/x', surface: 'terminal', isInteractive: true } as const
const H = 3_600_000
const lastStatus = (writes: { path: string; text: string }[]) =>
  JSON.parse(writes.filter(w => w.path === '/data/session-abc.json').at(-1)!.text)

test('nextDay keeps the day start through prompts, restarts and a lunch break', async () => {
  const morning = 1_000 * H
  expect(nextDay(undefined, morning)).toEqual({ start: morning, last: morning })
  expect(nextDay({ start: morning, last: morning + 2 * H }, morning + 3 * H)).toEqual({ start: morning, last: morning + 3 * H })
  // a 3-hour break (lunch, a meeting) does not reset it
  expect(nextDay({ start: morning, last: morning + 2 * H }, morning + 5 * H).start).toBe(morning)
  // more than 4 hours without any activity (a night) starts a new day
  expect(nextDay({ start: morning, last: morning + 2 * H }, morning + 7 * H).start).toBe(morning + 7 * H)
  // junk or a start in the future is ignored
  expect(nextDay({ start: 'x', last: 1 }, morning).start).toBe(morning)
  expect(nextDay({ start: morning + H, last: morning + H }, morning).start).toBe(morning)
})

test('a new session continues the day timer stored by an earlier session', async ($, on) => {
  const { writes, stored } = mockEngine(on)
  stored.day = { start: 400, last: 900 } // clock.now is 1000 in the mock
  await $.session.start(START)
  const st = lastStatus(writes)
  expect(st.timerStart).toBe(400)
  expect((stored.day as any).last).toBe(1000)
})

test('timer "turn" sends no timerStart, so Discord counts the current turn', { options: { timer: 'turn' } }, async ($, on) => {
  const { writes, stored } = mockEngine(on)
  stored.day = { start: 400, last: 900 }
  await $.session.start(START)
  expect(lastStatus(writes).timerStart).toBeUndefined()
})
