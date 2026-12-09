import { expect, test } from 'claude-code/testing'
import { helperRelPath } from './helper-path'

test('picks the right binary for each supported platform', async () => {
  expect(helperRelPath('macos', 'arm64')).toBe('dist/darwin-arm64/crowned-helper')
  expect(helperRelPath('macos', 'x86_64')).toBe('dist/darwin-x64/crowned-helper')
  expect(helperRelPath('linux', 'x86_64')).toBe('dist/linux-x64/crowned-helper')
  expect(helperRelPath('windows', undefined)).toBe('dist/windows-x64/crowned-helper.exe')
})

test('returns undefined for unsupported platforms and architectures', async () => {
  expect(helperRelPath('wsl', 'x86_64')).toBeUndefined()
  expect(helperRelPath('unknown', 'x86_64')).toBeUndefined()
  expect(helperRelPath(undefined, 'x86_64')).toBeUndefined()
  expect(helperRelPath('linux', 'aarch64')).toBeUndefined()
  expect(helperRelPath('macos', 'ppc')).toBeUndefined()
})
