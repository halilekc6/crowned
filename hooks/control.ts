import type { EngineInterface } from 'claude-code'

// De pauze leeft op twee plaatsen: $.store (blijft over sessies heen, de mod leest het bij de start)
// en control.json in de datamap (de helper leest het). Alleen {"paused":true|false} gaat erin.

const LIVE_MS = 60_000 // zelfde grens als de helper: een sessiebestand ouder dan 60 s telt niet

export async function writeControl($: EngineInterface, dataDir: string, paused: boolean) {
  try {
    await $.fs.write(`${dataDir}/control.json`, JSON.stringify({ paused }))
  } catch (err) {
    $.ui.log(`crowned: control.json schrijven faalde: ${err}`, { to: 'debug' })
  }
}

// De pauze zoals een andere sessie hem in control.json zette; undefined als het bestand ontbreekt of kapot is.
export async function readControl($: EngineInterface, dataDir: string): Promise<boolean | undefined> {
  try {
    const raw = await $.fs.read(`${dataDir}/control.json`)
    const v = JSON.parse(typeof raw === 'string' ? raw : '')
    return typeof v?.paused === 'boolean' ? v.paused : undefined
  } catch {
    return undefined
  }
}

// Het aantal levende sessies, voor `/presence status`.
export async function countLive($: EngineInterface, dataDir: string): Promise<number> {
  try {
    const now = await $.clock.now()
    const entries = await $.fs.list(dataDir)
    return entries.filter(
      f => f.kind === 'file' && f.name.startsWith('session-') && f.name.endsWith('.json') && now - f.mtimeMs < LIVE_MS,
    ).length
  } catch {
    return 0
  }
}
