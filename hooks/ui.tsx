// De band boven de prompt: de stand van Discord en een knop om te wisselen.
// De elementen komen uit de tabel van het oppervlak (`$.ui.resolve(e)`), dus dit werkt in
// de terminal en in de Desktop-app. Er staat alleen vaste tekst in: geen sessie-inhoud.
export function band(
  el: { Box: any; Text: any; Button: any },
  paused: boolean,
  onToggle: () => Promise<void>,
) {
  const { Box, Text, Button } = el
  return (
    <Box flexDirection="row" gap={1}>
      <Text dimColor={paused}>{paused ? '○ Discord: paused' : '● Discord: live'}</Text>
      <Button key="toggle" onPress={onToggle}>
        {paused ? 'resume' : 'pause'}
      </Button>
    </Box>
  )
}
