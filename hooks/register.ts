import type { EngineInterface, Register } from 'claude-code'
import { countLive, readControl, writeControl } from './control'
import { helperRelPath } from './helper-path'
import { type Details, modelLabel, toolDetails } from './activity'

// crowned: Discord Rich Presence for Claude Code.
// The mod has no sockets, so it writes its status to a file in the plugin's data directory;
// a small helper (dist/) reads that file and talks to Discord.
// Each session has its own file, so several sessions can run at the same time.

// PRIVACY: only whitelisted values (see activity.ts) may ever go to the helper.
// Never tool names, arguments, file names, project names or prompt text.

const HEARTBEAT_MS = 15_000

type Status = { details: Details; startedAt: number; since: number; model?: string }

// Writes the status; a failure here must never block Claude Code.
async function setStatus($: EngineInterface, path: string | undefined, status: Status) {
  if (!path) return
  try {
    await $.fs.write(path, JSON.stringify(status))
  } catch {
    // Fixed line only: never log the error, it could contain a path.
    $.ui.log('crowned: writing status failed', { to: 'debug' })
  }
}

// Reads the main loop's model as a whitelisted label; undefined when unknown.
async function readModel($: EngineInterface): Promise<string | undefined> {
  try {
    return modelLabel(await $.session.model())
  } catch {
    $.ui.log('crowned: reading the model failed', { to: 'debug' })
    return undefined
  }
}

// Picks the binary for this platform; see helper-path.ts for the supported combinations.
async function pickHelper($: EngineInterface): Promise<string | undefined> {
  const { platform } = await $.session.info()
  let arch: string | undefined
  if (platform === 'macos' || platform === 'linux') {
    arch = (await $.process.run(['uname', '-m'])).stdout.trim()
  }
  const rel = helperRelPath(platform, arch)
  return rel ? `${$.plugin.root}/${rel}` : undefined
}

// Keeps the helper alive. The loop is the child process's lifetime: when it ends, the helper stops.
// Exit code 3 = a helper is already running (from another session); retry later.
async function superviseHelper($: EngineInterface, bin: string, argv: string[], isEnded: () => boolean) {
  while (!isEnded()) {
    let code: number | null = null
    try {
      const child = $.process.spawn({ argv: [bin, ...argv] })
      for await (const { text } of child) $.ui.log(`helper: ${text.trimEnd()}`, { to: 'debug' })
      code = (await child.result).code
    } catch {
      $.ui.toast('crowned: could not start the helper')
      // Fixed line only: never log the error, it could contain a path.
      $.ui.log('crowned: spawning the helper failed', { to: 'debug' })
      return
    }
    if (isEnded()) return
    await $.clock.sleep(code === 3 ? 5_000 : code === 0 ? 2_000 : 30_000)
  }
}

// Stores the pause state: in $.store (across sessions) and in control.json (for the helper).
async function savePause($: EngineInterface, dataDir: string | undefined, value: boolean) {
  if (dataDir) await writeControl($, dataDir, value)
  await $.store.set('paused', value).catch(() => {})
}

export const register: Register = (on, options) => {
  const clientId = String(options.discord_client_id ?? '')
  const imageKey = String(options.large_image_key ?? '')
  let statusPath: string | undefined // plain module variables: reset on every reload
  let startedAt = 0
  let since = 0 // start of the current phase: the turn, or the wait for the user
  let model: string | undefined
  let current: Details = 'Session started'
  const status = (): Status => ({ details: current, startedAt, since, ...(model ? { model } : {}) })
  let ended = false
  let beat: { cancel: () => void } | undefined
  let dataDir: string | undefined

  on('session.start', async ($, e, next) => {
    const started = await next(e)
    const bin = await pickHelper($)
    if (!bin) {
      $.ui.toast('crowned: no helper for this platform')
      return started
    }
    if (!clientId) return started

    dataDir = (await $.process.hookEnv()).CLAUDE_PLUGIN_DATA
    if (!dataDir) return started
    // The pause state persists across sessions: read it from $.store and hand it to the helper.
    const storedPause = (await $.store.get('paused').catch(() => undefined)) === true
    await writeControl($, dataDir, storedPause)
    await $.command
      .register({ name: 'presence', description: 'Pause or resume Discord presence', argumentHint: 'on|off|status' })
      .catch(() => {})
    const id = (await $.session.id()).replace(/[^A-Za-z0-9_-]/g, '')
    statusPath = `${dataDir}/session-${id}.json`
    startedAt = await $.clock.now()
    since = startedAt
    current = 'Session started'
    model = await readModel($)
    await setStatus($, statusPath, status())

    // Heartbeat: to the helper, a file older than 60 s means a dead session.
    beat = $.clock.every(HEARTBEAT_MS, async () => {
      await setStatus($, statusPath, status())
    })
    // Deliberately not awaited: the loop keeps running after this hook.
    void superviseHelper($, bin, [clientId, dataDir, imageKey], () => ended).catch(() => {}) // aborted on unload
    return started
  }).catch(($, e, next) => next(e))

  on('command.run', { command: 'presence' }, async ($, e) => {
    const arg = e.args.trim().toLowerCase()
    if (arg === 'on' || arg === 'off') {
      await savePause($, dataDir, arg === 'off')
    } else if (arg !== 'status' && arg !== '') return { text: 'Usage: /presence on | off | status' }
    const live = dataDir ? await countLive($, dataDir) : 0
    const state = dataDir && (await readControl($, dataDir)) === true ? 'paused' : 'live'
    return { text: `crowned: Discord presence is ${state} (${live} active session${live === 1 ? '' : 's'})` }
  })

  on('turn.start', async ($, e, next) => {
    // Subagent turns (agentId) must not touch the timer or the status.
    if (e.agentId === undefined) {
      current = 'Thinking'
      since = await $.clock.now()
      model = await readModel($)
      await setStatus($, statusPath, status())
    }
    return next(e)
  }).catch(($, e, next) => next(e))

  on('tool.call', async ($, e, next) => {
    current = toolDetails(e.tool) // only the tool's name is read, never its arguments; `since` stays
    await setStatus($, statusPath, status())
    return next(e)
  }).catch(($, e, next) => next(e))

  on('turn.complete', async ($, e, next) => {
    const done = await next(e)
    if (e.agentId === undefined) {
      current = 'Waiting for you'
      since = await $.clock.now()
      await setStatus($, statusPath, status())
    }
    return done
  }).catch(($, e, next) => next(e))

  on('session.end', async ($, e, next) => {
    // After /clear the session continues: do nothing.
    if (e.reason !== 'clear') {
      ended = true
      beat?.cancel()
      if (statusPath) await $.fs.remove(statusPath).catch(() => {})
    }
    return next(e)
  }).catch(($, e, next) => next(e))
}
