# crowned: positioning, differentiation and outreach plan

Status: draft, December 2026. Not committed.

---

## 1. The problem with the current pitch

Right now crowned sells itself on **"Private by design."** That's true and it matters. But privacy is a reason to *trust* a tool, not a reason to *want* it. People install a Discord status for one reason: **to show off**. They want friends to see them shipping with Claude.

So the pitch should run in this order:

1. **Show off**: a living, animated card that makes your profile look alive while Claude works.
2. **Zero effort**: two slash commands, no npm, no `settings.json` editing.
3. **Zero risk**: it physically can't leak your code, project names or tokens, and you can check that yourself with `/presence preview`.

**New one-liner (pick one):**

- "Flex your Claude Code sessions on Discord. Leak nothing."
- "Your Claude Code status, animated, on Discord. Nothing private ever leaves your machine."
- "Get crowned: a Discord status for Claude Code that can't leak your code."

Use the third one for Hacker News or other technical audiences, and the first one for Reddit, X and Discord.

---

## 2. The competitors

| Tool | Install | What it sends | Notes |
|---|---|---|---|
| **claude-rpc** (rar-file) | `npx claude-rpc setup`, a daemon | model, **project name**, **token counts**, lifetime stats | strongest feature list; reports "anonymous totals" by default according to one listing |
| **claude-code-discord-status** (BrunoJurkovic) | `npx … setup`, writes hooks into `~/.claude/settings.json` and registers an MCP server | activity | touches your global config |
| **vibecoder-discord-presence** | `npm i -g` | activity, themeable | about 140 weekly downloads; also markets itself as "privacy-first" |
| **clawd-presence** | plugin, Windows only | activity | Windows only |
| **crowned** | `/plugin install`, prebuilt Rust helper on all 3 operating systems | 11 fixed texts, a model label, optional counts | typed allowlist, checked twice, verifiable with `/presence preview` |

**Before publishing anything that names a competitor**, open their README and check what they actually send today. The current README line "often send project names or tokens" is risky: for claude-rpc, showing the project and tokens is a *feature* they advertise, not a leak. Say it neutrally instead: "Other tools show your project name and token usage. crowned never does, by construction."

**The real moat** is not just "privacy" (vibecoder also claims that). It's three things nobody else has together:

1. **Provable privacy.** The allowlist is enforced in the type system and again in the Rust helper. `/presence preview` shows the exact payload. No one else lets you audit it from inside the tool.
2. **Native plugin install.** No Node and no config edits, and it works in the desktop app's Code tab too.
3. **A character.** The animated robot per status gives crowned a face. The competitors are text cards.

---

## 3. New ideas to stand apart (ranked by impact against effort)

All of these keep the rule that Discord only sees fixed texts, numbers and fixed images.

### A. "Claude Code Wrapped": `/presence wrapped` (do this first, it's December)

The mod already counts prompts, tools and agents per session. Keep a **local-only** yearly tally (sessions, hours, prompts, tool calls, agents, longest session, busiest day, favourite model) and render it into a **shareable PNG card** on disk with the robot on it.

- Nothing gets uploaded. The user chooses to post it.
- Every shared card has "crowned" and the install command on it. That makes it a **viral loop that costs no privacy**.
- Timing: people post their year-end recaps all through late December and early January. If you ship it before about 28 December, you ride that wave.

### B. Crowns (achievements) and streaks

The name is "crowned", so make it literal. Unlock local achievements, for example:

- `First Crown`: your first session
- `Agent Commander`: 10 subagents in one session
- `Marathon`: a 4-hour session
- `Night Owl`: working after 02:00
- `Streak 7`: 7 days in a row

Show the current one as a **small image** (Rich Presence `small_image` plus hover text, for example "👑 7-day streak"). It's a fixed set of images and texts, so the privacy model stays intact. This gives people a reason to keep it installed and to talk about it ("I just got Agent Commander").

### C. A second, user-defined button

Let the user add an optional second button, such as "Watch on Twitch" or "My portfolio", with a URL they set in userConfig. The helper only accepts `https://` URLs. Streamers and portfolio builders are the people who care most about Discord presence, and right now crowned gives them nothing to promote themselves with.

### D. Robot skins

Ship 2 or 3 extra skin packs, chosen with a `skin` value in userConfig: classic, gold (crowned), and a dark/terminal skin. Later, accept community skins through pull requests. Each new skin is a reason to post again, and contributors become promoters.

### E. Auto stream-safe mode

`/presence off` already exists. Add an option that pauses automatically when OBS or Streamlabs is running. It's small, but it matters a lot to the streamer audience, and no competitor has it.

### F. Later: other agents

The same hooks-plus-helper design could support other coding CLIs that have hooks. That's a bigger market but a blurrier identity. Only do it once the Claude Code version has traction.

**What to skip:** leaderboards or any server backend. They would break the "nothing leaves your machine" story, which is the brand.

---

## 4. Product fixes that help conversion

- **README hero:** put an animated GIF of the card cycling through statuses (Thinking, Writing code, Running agents) at the very top, above the table. The static `card.png` undersells the animation, which is the best feature.
- **Reorder the README:** hero GIF, then the one-liner, then the 2-line install, then "Check it yourself", and the privacy table after that. Today the privacy table comes before the install.
- **Fair comparison table** (section 2, after you check it) in place of the one-sentence "How is this different".
- **The "Get crowned" button is your biggest ad.** Every user's profile advertises crowned. Point it at a tiny landing page (GitHub Pages) with the GIF and a copy button for the install command, instead of the raw repo. Then watch GitHub Insights, Traffic, Referring sites to see if it works.
- **Repo topics:** add `claude-code`, `claude-code-plugin`, `discord-rpc`, `anthropic` so GitHub search finds it.
- **Social preview image:** set one in the repo settings so links on X, Reddit and Discord show the card instead of a blank preview.

