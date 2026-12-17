import type { EngineInterface, Register } from 'claude-code'
import { countLive, readControl, writeControl } from './control'
import { helperRelPath } from './helper-path'
import { type Details, modelLabel, toolDetails } from './activity'
import {
  CROWNS, type CrownId, type Delta, activeDays, applyDelta, badge, cleanTally, crownName, dayKey, earned, emptyDelta,
  mergeDelta, streak, topModel, wrappedText,
} from './tally'

// crowned: Discord Rich Presence for Claude Code.
// The mod has no sockets, so it writes its status to a file in the plugin's data directory;
// a small helper (dist/) reads that file and talks to Discord.
// Each session has its own file, so several sessions can run at the same time.

// PRIVACY: only whitelisted values (see activity.ts) may ever go to the helper.
// Never tool names, arguments, file names, project names or prompt text.

const HEARTBEAT_MS = 15_000

// Opt-in session counters: plain numbers only.
type Stats = { prompts: number; tools: number; agents: number }
type Badge = { crown?: CrownId; streak?: number }
type Button = { label: string; url: string }
type Status = {
  details: Details; startedAt: number; since: number; model?: string; stats?: Stats; badge?: Badge; button?: Button
  timerStart?: number // what Discord's timer counts from; without it, `since` (the current turn)
}

// "today": the timer counts from when you started today and survives prompts, new sessions and reloads.
// A new day starts after this long without any Claude Code activity (sleep, not a lunch break).
const NEW_DAY_AFTER_MS = 4 * 3_600_000
type DayRecord = { start: number; last: number }

// The start of today's work, shared by all sessions through $.store. Pure: easy to test.
export function nextDay(stored: unknown, now: number): DayRecord {
  const r = stored as Partial<DayRecord> | undefined
  const valid = r && typeof r.start === 'number' && typeof r.last === 'number' && r.start <= now && r.last <= now + 60_000
  if (!valid || now - r.last! > NEW_DAY_AFTER_MS) return { start: now, last: now }
  return { start: r.start!, last: Math.max(r.last!, now) }
}

