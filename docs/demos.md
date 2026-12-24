# Demos

The README embeds five Playwright recordings of the real web client against a live Escape Agent server.

## What the clips show

| File | Scene |
|---|---|
| [01-home-and-composer.mp4](demo/01-home-and-composer.mp4) | Home hero, new session, Fireworks model picker with DeepSeek Flash Latest |
| [02-live-llm-turn.mp4](demo/02-live-llm-turn.mp4) | A live model turn that answers `Escape Agent is ready.` |
| [03-subagent-explore.mp4](demo/03-subagent-explore.mp4) | Primary agent spawns `explore`; the tree shows parent and child; the child lists `crates/` |
| [04-coordinator-steward.mp4](demo/04-coordinator-steward.mp4) | Primary agent spawns the `steward` coordinator (`lane organizer`) |
| [05-observer-and-settings.mp4](demo/05-observer-and-settings.mp4) | Settings: Providers, Models, Subagents, Observer, Lanes, Memory |

Poster frames sit next to each clip as `.png`.

## How they were recorded

1. Build the UI and the `opencode` binary.
2. Start the server on `127.0.0.1:4096` with an isolated database.
3. Export `FIREWORKS_API_KEY` in the server environment. The key is not written to disk in this repository.
4. Point the default model, subagent models, and observer model at `fireworks-ai/accounts/fireworks/routers/deepseek-flash-latest`.
5. Run the Playwright recorder:

```sh
# from a directory with the playwright package installed
ESCAPE_BASE_URL=http://127.0.0.1:4096 node docs/demo/record.mjs
```

Record one scene:

```sh
node docs/demo/record.mjs 03-subagent-explore
```

The recorder writes WebM under `docs/demo/raw/` (gitignored if you add that path locally). Convert for the README:

```sh
ffmpeg -i docs/demo/raw/03-subagent-explore.webm \
  -c:v libx264 -pix_fmt yuv420p -crf 26 -movflags +faststart -an \
  docs/demo/03-subagent-explore.mp4
```

## What the live turns actually did

- The composer chip read **Fireworks AI / DeepSeek Flash Latest**.
- The text turn returned the requested sentence.
- The explore child completed on the Fireworks model and returned the crate directory names. The parent quoted that list. The session tree showed two completed sessions.
- The steward child completed as agent `steward` and described the cargo-lane coordinator role.
- Settings showed Fireworks AI as an environment-connected provider, Observer enabled, and Subagents enabled.

These clips are documentation, not a CI gate. The offline Playwright readiness suite remains `ui/vendor/opencode/packages/app/e2e/escape-agent`.

## Re-recording notes

- Use a fresh database if you want an empty Home session list.
- Child agents inherit `agents.<id>.model`. If that ref still names a disconnected provider, the spawn fails with an auth error even when the parent model is connected.
- Do not put the API key in the recorder, the README, or `opencode.json`.
