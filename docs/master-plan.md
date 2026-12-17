# crowned master plan (v0.4 "Crowns")

Goal: crowned stops being "another Discord status" and becomes the Claude Code status you *show off*, while keeping the promise that nothing private leaves your machine.

Rule for every feature: Discord only gets fixed texts, validated numbers and fixed image URLs. Everything personal stays local.

## Phase 1: build now ✅ done (17 December 2026, not committed yet)

| # | Work | Done when |
|---|---|---|
| 1 | **Lifetime tally** in the mod: per year, sessions, prompts, tools, agents, active minutes, active days, longest session, night-owl turns, models used. Stored locally in `$.store`, never sent. | tests pass |
| 2 | **`/presence wrapped`**: your year in Claude Code as text in the chat, plus a **pixel-art PNG card** the helper renders locally (zero dependencies, pure Rust PNG encoder plus a bitmap font). You choose whether to post it. | PNG opens, tests pass |
| 3 | **Crowns and streaks**: 8 fixed achievements plus a day streak. The current crown shows on Discord as the small badge image with fixed hover text (for example "👑 7-day streak"). A toast when you unlock one. Can be turned off (`show_crowns`). The helper re-validates the crown id and streak number. | tests pass, badges in `assets/crowns/` |
| 4 | **Optional second button**: your own label (up to 32 characters) and `https://` link, for example Twitch or a portfolio. The helper validates both and drops anything else. | tests pass |
| 5 | **README rework**: hero, one-liner, install first, features, fair comparison table, privacy proof. | reviewed |
| 6 | **Landing page** `docs/index.html` (GitHub Pages) and an updated launch kit in `docs/outreach-plan.md`, including Wrapped posts. | page opens locally |
| 7 | Full `cargo test`, `claude plugin test`, `claude plugin validate`, and a local build of the helper to render a real card. | all green: 62 Rust tests, 21 mod tests plus 3 bun tests, the card rendered for real |

## Phase 2: needs you (cannot be done from here)

These steps publish or change outside accounts, so you do them yourself, one at a time:

1. Review the diff and commit.
2. Push to GitHub. The badge images must be on `main` before Discord can load them.
3. Run the **release** workflow (Actions → release → version `0.4.0`). It builds the helper for all 4 platforms. The old helpers don't know `card`, so `/presence wrapped` only renders the PNG after this release; the text recap works right away.
4. Settings → Pages → serve from `main` / `docs` to put the landing page live.
5. Settings → General: add the topics `claude-code`, `claude-code-plugin`, `discord-rich-presence`, `discord-rpc`, and upload a social preview (use `docs/card.png` or a Wrapped card).
6. Follow the week-by-week outreach schedule in `docs/outreach-plan.md`. Launch Wrapped before about 28 December.

## Phase 3: later

- Robot skins (`skin` option), then community skin pull requests
- Auto stream-safe mode (pause while OBS or Streamlabs runs)
- Other coding CLIs with hooks, once Claude Code traction is there
- Never: a server, leaderboards or analytics. They would break the brand.
