# Providers and models

A model ref is `provider/id[#variant]`. The parser splits on the first `/`, so Fireworks ids keep their inner slashes.

## How a provider becomes available

`GET /api/provider` and the composer picker list a provider only when it is usable:

1. declared in `providers`, or
2. backed by a stored credential, or
3. reachable through a declared environment variable

Disabled providers never appear. Connecting a key takes effect without a restart.

## Keys

- Prefer the environment variable named by the catalog (`FIREWORKS_API_KEY`, `OPENAI_API_KEY`, `ANTHROPIC_API_KEY`, …).
- Or connect in Settings → Providers, which writes a `credential` row.
- A provider may hold several keys. The primary pointer (`credential.active`) is durable. Per-key cooldowns live in memory and reset on restart.
- Rotation stays on the same model. It never surfaces as a model fallback.
- Key material never enters `opencode.json` or a log line.

`providers.<id>.settings.apiKey` is not the turn credential. Turns read the credential store, then the declared env names.

## Fireworks and DeepSeek Flash Latest

The README demos used:

| Field | Value |
|---|---|
| Provider id | `fireworks-ai` |
| Env | `FIREWORKS_API_KEY` |
| Model id | `accounts/fireworks/routers/deepseek-flash-latest` |
| Full ref | `fireworks-ai/accounts/fireworks/routers/deepseek-flash-latest` |
| API | `https://api.fireworks.ai/inference/v1` |

`deepseek-flash-latest` is a Fireworks router alias. At record time it resolved to DeepSeek V4.1 Flash. The picker also lists dated ids such as `accounts/fireworks/models/deepseek-v4p1-flash-1214`.

Example config overlay (no key in the file):

```json
{
  "model": "fireworks-ai/accounts/fireworks/routers/deepseek-flash-latest",
  "small_model": "fireworks-ai/accounts/fireworks/routers/deepseek-flash-latest",
  "subagents": {
    "default_model": "fireworks-ai/accounts/fireworks/routers/deepseek-flash-latest",
    "digest_model": "fireworks-ai/accounts/fireworks/routers/deepseek-flash-latest"
  },
  "observer": {
    "enabled": true,
    "model": "fireworks-ai/accounts/fireworks/routers/deepseek-flash-latest",
    "digest_model": "fireworks-ai/accounts/fireworks/routers/deepseek-flash-latest"
  }
}
```

Give child agents the same model, or their spawn fails if they still point at a disconnected provider.

## Other catalog providers

OpenAI, Anthropic, Google, Groq, OpenRouter, and the rest of the embedded models.dev snapshot work the same way: set the env var or connect a key, then pick a model.

Google Antigravity uses OAuth and a multi-account pool. See [26-antigravity-auth](26-antigravity-auth.md).

## Model policy

Resolution order for a turn or spawn:

1. explicit call / session model
2. `models.chains.<agent>` or `models.chain` (preference order, not a visibility filter)
3. `agents.<id>.model`
4. `subagents.agents.<id>.model`
5. `subagents.default_model`
6. parent session model

An explicit `model:` argument wins even when it is outside the chain.

Automatic model fallback is disabled. `models.fallback` remains in config for wire compatibility.

Picker visibility: `!models.hidden[ref] && providerConnected`. Favorites and the chain only reorder rows.
