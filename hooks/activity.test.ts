// @ts-ignore bun:test has no type declarations in this tsconfig (run with: bun test hooks/activity.test.ts)
import { expect, test } from 'bun:test'
import { modelLabel, toolDetails } from './activity'

test('tool names map to fixed categories', () => {
  const table: Record<string, string[]> = {
    'Writing code': ['Edit', 'Write', 'MultiEdit', 'NotebookEdit'],
    'Reading code': ['Read', 'Glob', 'Grep', 'LS', 'NotebookRead'],
    'Running commands': ['Bash', 'PowerShell', 'BashOutput', 'KillShell', 'KillBash', 'Monitor'],
    'Browsing the web': ['WebSearch', 'WebFetch'],
    'Running agents': ['Agent', 'Task', 'SendMessage'],
    Planning: ['TodoWrite', 'TaskCreate', 'TaskUpdate', 'TaskList', 'TaskGet', 'EnterPlanMode', 'ExitPlanMode'],
    'Using a skill': ['Skill'],
  }
  for (const [category, tools] of Object.entries(table)) {
    for (const t of tools) expect(toolDetails(t)).toBe(category as never)
  }
})

test('unknown tools fall back to Using tools', () => {
  for (const t of ['mcp__x__y', 'Whatever', '', 'bash', 'toString', '__proto__', 'constructor']) {
    expect(toolDetails(t)).toBe('Using tools')
  }
})

test('modelLabel', () => {
  expect(modelLabel('claude-opus-5-5')).toBe('Opus 5.5')
  expect(modelLabel('Opus 5.5')).toBe('Opus 5.5')
  expect(modelLabel('claude-sonnet-5-5[1m]')).toBe('Sonnet 5.5')
  expect(modelLabel('claude-haiku-4-5-20251001')).toBe('Haiku 4.5')
  expect(modelLabel('claude-sonnet-5')).toBe('Sonnet 5')
  expect(modelLabel('claude-fable-5')).toBe('Fable 5')
  expect(modelLabel('gpt-5')).toBeUndefined()
  expect(modelLabel('')).toBeUndefined()
})
