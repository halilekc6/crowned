import { expect, test } from 'claude-code/testing'
import { mockEngine } from './mock-engine'

const START = { cwd: '/x', surface: 'terminal', isInteractive: true } as const
const BAND = {
  component: 'AbovePrompt',
  props: { hasSurvey: false, isCollapsed: false, isWorking: false, maxRows: 5, bodyColumns: 80, view: {} },
} as const

// Geen band: crowned tekent niets boven de prompt, live of gepauzeerd, op beide oppervlakken.
for (const surface of ['terminal', 'desktop'] as const) {
  test(`crowned draws no band on ${surface}`, async ($, on) => {
    mockEngine(on)
    await $.session.start(START)

    const ui = await $.ui.mount({ plugin: 'crowned', surface, ...BAND } as any)
    expect(await ui.find({ type: 'Text', text: /Discord/ }), 'no band while live').toBeUndefined()
    await ui.unmount()

    await $.command.run({ command: 'presence', args: 'off' })
    const again = await $.ui.mount({ plugin: 'crowned', surface, ...BAND } as any)
    expect(await again.find({ type: 'Text', text: /Discord/ }), 'no band while paused').toBeUndefined()
    await again.unmount()
  })
}
