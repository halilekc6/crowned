import { expect, mock, test } from 'claude-code/testing'
import { mockEngine } from './mock-engine'

const START = { cwd: '/x', surface: 'terminal', isInteractive: true } as const
const BAND = {
  component: 'AbovePrompt',
  props: { hasSurvey: false, isCollapsed: false, isWorking: false, maxRows: 5, bodyColumns: 80, view: {} },
} as const

test('a pause set by another session shows in the band after the next heartbeat', async ($, on) => {
  const { files } = mockEngine(on, { skipClock: true })
  const clock = mock.clock(on, { now: 1000 })
  await $.session.start(START)

  const ui = await $.ui.mount({ plugin: 'crowned', surface: 'terminal', ...BAND } as any)
  expect(await ui.find({ type: 'Text', text: /Discord: live/ })).toBeDefined()
  await ui.unmount()

  files.control = '{"paused":true}' // een andere sessie pauzeerde
  await clock.advance(15_000)

  const after = await $.ui.mount({ plugin: 'crowned', surface: 'terminal', ...BAND } as any)
  expect(await after.find({ type: 'Text', text: /Discord: paused/ })).toBeDefined()
  await after.unmount()
})
