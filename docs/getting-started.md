# Getting started

This page takes a clean checkout to a working browser session.

## Requirements

- Rust stable, 1.90 or newer (`edition = 2024`)
- Bun, for the web client
- A model provider key, or a local OpenAI-compatible endpoint

The server itself does not need Node. Bun is only for `ui/build.sh`.

## 1. Build the web client

```sh
bash ui/build.sh          # Linux / macOS
# ui/build.ps1            # Windows PowerShell
```

The script installs the vendored workspace, builds `@opencode/app`, writes `web/dist`, and checks the bundle. `web/dist` is gitignored; the server reads it from disk.

## 2. Build the server

```sh
cargo build -p oc-cli --bin opencode
```

The binary is `target/debug/opencode` (or `target/release/opencode` after `--release`).

## 3. Connect a provider

The catalog marks a provider available when one of these is true:

- a matching environment variable is set (`FIREWORKS_API_KEY`, `OPENAI_API_KEY`, …)
- a credential row exists for that provider
- the provider is declared in config

Fireworks, used in the README demos:

```sh
export FIREWORKS_API_KEY=...    # keep this out of git
```

Then set the default model in `opencode.json` or pick it in the composer:

```json
{
  "model": "fireworks-ai/accounts/fireworks/routers/deepseek-flash-latest"
}
```

Model refs are `provider/id[#variant]`. Fireworks ids contain slashes; the parser splits on the **first** slash only. See [providers](providers.md).

Keys never belong in the config document. Use the environment or Settings → Providers.

## 4. Serve

```sh
./target/debug/opencode serve --port 4096
```

Open [http://127.0.0.1:4096](http://127.0.0.1:4096).

Useful flags:

| Flag | Meaning |
|---|---|
| `--port` | Listen port, default `4096` |
| `--hostname` | Bind address, default `127.0.0.1` |
| `--directory` | Default workspace location |
| `--password` | HTTP Basic password; omit to disable auth on loopback |
| `--web-dist` | Override the UI directory |
| `--db` | SQLite path |

Health checks:

```sh
curl -s http://127.0.0.1:4096/api/info
curl -N http://127.0.0.1:4096/api/event
```

## 5. First session

1. On Home, start a new session.
2. Confirm the composer chip shows a connected model.
3. Send a prompt.
4. Watch the timeline stream over SSE.

If the composer has no model, the provider is not connected. Open Settings → Providers.

## Data directory

Default SQLite path: `~/.local/share/escape-agent/escape.db`.

Overrides, in order: `--db`, `$OPENCODE_DB`, `$ESCAPE_DATA_DIR`, `$OPENCODE_DATA_DIR`.

One server holds an exclusive lock on the database file. A second process on the same file fails at boot instead of racing recovery.

## Next

- [User guide](user-guide.md) — agents, subagents, observer
- [Demos](demos.md) — the README videos
- [Architecture](01-architecture.md) — how the process is built
