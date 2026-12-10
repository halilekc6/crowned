# crowned — ontwerp v1

*Discord Rich Presence voor Claude Code. Private by design.*
Datum: 9 december 2026 · Eigenaar: Halil · Status: gebouwd, v0.1.0 uitgebracht op 10 december 2026

---

## 1. Waarom

Programmeurs tonen graag op Discord waar ze mee bezig zijn: VS Code doet dat al jaren ("Playing Visual Studio Code"). Voor Claude Code bestaan er al een paar tools, maar die werken allemaal op dezelfde manier: een npm-pakket dat je `settings.json` aanpast en een aparte daemon start. Sommige sturen ook projectnamen, tokens of stats door.

**crowned** is de eerste die als **Claude Code-mod** werkt:
- Je installeert het via `/plugin`, zonder npm en zonder Rust.
- Het kan zelf UI tekenen in Claude, zoals een pauzeknop.
- Het stuurt **niets persoonlijks** naar Discord. Dat is de kernbelofte.

**Succes:** andere geeks installeren het, zien er "Made by Halil" op staan, en de repo krijgt stars.

## 2. Doelen, niet-doelen, anti-doelen

**Doelen (v1)**
- Live status op Discord tijdens een Claude Code-sessie, in de terminal en in de Code-tab van de Desktop-app.
- Installeren met `/plugin`, zonder Rust, Node of compileren.
- Werkt op macOS (arm64 en x64), Windows (x64) en Linux (x64).
- Pauzeren en hervatten vanuit Claude zelf.
- Attributie: het robotje met "Made by Halil" en een knop naar de repo.

**Niet-doelen (v1)**
- Stats, tokens, kosten, model of leaderboards.
- Presence voor claude.ai of voor de chat-tab van Desktop (daar zijn geen mods).
- Andere AI-tools zoals Codex of Gemini CLI.

**Anti-doelen: als dit gebeurt, is het mislukt, ook al werkt het technisch**
- Er lekt ooit prompttekst, een bestandsnaam, een projectnaam, een toolnaam, een commando of een pad naar Discord, of naar een log die de gebruiker zou kunnen delen.
- De installatie vraagt Rust, Node of handwerk in `settings.json`.
- De mod vertraagt Claude Code merkbaar, of laat het crashen als Discord niet draait.

## 3. Wat Discord te zien krijgt (vast contract)

| Veld | Waarde |
|---|---|
| Appnaam (Discord-portal) | `ClaudeCode` → toont "Playing ClaudeCode" |
| `details` | precies één van: `Session started`, `Thinking`, `Working`, `Waiting for you` |
| `state` | `Claude Code` (vaste tekst in de helper) |
| `timestamps.start` | het begin van de sessie |
| `assets.large_image` | `mascot_pixel` (standaard-app) of de eigen key van de gebruiker |
| `assets.large_text` | `Made by Halil` |
| `buttons` | één knop: `Get crowned` → `https://github.com/halilekc6/crowned` |

Er is niets anders. Dat wordt op **twee plaatsen** afgedwongen, zoals in de spike:
1. **De mod:** een TypeScript-type met alleen de vier teksten. De tool-hook leest het event niet.
2. **De helper:** een whitelist op `details`, en `state`, `large_text` en de knop staan vast in de code.

Event-mapping: `session.start` → Session started · `turn.start` → Thinking · `tool.call` → Working (elke tool, ook MCP) · `turn.complete` → Waiting for you · sessie-einde → helper stopt, en Discord wist de status.

## 4. Gekozen aanpak

| Aanpak | Hoe | Waarom wel/niet |
|---|---|---|
| **A. Mod + native helper** ✅ gekozen | De mod (TS) reageert op events en tekent UI. Hij start met `$.process.spawn` een kleine Rust-helper die de Discord-socket openhoudt. | Een mod-runtime heeft geen Node en geen sockets, dus een helper is nodig. De spike bewijst dat het werkt. Uniek t.o.v. de bestaande tools. |
| B. Klassieke settings-hooks + npm-daemon | Wat claude-rpc en co. doen. | Werkt, maar bestaat al vier keer. Vraagt Node en handwerk. Geen eigen UI. |
| C. Pure mod zonder helper | Alles in de mod. | Kan niet: geen `net` en geen sockets in de mod-runtime. |

Communicatie tussen mod en helper: zoals in de spike, via een **statusbestand** (`$.fs.write`) dat de helper elke seconde leest. Dat bestand bevat alleen `{"details": "<een van de vier>"}`.

## 5. Onderdelen

### 5.1 De helper (Rust, `helper/`)
- Alleen `std` en `serde_json`.
- **Socket zoeken:**
  - macOS/Linux: `$XDG_RUNTIME_DIR`, `$TMPDIR`, `$TMP`, `$TEMP`, `/tmp`.
  - Linux: ook de submappen `app/com.discordapp.Discord/` en `snap.discord/`.
  - Windows: `\\.\pipe\discord-ipc-0` t.e.m. `-9`.
- **Protocol:**
  - Elk frame is opcode (u32 LE) + lengte (u32 LE) + JSON.
  - Eerst een handshake op opcode 0, daarna `SET_ACTIVITY` op opcode 1, met de `pid` van de helper.