---

## 5. Outreach plan

Go one channel at a time, not all on the same day, so you can reply to every comment.

| Week | Channel | Angle | Asset |
|---|---|---|---|
| 1 | Plugin directories: claudepluginhub, any official Claude Code plugin directory, `awesome-claude-code` lists (open a PR) | listing | one-liner + GIF |
| 1 | r/ClaudeAI, r/ClaudeCode | "I made my Discord show what Claude is doing, and it can't leak anything" | GIF + 2-line install |
| 2 | Show HN | technical: typed allowlist, Rust helper, IPC over Unix socket or named pipe, validated twice | the post below |
| 2 | dev.to / Hashnode article | "How I built a Discord Rich Presence that can't leak your code" (architecture plus privacy proof) | diagram + code snippets |
| 2–3 | X / Bluesky | short clip of the robot changing status live | 10-second screen recording |
| 3 | Claude / Anthropic community Discord, #showcase-type channel | "show your crown" | GIF |
| Late December | Everywhere | **Claude Code Wrapped** launch (idea A) | the generated card itself |

**Rules:**
- Reply to every comment in the first 2 hours. That's what keeps a post on the front page.
- Never post the same text twice. Write each post for its community.
- Respect self-promotion rules in each subreddit and Discord server. Read them first.

---

## 6. Ready-to-adapt copy

### Show HN

**Title:** Show HN: crowned – Discord Rich Presence for Claude Code that can't leak your code

**First comment:**
> I wanted my Discord to show when Claude Code is working, but the existing tools send project names and token counts, and most install through npm and edit `~/.claude/settings.json`.
>
> crowned is a Claude Code plugin. A mod turns session/tool events into one of 11 fixed status texts (only from the tool's *name*, never its arguments). A small Rust helper holds the Discord IPC socket and validates every field again against a fixed allowlist before sending. `/presence preview` prints the exact payload Discord receives.
>
> Install is two slash commands, with prebuilt binaries for macOS, Linux and Windows. MIT. Feedback on the threat model is very welcome.

### Reddit (r/ClaudeAI)

**Title:** I made my Discord status show what Claude Code is doing, with an animated robot per status

> Thinking, Writing code, Running agents… my friends can now see when Claude is cooking 👑
>
> Two commands to install:
> `/plugin marketplace add halilekc6/crowned`
> `/plugin install crowned@crowned`
>
> It never sends file names, project names, prompts or tokens: only 11 fixed status texts. Run `/presence preview` to see exactly what Discord gets. Open source (MIT).

### X / Bluesky

> My Discord now shows what Claude Code is doing, live 👑
>
> 🤖 animated robot per status
> 🔒 never sends your code, files or project names
> ⚡ 2-command install, no npm
>
> github.com/halilekc6/crowned

---

## 7. What to measure

- GitHub stars and unique visitors per week (Insights, Traffic)
- Referring sites, to see which channel works
- Clicks from the "Get crowned" button, if you add the landing page
- Issues and pull requests from strangers, the best sign of real adoption

**Suggested order of work:** README hero GIF and reorder, then repo topics and social preview, then directory listings, then Reddit, then **Wrapped** (aim for before 28 December), then Show HN, then crowns and streaks.

---

## 8. v0.4 launch kit (crowns, streaks, Wrapped)

v0.4 makes the differentiation features real: streak and crown badges on the card, `/presence wrapped` with a pixel-art card, and an optional second button. Use these alongside the posts in section 6.

**Assets in the repo:**
- `docs/wrapped-sample.png`: a sample Wrapped card (1200x675, sized for X, Reddit and Discord). Post your *own* card once you have a few days of data. It's more honest and more fun.
- `assets/crowns/*.png`: the six badge images.
- `docs/index.html`: the landing page (GitHub Pages from `main` / `docs`).

### Wrapped post (X / Bluesky), late December

> My 2026 in Claude Code 👑
>
> [your card]
>
> Made with /presence wrapped in crowned. It's drawn on your own computer, nothing is uploaded.
> github.com/halilekc6/crowned

### Reddit (r/ClaudeAI), Wrapped angle

**Title:** I built "Claude Code Wrapped": your year in prompts, tool calls and subagents, as a pixel card

> Type `/presence wrapped` and you get your year in numbers plus a card in your Downloads folder. It also adds day streaks and 8 unlockable crowns to your Discord status (Night Owl, Marathon, Agent Commander…).
>
> Everything is counted locally: Discord only gets a streak number or crown badge, and `/presence preview` shows the exact payload.

### Discord community post

> 🔥 Day streaks for Claude Code: keep coding with Claude every day and your Discord card shows the flame. Who has the longest streak here? `/presence crowns` to check yours.

### Show HN, extra line for the first comment

> v0.4 adds streaks, crowns and a Wrapped card. The card is drawn by the same Rust helper with a ~200-line dependency-free PNG encoder (palette plus fixed-Huffman DEFLATE). Only validated numbers go in.

**Honesty note:** Wrapped counts from the moment someone installs v0.4, so in December 2026 cards will show "since install" numbers. The recap says so itself. Lean into it: "start your streak now, your 2027 Wrapped will be huge."
