import { expect, test } from 'claude-code/testing'

// Het statusbestand mag alleen een van de vier vaste teksten en een starttijd bevatten.
test('a tool call with a sensitive argument only writes "Working"', async ($, on) => {
  const writes: string[] = []
  // Nothing sits beneath the plugin: each hook here stands for the engine.
  on('session.start', (_, e) => ({ cwd: e.cwd }))
  on('session.info', () => ({ value: { platform: 'macos' } }))
  on('process.run', () => ({ value: { exitCode: 0, stdout: 'arm64\n', stderr: '' } }))
  on('process.hookEnv', () => ({ value: { CLAUDE_PLUGIN_DATA: '/data' } }))
  on('session.id', () => ({ value: 'abc-123' }))
  on('clock.now', () => ({ value: 1000 }))
  on('clock.every', () => ({ value: {} as never }))
  on('clock.sleep', () => new Promise(() => {}))
  on('process.spawn', async function* () {
    return { value: { code: 0, signal: null } }
  })
  on('ui.toast', () => ({ value: undefined }))
  on('ui.log', () => ({ value: undefined }))
  on('fs.write', (_, e) => {
    writes.push(JSON.stringify(e))
    return { value: undefined }
  })
  on('tool.call', () => ({ result: {} }))

  await $.session.start({ cwd: '/Users/x/secret-project', surface: 'terminal', isInteractive: true })
  await $.tool.call({ tool: 'Bash', command: 'cat ~/secret/project-x/notes.txt' })

  expect(writes.length).toBeGreaterThan(1)
  const last = writes[writes.length - 1]!
  expect(last).toContain('/data/session-abc-123.json')
  expect(last).toContain('Working')
  for (const secret of ['secret', 'project-x', 'notes', 'Bash', 'cat ']) {
    for (const w of writes) expect(w).not.toContain(secret)
  }
})

// Op een platform zonder helper: precies één toast, en de hooks lopen gewoon door.
test('wsl gives one toast and the hooks keep running', async ($, on) => {
  const toasts: string[] = []
  let writes = 0
  on('session.start', (_, e) => ({ cwd: e.cwd }))
  on('session.info', () => ({ value: { platform: 'wsl' } }))
  on('process.run', () => ({ value: { exitCode: 0, stdout: 'x86_64\n', stderr: '' } }))
  on('ui.toast', (_, e) => {
    toasts.push(JSON.stringify(e))
    return { value: undefined }
  })
  on('ui.log', () => ({ value: undefined }))
  on('fs.write', () => {
    writes++
    return { value: undefined }
  })
  on('tool.call', () => ({ result: {} }))

  await $.session.start({ cwd: '/x', surface: 'terminal', isInteractive: true })
  await $.tool.call({ tool: 'Bash', command: 'ls' })

  expect(toasts.length).toBe(1)
  expect(toasts[0]!).toContain('geen helper voor dit platform')
  expect(writes).toBe(0)
})
