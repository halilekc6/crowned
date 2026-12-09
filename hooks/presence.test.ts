import { expect, test } from 'claude-code/testing'

import { mockEngine } from './mock-engine'

const START = { cwd: '/x', surface: 'terminal', isInteractive: true } as const

test('/presence off writes paused:true to control.json and to the store', async ($, on) => {
  const { writes, stored } = mockEngine(on)
  await $.session.start(START)
  await $.command.run({ command: 'presence', args: 'off' })

  const control = writes.filter(w => w.path === '/data/control.json')
  expect(control.length).toBeGreaterThan(0)
  expect(control[control.length - 1]!.text).toContain('"paused":true')
  expect(stored.paused).toBe(true)
})

test('/presence on resumes', async ($, on) => {
  const { writes, stored } = mockEngine(on, { storedPause: true })
  await $.session.start(START)
  await $.command.run({ command: 'presence', args: 'on' })

  const control = writes.filter(w => w.path === '/data/control.json')
  expect(control[control.length - 1]!.text).toContain('"paused":false')
  expect(stored.paused).toBe(false)
})

test('/presence status says live or paused', async ($, on) => {
  mockEngine(on)
  await $.session.start(START)
  expect((await $.command.run({ command: 'presence', args: 'status' })).text).toContain('live')
  await $.command.run({ command: 'presence', args: 'off' })
  expect((await $.command.run({ command: 'presence', args: 'status' })).text).toContain('paused')
})

test('a new session reads the pause from the store and writes it to control.json', async ($, on) => {
  const { writes } = mockEngine(on, { storedPause: true })
  await $.session.start(START)

  const control = writes.filter(w => w.path === '/data/control.json')
  expect(control.length).toBeGreaterThan(0)
  expect(control[control.length - 1]!.text).toContain('"paused":true')
})
