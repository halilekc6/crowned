import { expect, test } from 'claude-code/testing'
import { mockEngine } from './mock-engine'

const START = { cwd: '/x', surface: 'terminal', isInteractive: true } as const
const BAND = {
  component: 'AbovePrompt',
  props: { hasSurvey: false, isCollapsed: false, isWorking: false, maxRows: 5, bodyColumns: 80, view: {} },
} as const

// De band toont de stand en een knop om te wisselen, op beide oppervlakken.
for (const surface of ['terminal', 'desktop'] as const) {
  test(`the band shows the state and the button toggles it on ${surface}`, async ($, on) => {
    const { writes, stored } = mockEngine(on)
    await $.session.start(START)

    const ui = await $.ui.mount({ plugin: 'crowned', surface, ...BAND } as any)
    const first = await ui.find({ type: 'Text', text: /Discord: live/ })
    expect(first, 'band shows live first').toBeDefined()

    await ui.press({ key: 'toggle' })
    expect(stored.paused).toBe(true)
    const control = writes.filter(w => w.path === '/data/control.json')
    expect(control[control.length - 1]!.text).toContain('"paused":true')
    await ui.unmount()

    const again = await $.ui.mount({ plugin: 'crowned', surface, ...BAND } as any)
    expect(await again.find({ type: 'Text', text: /Discord: paused/ }), 'band shows paused after toggle').toBeDefined()
    await again.unmount()
  })
}