- **Levendigheid:**
  - Elke seconde een non-blocking read.
  - PING wordt beantwoord met PONG.
  - Bij EOF, CLOSE of een fout: opnieuw verbinden en de laatste status opnieuw zetten.
  - Draait Discord niet, dan om de 5 s opnieuw proberen, stil.
- **Logs:**
  - Alleen `verbonden`, `verbinding verloren (<reden>)`, `SET_ACTIVITY ok` en opcode-nummers.
  - Nooit de inhoud van frames of het handshake-antwoord.
- **Stopt** zodra de mod stopt (stdin/EOF of het afsluiten van de spawn-lus) en verwijdert zijn statusbestand niet zelf.

### 5.2 De mod (`hooks/register.ts`)
- Hooks: `session.start`, `turn.start`, `tool.call`, `turn.complete`, plus een command en een render-hook voor de UI.
- **Helper kiezen:** de mod kiest de binary voor het platform en de architectuur uit `dist/<os>-<arch>/`. Ontbreekt die, dan toont hij één toast: "crowned: no helper for this platform", en doet verder niets.
- **Faalt nooit hard:** elke hook heeft een `.catch` en geeft altijd `next(e)` terug. Een kapotte helper of een ontbrekende Discord mag een sessie nooit blokkeren.
- **userConfig** (alles optioneel):
  - `discord_client_id`: standaard Halils app (`1580176540438765642`).
  - `large_image_key`: standaard `mascot_pixel`.
  - Wie een eigen ID instelt, gebruikt zijn eigen asset-key. De knop en "Made by Halil" blijven.

### 5.3 Pauzeren
- Commando: `/presence on`, `/presence off` en `/presence status`.
- *(Geschrapt na v1-test:* het `AbovePrompt`-element met een pauzeknop is weggehaald; de mod laat het scherm met rust en pauzeren gaat alleen via `/presence`.)
- **Pauze = verbinding sluiten.** De helper verbreekt de socket, en Discord wist de status meteen. Dat is betrouwbaarder dan een lege activity.
- De keuze blijft bewaard over sessies heen, in `$.store`.

### 5.4 Distributie
- Een publieke repo `halilekc6/crowned`, die ook een **eigen marketplace** is (`.claude-plugin/marketplace.json`).
- Installeren gaat dan zo:
  ```
  /plugin marketplace add halilekc6/crowned
  /plugin install crowned@crowned
  ```
- **Binaries:**
  - Een GitHub Action bouwt bij elke tag `v*` de helper voor `darwin-arm64`, `darwin-x64`, `windows-x64` en `linux-x64`, en zet ze in `dist/`.
  - De marketplace wijst naar die tag. Op macOS signeert de linker ad-hoc, en wie via git installeert, krijgt geen quarantaine-vlag.
- **Later:** indienen bij Anthropics plugin-directory. De pluginnaam `crowned` voldoet aan de naamregel: hij begint niet met `claude-`.

### 5.5 README
- Een GIF van de kaart terwijl hij wisselt.
- De privacybelofte bovenaan, met de lijst uit §3 ("dit is alles wat Discord ooit ziet").
- Installatie in twee regels, hoe je pauzeert, en hoe je een eigen app-ID instelt.
- Het verschil met de bestaande tools, in één zin.

## 6. Testen
- **Helper:** `cargo test`. De framing-encoder/decoder, en een nep-Discord op een lokale socket voor:
  - handshake en SET_ACTIVITY;
  - herverbinding na een CLOSE;
  - PING/PONG;
  - de whitelist: elke tekst buiten de vier wordt genegeerd.
- **Mod:** `claude plugin test`.
  - Een `tool.call` met een gevoelig argument levert alleen `Working` op in het statusbestand.
  - `/presence off` stopt de verbinding.
  - De mod gaat niet stuk als de helper ontbreekt.
- **Handmatig:** de echte Discord op macOS, en minstens één run op Windows (in een VM of bij een vriend).

## 7. Bekende beperkingen (v1)
- **Twee Claude Code-sessies tegelijk:** er draait één helper per computer die alle sessies samenvoegt (voorrang Working > Thinking > Waiting for you > Session started). Sluit de sessie die de helper startte, dan kan de status een paar seconden verdwijnen tot een andere sessie een nieuwe helper start. Staat in de README.
- Je ziet je eigen knop niet op je profiel. Dat is Discord-gedrag en staat in de README.
- De appnaam `ClaudeCode` is beschrijvend. Vraagt Discord of Anthropic om iets anders, dan verandert enkel de naam in het portal (bv. `Crowned`), zonder een codewijziging.

## 8. Wat beslist is en door wie
- **Door Halil:** de aanpak (mod + helper), de projectnaam `crowned`, de appnaam `ClaudeCode`, alleen Engelse teksten, niets persoonlijks naar Discord, en het robotje met "Made by Halil".
- **Voorstellen van Claude, nog te bevestigen:** de knoptekst `Get crowned`, `/presence` als commandonaam, pauze = verbinding sluiten, het statusbestand als kanaal, de distributie via een eigen marketplace met binaries per tag, en de beperking bij twee sessies.
- **Over te laten aan de bouwer:** hoe de mod het pad van zijn plugin-map bepaalt (zie de types van de build), en de structuur van de workflow.
