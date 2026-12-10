// Picks the helper binary (relative to the plugin directory) for a platform and architecture.
// `arch` is the output of `uname -m`; Windows has none and always gets x64
// (Windows on ARM runs x64 programs through emulation).
export function helperRelPath(platform: string | undefined, arch: string | undefined): string | undefined {
  switch (platform) {
    case 'macos':
      if (arch === 'arm64') return 'dist/darwin-arm64/crowned-helper'
      if (arch === 'x86_64') return 'dist/darwin-x64/crowned-helper'
      return undefined
    case 'linux':
      return arch === 'x86_64' ? 'dist/linux-x64/crowned-helper' : undefined
    case 'windows':
      return 'dist/windows-x64/crowned-helper.exe'
    default:
      return undefined // wsl and unknown: the Windows Discord socket is not reachable
  }
}
