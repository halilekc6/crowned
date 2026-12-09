import type { EngineInterface, Register } from 'claude-code'
import { countLive, readControl, writeControl } from './control'
import { helperRelPath } from './helper-path'
import { band } from './ui'

// crowned: Discord Rich Presence voor Claude Code.
// De mod heeft geen sockets, dus hij schrijft zijn status naar een bestand in de datamap
// van de plugin; een kleine helper (dist/) leest dat en praat met Discord.
// Elke sessie heeft een eigen bestand, zodat meerdere sessies tegelijk kunnen draaien.

// PRIVACY: alleen deze vier vaste teksten mogen ooit naar de helper.
// Nooit toolnamen, argumenten, bestandsnamen, projectnamen of prompttekst.
type Details = 'Session started' | 'Thinking' | 'Working' | 'Waiting for you'

const HEARTBEAT_MS = 15_000

// Schrijft de status; een fout hier mag Claude Code nooit blokkeren.
async function setStatus($: EngineInterface, path: string | undefined, startedAt: number, details: Details) {
  if (!path) return
  try {
    await $.fs.write(path, JSON.stringify({ details, startedAt }))
  } catch (err) {
    $.ui.log(`crowned: status schrijven faalde: ${err}`, { to: 'debug' })
  }
}

// Kiest de binary voor dit platform; zie helper-path.ts voor de ondersteunde combinaties.
async function pickHelper($: EngineInterface): Promise<string | undefined> {
  const { platform } = await $.session.info()
  let arch: string | undefined
  if (platform === 'macos' || platform === 'linux') {
    arch = (await $.process.run(['uname', '-m'])).stdout.trim()
  }
  const rel = helperRelPath(platform, arch)
  return rel ? `${$.plugin.root}/${rel}` : undefined
}

// Houdt de helper in leven. De lus is het leven van het kindproces: eindigt hij, dan stopt de helper.
// Exitcode 3 = er draait al een helper (van een andere sessie); probeer later opnieuw.
async function superviseHelper($: EngineInterface, bin: string, argv: string[], isEnded: () => boolean) {
  while (!isEnded()) {
    let code: number | null = null
    try {
      const child = $.process.spawn({ argv: [bin, ...argv] })
      for await (const { text } of child) $.ui.log(`helper: ${text.trimEnd()}`, { to: 'debug' })
      code = (await child.result).code
    } catch (err) {
      $.ui.toast('crowned: de helper kon niet starten')
      $.ui.log(`crowned: spawn faalde: ${err}`, { to: 'debug' })
      return
    }
    if (isEnded()) return
    await $.clock.sleep(code === 3 ? 5_000 : code === 0 ? 2_000 : 30_000)
  }
}

// Bewaart de pauze: in $.store (over sessies heen) en in control.json (voor de helper).
async function savePause($: EngineInterface, dataDir: string | undefined, value: boolean) {
  if (dataDir) await writeControl($, dataDir, value)
  await $.store.set('paused', value).catch(() => {})
  $.ui.invalidate('ui.render')
}

export const register: Register = (on, options) => {
  const clientId = String(options.discord_client_id ?? '')
  const imageKey = String(options.large_image_key ?? '')
  let statusPath: string | undefined // gewone module-variabelen: starten opnieuw bij elke reload
  let startedAt = 0
  let current: Details = 'Session started'
  let ended = false
  let beat: { cancel: () => void } | undefined
  let dataDir: string | undefined

  on('session.start', async ($, e, next) => {
    const started = await next(e)
    const bin = await pickHelper($)
    if (!bin) {
      $.ui.toast('crowned: geen helper voor dit platform')
      return started
    }
    if (!clientId) return started

    dataDir = (await $.process.hookEnv()).CLAUDE_PLUGIN_DATA
    if (!dataDir) return started
    // De pauze blijft bewaard over sessies heen: lees hem uit $.store en geef hem aan de helper.
    const storedPause = (await $.store.get('paused').catch(() => undefined)) === true
    await writeControl($, dataDir, storedPause)
    await $.command
      .register({ name: 'presence', description: 'Pause or resume Discord presence', argumentHint: 'on|off|status' })
      .catch(() => {})
    const id = (await $.session.id()).replace(/[^A-Za-z0-9_-]/g, '')
    statusPath = `${dataDir}/session-${id}.json`
    startedAt = await $.clock.now()
    current = 'Session started'
    await setStatus($, statusPath, startedAt, current)

    // Hartslag: een bestand ouder dan 60 s telt voor de helper als een gestorven sessie.
    // Dezelfde tik leest control.json: een pauze uit een andere sessie wordt zo ook hier zichtbaar.
    const dir = dataDir
    beat = $.clock.every(HEARTBEAT_MS, async () => {
      await setStatus($, statusPath, startedAt, current)
      $.ui.invalidate('ui.render') // de band leest control.json zelf opnieuw
    })
    // Bewust niet awaiten: de lus draait door na deze hook.
    void superviseHelper($, bin, [clientId, dataDir, imageKey], () => ended).catch(() => {}) // afgebroken bij unload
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

  // De band: alleen tekenen als er een helper is (datamap bekend), en niet over een enquête heen.
  on('ui.render', { component: 'AbovePrompt' }, async ($, e, next) => {
    if (!dataDir || e.props.hasSurvey) return next(e)
    const dir = dataDir
    const { Box, Text, Button } = $.ui.resolve(e)
    const isPaused = (await readControl($, dir)) === true
    return band({ Box, Text, Button }, isPaused, async () => {
      await savePause($, dir, (await readControl($, dir)) !== true)
    })
  }).catch(($, e, next) => next(e))

  on('turn.start', async ($, e, next) => {
    current = 'Thinking'
    await setStatus($, statusPath, startedAt, current)
    return next(e)
  }).catch(($, e, next) => next(e))

  on('tool.call', async ($, e, next) => {
    current = 'Working'
    await setStatus($, statusPath, startedAt, current) // elke tool, ook Bash/Read/MCP: e wordt niet gelezen
    return next(e)
  }).catch(($, e, next) => next(e))

  on('turn.complete', async ($, e, next) => {
    const done = await next(e)
    current = 'Waiting for you'
    await setStatus($, statusPath, startedAt, current)
    return done
  }).catch(($, e, next) => next(e))

  on('session.end', async ($, e, next) => {
    // Na een /clear loopt de sessie door: dan niets doen.
    if (e.reason !== 'clear') {
      ended = true
      beat?.cancel()
      if (statusPath) await $.fs.remove(statusPath).catch(() => {})
    }
    return next(e)
  }).catch(($, e, next) => next(e))
}
