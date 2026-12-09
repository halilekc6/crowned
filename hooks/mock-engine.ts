// Nep-engine voor een macOS-sessie met een datamap; geeft terug wat de mod schreef.
export function mockEngine(on: any, opts: { storedPause?: boolean; skipClock?: boolean } = {}) {
  const writes: { path: string; text: string }[] = []
  const stored: Record<string, unknown> = {}
  const files = { control: '{"paused":false}' } // wat $.fs.read van control.json teruggeeft
  if (opts.storedPause !== undefined) stored.paused = opts.storedPause
  on('session.start', (_: unknown, e: any) => ({ cwd: e.cwd }))
  on('session.info', () => ({ value: { platform: 'macos' } }))
  on('process.run', () => ({ value: { exitCode: 0, stdout: 'arm64\n', stderr: '' } }))
  on('process.hookEnv', () => ({ value: { CLAUDE_PLUGIN_DATA: '/data' } }))
  on('session.id', () => ({ value: 'abc' }))
  if (!opts.skipClock) {
    on('clock.now', () => ({ value: 1000 }))
    on('clock.every', () => ({ value: {} as never }))
    on('clock.sleep', () => new Promise(() => {}))
  }
  on('process.spawn', async function* () {
    return { value: { code: 0, signal: null } }
  })
  on('ui.toast', () => ({ value: undefined }))
  on('ui.log', () => ({ value: undefined }))
  on('command.register', () => ({ value: undefined }))
  on('fs.list', () => ({ value: [] }))
  on('fs.read', () => ({ value: files.control }))
  on('fs.write', (_: unknown, e: any) => {
    const text = e.text ?? e.content ?? JSON.stringify(e)
    writes.push({ path: e.path, text })
    if (e.path.endsWith('control.json')) files.control = text
    return { value: undefined }
  })
  on('store.get', (_: unknown, e: any) => ({ value: stored[e.key] }))
  on('store.set', (_: unknown, e: any) => {
    stored[e.key] = e.value
    return { value: { isSet: true, version: 1 } }
  })
  return { writes, stored, files }
}
