import { expect, test } from 'claude-code/testing'

// Nep-engine voor een macOS-sessie met een datamap; geeft terug wat de mod schreef.
function mockEngine(on: any, opts: { storedPause?: boolean } = {}) {
  const writes: { path: string; text: string }[] = []
  const stored: Record<string, unknown> = {}
  if (opts.storedPause !== undefined) stored.paused = opts.storedPause
  on('session.start', (_: unknown, e: any) => ({ cwd: e.cwd }))
  on('session.info', () => ({ value: { platform: 'macos' } }))
  on('process.run', () => ({ value: { exitCode: 0, stdout: 'arm64\n', stderr: '' } }))
  on('process.hookEnv', () => ({ value: { CLAUDE_PLUGIN_DATA: '/data' } }))
  on('session.id', () => ({ value: 'abc' }))
  on('clock.now', () => ({ value: 1000 }))
  on('clock.every', () => ({ value: {} as never }))
  on('clock.sleep', () => new Promise(() => {}))
  on('process.spawn', async function* () {
    return { value: { code: 0, signal: null } }
  })
  on('ui.toast', () => ({ value: undefined }))
  on('ui.log', () => ({ value: undefined }))
  on('command.register', () => ({ value: undefined }))
  on('fs.list', () => ({ value: [] }))
  on('fs.read', () => ({ value: '{"paused":false}' }))
  on('fs.write', (_: unknown, e: any) => {
    writes.push({ path: e.path, text: e.text ?? e.content ?? JSON.stringify(e) })
    return { value: undefined }
  })
  on('store.get', (_: unknown, e: any) => ({ value: stored[e.key] }))
  on('store.set', (_: unknown, e: any) => {
    stored[e.key] = e.value
    return { value: { isSet: true, version: 1 } }
  })
  return { writes, stored }
}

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
