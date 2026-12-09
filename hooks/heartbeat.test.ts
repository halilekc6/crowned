import { expect, mock, test } from 'claude-code/testing'
import { mockEngine } from './mock-engine'

const START = { cwd: '/x', surface: 'terminal', isInteractive: true } as const

test('a pause set by another session shows in /presence status', async ($, on) => {
  const { files } = mockEngine(on, { skipClock: true })
  const clock = mock.clock(on, { now: 1000 })
  await $.session.start(START)

  expect((await $.command.run({ command: 'presence', args: 'status' })).text).toContain('live')

  files.control = '{"paused":true}' // een andere sessie pauzeerde
  await clock.advance(15_000)

  expect((await $.command.run({ command: 'presence', args: 'status' })).text).toContain('paused')
})
