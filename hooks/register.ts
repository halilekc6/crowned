import type { EngineInterface, Register } from 'claude-code'

// Spike. $.process.spawn kan stdin maar één keer vullen (daarna wordt het gesloten),
// dus de mod schrijft de status naar een bestand dat de Rust-helper elke seconde leest.

// PRIVACY: alleen deze vier vaste teksten mogen ooit naar de helper.
// Nooit toolnamen, argumenten, bestandsnamen, projectnamen of prompttekst.
type Details = 'Session started' | 'Thinking' | 'Working' | 'Waiting for you'

// Schrijft de status als JSON; een fout hier mag Claude Code nooit blokkeren.
async function setStatus($: EngineInterface, path: string | undefined, details: Details) {
  if (!path) return
  const body = JSON.stringify({ details })
  try {
    await $.fs.write(path, body)
  } catch (err) {
    $.ui.log(`discord-presence: status schrijven faalde: ${err}`, { to: 'debug' })
  }
}

// Start de helper; de lus houdt het kindproces in leven tot de mod ontladen wordt.
async function runHelper($: EngineInterface, bin: string, argv: string[]) {
  try {
    const child = $.process.spawn({ argv: [bin, ...argv] })
    for await (const { text } of child) $.ui.log(`helper: ${text.trimEnd()}`, { to: 'debug' })
    $.ui.log('discord-presence: helper is gestopt', { to: 'debug' })
  } catch (err) {
    $.ui.toast(`discord-presence: helper starten faalde (${err}). Is hij gebouwd?`)
  }
}

export const register: Register = (on, options) => {
  const clientId = String(options.discord_client_id ?? '')
  const imageKey = String(options.large_image_key ?? '')
  const githubUrl = String(options.github_url ?? '')
  let statusPath: string | undefined // gewone module-variabele: start opnieuw bij elke reload

  on('session.start', async ($, e, next) => {
    const started = await next(e)
    if (!clientId) {
      $.ui.toast('discord-presence: geen Discord Application ID ingesteld')
      return started
    }
    const env = await $.process.hookEnv()
    statusPath = `${env.CLAUDE_PLUGIN_DATA}/status.json`
    await setStatus($, statusPath, 'Session started')

    const bin = `${$.plugin.root}/helper/target/release/discord-presence-helper`
    // Lege strings betekenen "weglaten"; de helper krijgt altijd 4 argumenten.
    void runHelper($, bin, [clientId, statusPath, imageKey, githubUrl]) // bewust niet awaiten
    return started
  })

  on('turn.start', async ($, e, next) => {
    await setStatus($, statusPath, 'Thinking')
    return next(e)
  })

  on('tool.call', async ($, e, next) => {
    await setStatus($, statusPath, 'Working') // elke tool, ook Bash/Read/MCP: e wordt niet gelezen
    return next(e)
  })

  on('turn.complete', async ($, e, next) => {
    const done = await next(e)
    await setStatus($, statusPath, 'Waiting for you')
    return done
  })
}
