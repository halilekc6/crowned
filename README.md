# crowned 👑

**Flex your Claude Code sessions on Discord. Leak nothing.**

An animated robot on your Discord profile that shows what Claude is doing right now (thinking, writing code, running agents), plus streaks, crowns to unlock and a yearly **Wrapped** card. Nothing private ever leaves your machine, and you can check that yourself.

![The crowned activity card on Discord: "Playing ClaudeCode", a status line, the mascot and a "Get crowned" button](docs/card.png)

## Install (30 seconds)

```
/plugin marketplace add halilekc6/crowned
/plugin install crowned@crowned
```

That's it: no Node, no Rust and no `settings.json` editing. The helper ships prebuilt for macOS (arm64, x64), Windows (x64) and Linux (x64). The Discord desktop app must be running. crowned works in the terminal and in the Code tab of the Claude desktop app.

## What you get

- **A live, animated status**: one animated robot per activity (`Thinking`, `Writing code`, `Reading code`, `Running commands`, `Browsing the web`, `Running agents`, `Planning`, ...), a timer for how long you've been at it today (it survives prompts, new sessions and restarts), your model (`Opus 5.5`) and session counts.
- **Streaks and crowns 👑**: work with Claude Code on consecutive days and a flame badge with your streak appears on your card. Unlock 8 crowns (Night Owl, Marathon, Agent Commander, Thousand Prompts, ...) and your rarest one shows as the badge. `/presence crowns` lists them.
- **Claude Code Wrapped**: `/presence wrapped` shows your year in numbers and saves a pixel-art card to your Downloads folder, ready to post. It is drawn on your computer; nothing is uploaded.
- **Your own button** (optional): add a second button such as "Watch on Twitch" or "My portfolio" next to `Get crowned`.
- **Stream-safe**: `/presence off` hides everything instantly and stays off across sessions.

![A sample Claude Code Wrapped card: prompts, tool calls, subagents, sessions, hours, active days, day streak, longest session, favourite model and crowns](docs/wrapped-sample.png)

## Private by design, and provably so

This is everything Discord ever sees:

| Field | Value |
|---|---|
| `details` | exactly one of 11 texts: `Session started`, `Thinking`, `Waiting for you`, `Writing code`, `Reading code`, `Running commands`, `Browsing the web`, `Running agents`, `Planning`, `Using a skill`, `Using tools`. The category comes from the tool's name only, never its arguments; unknown tools (including MCP tools) show `Using tools` |
| `state` | `Claude Code`, or `Claude Code · <model>`, e.g. `Claude Code · Opus 5.5` (Opus, Sonnet, Haiku, Fable and Mythos only). With session stats: `<model> · 12 prompts · 48 tools · 3 agents` (numbers only) |
| elapsed timer | how long you've been working today: kept through prompts, new sessions and restarts; a new day starts after 4 hours without Claude Code. With `timer` set to `turn`: the current turn only |
| large image | a fixed animated robot per status (from this repo's `assets/presence/`), hover text `Made by Halil`, plus the session length with stats on |
| small image | with crowns on: a fixed badge from this repo's `assets/crowns/`, hover text `👑 7-day streak` or a crown name such as `👑 Night Owl` |
| party | with 2 or more live sessions, the count, e.g. `(2 of 2)` |
| buttons | `Get crowned` (links here), plus your own second button if you set one |

No prompts, file names, project names, paths, tool names, commands or tokens, ever.

This is enforced twice. The mod can only produce those values (it is typed that way), and the Rust helper re-validates every field against fixed lists and limits before sending, dropping anything else. Your tally for streaks, crowns and Wrapped (counts, dates and model labels only) stays in Claude Code's local plugin storage.

**Check it yourself:** `/presence preview` prints exactly what Discord gets from your session right now.

## How crowned compares

| | crowned | npm-based presence tools |
|---|---|---|
| Install | 2 slash commands (a native Claude Code plugin) | `npx …` or `npm i -g`, often editing `~/.claude/settings.json` |
| Needs Node.js | no | yes |
| Project name or token usage on your profile | never, by construction | often shown as a feature |
| Shows you the exact payload | `/presence preview` | – |
| Animated status art | one robot per activity | mostly static |
| Streaks, crowns, Wrapped card | yes, computed locally | – |
| Claude desktop app (Code tab) | yes | varies |

Some people *want* their project name on their profile, and other tools are a good fit for that. crowned is for everyone who doesn't.

## Commands

```
/presence preview    what Discord gets right now
/presence crowns     your crowns and current streak
/presence wrapped    your year in Claude Code, plus a shareable card
/presence off        hide your status (persists, handy for streaming)
/presence on         show it again
/presence status     live or paused, and how many sessions are active
```

## Settings

Set these in the plugin's configuration (the prompt when you enable the plugin, or the plugin's settings afterwards):

| Setting | Default | What it does |
|---|---|---|
| `show_session_stats` | on | prompt, tool and agent counts on your card, session length on hover |
| `timer` | `today` | `today`: the timer counts your whole working day; `turn`: only the current prompt |
| `show_crowns` | on | the streak or crown badge |
| `button_label`, `button_url` | empty | an optional second button (up to 32 characters, `https://` links only) |
| `discord_client_id`, `large_image_key` | the crowned app | use your own Discord app (see below) |

### Use your own Discord app

1. Create an application in the [Discord Developer Portal](https://discord.com/developers/applications). Its name is what shows as "Playing ...".
2. Under Rich Presence, upload an art asset and note its key.
3. Set `discord_client_id` to the application ID and `large_image_key` to the asset key.

The `Get crowned` button and `Made by Halil` hover text stay as they are. With your own key, your image is shown as is instead of the animated robot.

## Several sessions

Multiple sessions at once are merged into one status. A session counts as alive while its status file was touched in the last 60 seconds (heartbeat every 15 s). The shown session is the highest-priority one: any work category > `Thinking` > `Waiting for you` > `Session started`; ties go to the most recent phase. Streaks, crowns and Wrapped add up across all your sessions.

## How it works

The mod reacts to session, turn and tool events and writes a tiny status file in the plugin's data directory. A small Rust helper (no dependencies beyond `serde_json`) reads it and keeps the Discord IPC socket open (a Unix socket, or a named pipe on Windows). The same helper draws the Wrapped card with its own tiny PNG encoder. If Discord is not running, the helper retries quietly and Claude Code is never blocked.

## Known limitations

- You don't see your own buttons on your own profile. That is Discord behaviour; other people do.
- WSL is not supported (the Windows Discord pipe is not reachable from there).
- Streaks, crowns and Wrapped count from the moment you install v0.4. They are per computer.
- When the session that started the active helper closes, the status can disappear for a few seconds until another session takes over.
- Claude.ai and the desktop chat tab are not supported, as there are no mods there.

## Building from source

```
cd helper
cargo build --release
cargo test
```

`CROWNED_WRITE_ASSETS=1 cargo test write_assets` redraws the badge images in `assets/crowns/` and the sample card.
`CROWNED_WRITE_MASCOT=<dir> cargo test mascot` draws the pixel mascot (one animation per status) and a contact sheet into `<dir>`; copy the GIFs to `assets/presence/`.

## License

MIT, (c) 2026 Halil. See [LICENSE](LICENSE).

---

Made by Halil. If crowned made your profile look better, a ⭐ helps others find it.