// Optional second button from the user's own config: up to 32 characters, https only. The helper checks again.
export function userButton(label: unknown, url: unknown): Button | undefined {
  const l = String(label ?? '').trim()
  const u = String(url ?? '').trim()
  if (!l || !u || l.length > 32 || u.length > 512 || /[\u0000-\u001f]/.test(l)) return undefined
  if (!/^https:\/\/[^\s/?#]+\.[^\s]*$/i.test(u)) return undefined
  return { label: l, url: u }
}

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
    // Never let a slow answer hold up a hook: give up after 1 s.
    const raw = await Promise.race([$.session.model(), $.clock.sleep(1_000).then(() => '')])
    return modelLabel(raw)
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

// Session state. Plain module variables: they reset whenever Claude Code reloads the mod,
// which is why every hook calls ensureStarted (a reload brings no new session.start).
type State = {
  clientId: string
  imageKey: string
  statusPath?: string
  dataDir?: string
  startedAt: number
  since: number // start of the current phase: the turn, or the wait for the user
  model?: string
  showStats: boolean
  stats: Stats
  showCrowns: boolean
  button?: Button
  badge?: Badge
  // Local year tally (never sent): what this session added since the last flush.
  delta: Delta
  activeMs: number // turn time not yet moved into delta.activeMinutes
  sessionAgents: number
  beats: number
  bin?: string
  timerMode: 'today' | 'turn'
  dayStart?: number
  current: Details
  ended: boolean
  beat?: { cancel: () => void }
  started?: Promise<void>
}
const S: State = {
  clientId: '',
  imageKey: '',
  startedAt: 0,
  since: 0,
  showStats: false,
  stats: { prompts: 0, tools: 0, agents: 0 },
  showCrowns: true,
  delta: emptyDelta(),
  activeMs: 0,
  sessionAgents: 0,
  beats: 0,
  timerMode: 'today',
  current: 'Session started',
  ended: false,
}

function status(): Status {
  return {
    details: S.current,
    startedAt: S.startedAt,
    since: S.since,
    ...(S.model ? { model: S.model } : {}),
    ...(S.showStats ? { stats: { ...S.stats } } : {}),
    ...(S.showCrowns && S.badge ? { badge: { ...S.badge } } : {}),
    ...(S.button ? { button: { ...S.button } } : {}),
    ...(S.timerMode === 'today' && S.dayStart ? { timerStart: S.dayStart } : {}),
  }
}

// Keeps the shared day start up to date and marks this moment as activity. Never throws.
async function touchDay($: EngineInterface, now: number) {
  try {
    const day = nextDay(await $.store.get('day').catch(() => undefined), now)
    S.dayStart = day.start
    await $.store.set('day', day)
  } catch {
    $.ui.log('crowned: updating the day start failed', { to: 'debug' })
  }
}

// Moves this session's delta into the stored year tally, unlocks crowns and refreshes the badge.
// Read-modify-write with deltas, so several sessions at once only add up. Never throws.
async function flushTally($: EngineInterface) {
  // Take this session's delta out before any await, so counts made meanwhile go into a fresh one.
  const d = S.delta
  S.delta = emptyDelta()
  try {
    const now = await $.clock.now()
    await touchDay($, now) // runs about every minute while a session is open
    const whole = Math.floor(S.activeMs / 60_000)
    d.activeMinutes += whole
    S.activeMs -= whole * 60_000
    if (S.startedAt) d.longestSessionMin = Math.max(d.longestSessionMin, Math.floor((now - S.startedAt) / 60_000))
    d.maxSessionAgents = Math.max(d.maxSessionAgents, S.sessionAgents)
    const year = new Date(now).getFullYear()
    const t = applyDelta(cleanTally(await $.store.get('tally').catch(() => undefined)), d, year)
    const st = streak(t.days, dayKey(now))
    const crowns = earned(t, year, st)
    const fresh = crowns.filter(c => !t.crowns.includes(c))
    t.crowns = crowns
    await $.store.set('tally', t)
    S.badge = badge(crowns, st)
    if (S.showCrowns) for (const c of fresh) $.ui.toast(`👑 crowned: new crown unlocked · ${crownName(c)}`)
  } catch {
    S.delta = mergeDelta(d, S.delta) // not saved: keep it for the next flush
    $.ui.log('crowned: updating the tally failed', { to: 'debug' })
  }
}

// Counts the session once, even when a reload of the mod runs session.start again.
async function countSession($: EngineInterface, id: string, now: number) {
  const seen = await $.store.get('counted').catch(() => undefined)
  const list = Array.isArray(seen) ? seen.filter((v): v is string => typeof v === 'string') : []
  if (list.includes(id)) return
  await $.store.set('counted', [...list, id].slice(-50)).catch(() => {})
  S.delta.sessions++
  S.delta.days.push(dayKey(now))
}

function isEnded(): boolean {
  return S.ended
}

// Never rejects: a failing start must not block Claude Code, nor poison later hooks.
async function init($: EngineInterface, initial: Details) {
  try {
    const bin = await pickHelper($)
    if (!bin) {
      $.ui.toast('crowned: no helper for this platform')
      return
    }
    if (!S.clientId) return
    S.bin = bin

    const dataDir = (await $.process.hookEnv()).CLAUDE_PLUGIN_DATA
    if (!dataDir) return
    S.dataDir = dataDir
    // The pause state persists across sessions: read it from $.store and hand it to the helper.
    const storedPause = (await $.store.get('paused').catch(() => undefined)) === true
    await writeControl($, dataDir, storedPause)
    if (storedPause) $.ui.toast('crowned is paused · /presence on to show your status on Discord')
    await $.command
      .register({ name: 'presence', description: 'Discord presence: pause, preview, your crowns and your year', argumentHint: 'on|off|status|preview|crowns|wrapped' })
      .catch(() => {})
    const id = (await $.session.id()).replace(/[^A-Za-z0-9_-]/g, '')
    S.statusPath = `${dataDir}/session-${id}.json`
    S.startedAt = await $.clock.now()
    S.since = S.startedAt
    S.current = initial
    await touchDay($, S.startedAt)
    await countSession($, id, S.startedAt)
    await flushTally($)
    await setStatus($, S.statusPath, status())
    // Start the helper first, so nothing below can keep it from starting.
    // Deliberately not awaited: the loop keeps running after this hook.
    void superviseHelper($, bin, [S.clientId, dataDir, S.imageKey], isEnded).catch(() => {}) // aborted on unload

    // Heartbeat: to the helper, a file older than 60 s means a dead session.
    S.beat = $.clock.every(HEARTBEAT_MS, async () => {
      // Every 4th beat (about a minute), save the tally so a long turn or a crash loses little.
      if (++S.beats % 4 === 0) await flushTally($)
      await setStatus($, S.statusPath, status())
    })
    S.model = await readModel($)
    await setStatus($, S.statusPath, status())
  } catch {
    // Fixed line only: never log the error, it could contain a path.
    $.ui.log('crowned: start failed', { to: 'debug' })
  }
}

// Mirrors what the helper sends for this session, so anyone can check it without trusting the code.
const IMAGE: Record<string, string> = {
  'Session started': 'started', Thinking: 'thinking', 'Waiting for you': 'waiting', 'Writing code': 'writing',
  'Reading code': 'reading', 'Running commands': 'running', 'Browsing the web': 'web', 'Running agents': 'agents',
  Planning: 'planning', 'Using a skill': 'skill',
}
const fmtDur = (ms: number) => {
  const m = Math.max(0, Math.floor(ms / 60_000))
  return m < 60 ? `${m}m` : `${Math.floor(m / 60)}h ${String(m % 60).padStart(2, '0')}m`
}
const plural = (n: number, w: string) => `${n} ${w}${n === 1 ? '' : 's'}`
function preview(now: number): string {
  const st = status()
  const counts = st.stats
    ? [plural(st.stats.prompts, 'prompt'), plural(st.stats.tools, 'tool'), ...(st.stats.agents ? [plural(st.stats.agents, 'agent')] : [])].join(' · ')
    : undefined
  const state = counts ? [st.model, counts].filter(Boolean).join(' · ') : st.model ? `Claude Code · ${st.model}` : 'Claude Code'
  const mins = Math.max(0, Math.floor((now - st.startedAt) / 60000))
  const dur = mins < 60 ? `${mins}m` : `${Math.floor(mins / 60)}h ${String(mins % 60).padStart(2, '0')}m`
  const image = S.imageKey === 'mascot_pixel' ? `animated robot (${IMAGE[st.details] ?? 'tools'}.gif)` : S.imageKey || 'none'
  return [
    'What Discord gets from this session right now:',
    `  details: ${st.details}`,
    `  state:   ${state}`,
    `  timer:   ${st.timerStart ? `since you started today (${fmtDur(now - st.timerStart)})` : 'this turn'}`,
    `  image:   ${image}`,
    `  hover:   Made by Halil${st.stats ? ` · ${dur} session` : ''}`,
    ...(st.badge?.streak ? [`  badge:   streak flame (👑 ${st.badge.streak}-day streak)`] : []),
    ...(st.badge?.crown ? [`  badge:   ${crownName(st.badge.crown)}`] : []),
    '  button:  Get crowned',
    ...(st.button ? [`  button:  ${st.button.label} (${st.button.url})`] : []),
    'Nothing else is sent.',
  ].join('\n')
}

// The stored tally after saving this session's part, with today's streak.
async function currentTally($: EngineInterface) {
  await flushTally($)
  const now = await $.clock.now()
  const t = cleanTally(await $.store.get('tally').catch(() => undefined))
  return { t, now, year: new Date(now).getFullYear(), st: streak(t.days, dayKey(now)) }
}

async function crownsText($: EngineInterface): Promise<string> {
  const { t, year, st } = await currentTally($)
  const have = earned(t, year, st)
  const lines = CROWNS.map(c => `  ${have.includes(c.id) ? '👑' : '· '} ${c.name.padEnd(17)} ${c.how}`)
  return [`Your crowns (${have.length}/${CROWNS.length}) · current streak ${st} day${st === 1 ? '' : 's'}`, ...lines,
    S.showCrowns ? 'Discord shows your streak (2+ days) or your rarest crown as a small badge.' : 'Crown badges are off (show_crowns).'].join('\n')
}

// /presence wrapped: the recap as text, plus a PNG card the helper draws on this computer.
async function wrapped($: EngineInterface): Promise<string> {
  const { t, year, st } = await currentTally($)
  const text = wrappedText(t, year, st)
  const y = t.years[String(year)]
  if (!y || !S.bin || !S.dataDir) return text
  const argv = [
    S.bin, 'card', S.dataDir, String(year), String(y.sessions), String(y.prompts), String(y.tools), String(y.agents),
    String(Math.round(y.activeMinutes / 60)), String(activeDays(t, year)), String(st), String(y.longestSessionMin),
    String(earned(t, year, st).length), topModel(y) ?? '-',
  ]
  try {
    const r = await $.process.run(argv)
    const path = r.stdout.trim()
    if (r.exitCode === 0 && path) return `${text}\n\nYour card is saved at ${path}\nPost it if you like: only you decide where it goes.`
  } catch {
    $.ui.log('crowned: drawing the card failed', { to: 'debug' })
  }
  return `${text}\n\n(The image card needs the crowned v0.4 helper; update the plugin to get it.)`
}

// Starts once per module life; concurrent callers share the same promise.
function ensureStarted($: EngineInterface, initial: Details): Promise<void> {
  if (S.ended) return Promise.resolve() // session.end was seen: never restart
  S.started ??= init($, initial)
  return S.started
}

export const register: Register = (on, options) => {
  S.clientId = String(options.discord_client_id ?? '')
  S.imageKey = String(options.large_image_key ?? '')
  // On by default; numbers only. Off when the user sets it to false.
  S.showStats = !(options.show_session_stats === false || options.show_session_stats === 'false')
  S.showCrowns = !(options.show_crowns === false || options.show_crowns === 'false')
  S.button = userButton(options.button_label, options.button_url)
  S.timerMode = options.timer === 'turn' ? 'turn' : 'today'

  on('session.start', async ($, e, next) => {
    const result = await next(e)
    if (S.ended) {
      S.ended = false // a new session in the same module after session.end: start over
      S.started = undefined
      S.stats = { prompts: 0, tools: 0, agents: 0 }
      S.delta = emptyDelta()
      S.activeMs = 0
      S.sessionAgents = 0
    }
    await ensureStarted($, 'Session started')
    return result
  }).catch(($, e, next) => next(e))

  on('command.run', { command: 'presence' }, async ($, e) => {
    await ensureStarted($, 'Waiting for you') // after a reload the session is usually idle here
    const arg = e.args.trim().toLowerCase()
    if (arg === 'on' || arg === 'off') {
      await savePause($, S.dataDir, arg === 'off')
    } else if (arg === 'preview') {
      return { text: preview(await $.clock.now()) }
    } else if (arg === 'crowns') {
      return { text: await crownsText($) }
    } else if (arg === 'wrapped') {
      return { text: await wrapped($) }
    } else if (arg !== 'status' && arg !== '') return { text: 'Usage: /presence on | off | status | preview | crowns | wrapped' }
    const live = S.dataDir ? await countLive($, S.dataDir) : 0
    const state = S.dataDir && (await readControl($, S.dataDir)) === true ? 'paused' : 'live'
    return { text: `Discord presence is ${state} (${live} active session${live === 1 ? '' : 's'})` }
  })

  on('turn.start', async ($, e, next) => {
    await ensureStarted($, 'Thinking')
    // Subagent turns (agentId) must not touch the timer or the status.
    if (e.agentId === undefined) {
      S.current = 'Thinking'
      S.stats.prompts++
      S.since = await $.clock.now()
      await touchDay($, S.since)
      const at = new Date(S.since)
      S.delta.prompts++
      S.delta.weekdays[at.getDay()]!++
      if (at.getHours() < 5) S.delta.nightTurns++
      S.delta.days.push(dayKey(S.since))
      S.model = await readModel($)
      if (S.model) S.delta.models[S.model] = (S.delta.models[S.model] ?? 0) + 1
      await setStatus($, S.statusPath, status())
    }
    return next(e)
  }).catch(($, e, next) => next(e))

  on('tool.call', async ($, e, next) => {
    const details = toolDetails(e.tool) // only the tool's name is read, never its arguments
    await ensureStarted($, details)
    S.current = details // `since` stays: the timer counts the whole turn
    S.stats.tools++
    S.delta.tools++
    if (e.tool === 'Agent') {
      // a new subagent; only the name is compared
      S.stats.agents++
      S.delta.agents++
      S.sessionAgents++
    }
    await setStatus($, S.statusPath, status())
    return next(e)
  }).catch(($, e, next) => next(e))

  on('turn.complete', async ($, e, next) => {
    const done = await next(e)
    await ensureStarted($, 'Waiting for you')
    if (e.agentId === undefined) {
      const now = await $.clock.now()
      // Turn time counts as "hours with Claude"; one turn counts for at most 3 hours.
      if (S.current !== 'Waiting for you' && S.since) S.activeMs += Math.min(Math.max(0, now - S.since), 3 * 3_600_000)
      S.current = 'Waiting for you'
      S.since = now
      await flushTally($)
      await setStatus($, S.statusPath, status())
    }
    return done
  }).catch(($, e, next) => next(e))

  on('session.end', async ($, e, next) => {
    // After /clear the session continues: do nothing.
    if (e.reason !== 'clear') {
      S.ended = true
      S.beat?.cancel()
      if (S.started) await flushTally($)
      if (S.statusPath) await $.fs.remove(S.statusPath).catch(() => {})
    }
    return next(e)
  }).catch(($, e, next) => next(e))
}
