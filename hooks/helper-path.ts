// Kiest de helper-binary (relatief aan de pluginmap) voor een platform en architectuur.
// `arch` is de uitvoer van `uname -m`; Windows heeft die niet en krijgt altijd x64
// (Windows op ARM voert x64-programma's uit via emulatie).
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
      return undefined // wsl en unknown: de Discord-socket van Windows is niet bereikbaar
  }
}
