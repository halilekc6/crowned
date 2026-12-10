# crowned

Discord Rich Presence for Claude Code. Private by design.

![The crowned activity card on Discord: "Playing ClaudeCode", a status line, the mascot and a "Get crowned" button](docs/card.png)

## This is everything Discord ever sees

| Field | Value |
|---|---|
| `details` | exactly one of 11 texts: `Session started`, `Thinking`, `Waiting for you`, `Writing code`, `Reading code`, `Running commands`, `Browsing the web`, `Running agents`, `Planning`, `Using a skill`, `Using tools`. The work category is derived from the tool's name only, never its arguments; unknown tools (including MCP tools) show `Using tools` |
| `state` | `Claude Code`, or `Claude Code · <model family and version>`, e.g. `Claude Code · Opus 5.5` (only for Opus, Sonnet, Haiku, Fable and Mythos) |
| elapsed timer | time spent on the current turn, or time waiting for you |
| large image | the crowned mascot, hover text `Made by Halil` |
| button | one: `Get crowned`, linking to this repo |

Nothing else. No prompts, file names, project names, paths, tool names, commands, tokens or stats.

This is enforced twice: the mod can only produce those texts and model labels (it is typed that way), and the helper re-validates `details` and the model against fixed lists, dropping anything else. The tool hook only reads the tool's name, never its arguments, and the logs contain only fixed lines.

## Install

```
/plugin marketplace add halilekc6/crowned
/plugin install crowned@crowned
```

No Node, no Rust, no `settings.json` editing. The helper ships prebuilt for macOS (arm64, x64), Windows (x64) and Linux (x64, musl). The Discord desktop app must be running.

crowned works in the terminal and in the Code tab of the Claude desktop app.

## Several sessions

Multiple sessions at once are merged into one status. A session counts as alive while its status file was touched in the last 60 seconds (the mod writes a heartbeat every 15 s). The session shown is the highest-priority one among live sessions: any work category (`Writing code`, `Reading code`, ...) > `Thinking` > `Waiting for you` > `Session started`; ties go to the session whose current phase started most recently. Its text, timer and model are what Discord shows.

## Pause

```
/presence off
/presence on
/presence status
```

Pausing closes the connection to Discord, so the status clears immediately. The choice persists across sessions. `/presence status` shows whether presence is live or paused and how many sessions are active.

## Use your own Discord app

Set `discord_client_id` and `large_image_key` in the plugin's config (the userConfig prompt when you enable the plugin, or the plugin's configuration afterwards):

1. Create an application in the [Discord Developer Portal](https://discord.com/developers/applications). Its name is what shows as "Playing ...".
2. Under Rich Presence, upload an art asset and note its key.
3. Set `discord_client_id` to the application ID and `large_image_key` to the asset key.

The button and `Made by Halil` hover text stay as they are. Defaults are the crowned app and `mascot_pixel`.

## How it works

The mod reacts to session, turn and tool events and writes a tiny status file in the plugin's data directory. A small Rust helper reads it and keeps the Discord IPC socket (a Unix socket, or a named pipe on Windows) open. The mod has no sockets itself, hence the helper. If Discord is not running, the helper retries quietly and Claude Code is never blocked.

## How is this different

Other Claude Code presence tools are npm daemons that edit `settings.json` and often send project names or tokens; crowned installs as a plugin and sends nothing personal.

## Known limitations

- You don't see your own button on your own profile. That is Discord behaviour; other people do.
- WSL is not supported (the Windows Discord pipe is not reachable from there).
- Each session may start its own helper, but only one runs at a time. When the session that started the active helper closes, the status can disappear for a few seconds until another session takes over.
- Claude.ai and the desktop chat tab are not supported, as there are no mods there.

## Building from source

```
cd helper
cargo build --release
cargo test
```

## License

MIT, (c) 2026 Halil. See [LICENSE](LICENSE).

---

Made by Halil.
