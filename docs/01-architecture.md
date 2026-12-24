# 01 — Architecture

One process, one binary. Node and Bun stay off the hot path. Sidecars appear only where the ecosystem requires them: MCP stdio servers, LSP servers, JS plugins.

```
  web UI (static) ──▶  oc-server (axum)
  CLI / TUI       ──▶  HTTP + SSE + WS
                           │
                           ▼
                      oc-runtime
                   SessionActor / turn
                      │     │     │
                 oc-llm  oc-tools  oc-observer
                      │     │     │
                      ▼     ▼     ▼
                 oc-store (SQLite WAL) + event bus
```

## Sidecars

| Sidecar | When | Transport |
|---|---|---|
| MCP stdio | user config | stdin/stdout JSON-RPC |
| LSP | first file of a language | stdin/stdout JSON-RPC |
| JS plugin host | a JS plugin is configured | stdin/stdout JSON-RPC |
| PTY | terminal feature used | in-process / upstream frame protocol |

## Crates

| Crate | Responsibility | Must not depend on |
|---|---|---|
| `oc-types` | Wire types, IDs, events, errors | everything else |
| `oc-store` | Schema, migrations, repositories, event log | runtime / server |
| `oc-config` | Discovery, merge, permissions, credentials | runtime / server |
| `oc-llm` | Catalog, streaming, retries | tools / store |
| `oc-antigravity` | Google OAuth, account pool, Cloud Code gateway | runtime internals / server |
| `oc-runtime` | Session actors, turn loop, compaction | server / UI |
| `oc-tools` | Tool registry and builtins | server |
| `oc-observer` | Expectations, goals, repairs | server |
| `oc-memory` | FTS memory and scribe | server |
| `oc-subagents` | Tree policy and spawn limits | server |
| `oc-lanes` | Build/test queues | server |
| `oc-mcp` / `oc-lsp` / `oc-plugin` | Protocol clients and hosts | server |
| `oc-server` | Routes, SSE/WS, static UI | runtime internals |
| `oc-cli` | `opencode serve`, `run`, `auth` | — |
| `oc-testkit` | Fake providers and harnesses | — |

`oc-server` talks to `oc-runtime` through commands and queries. Handlers do not reach into repositories for business logic.

## Concurrency

- One `SessionActor` per session. Created lazily, parked when idle.
- The inbox is durable. A prompt is written, published, then the actor is woken.
- Tool calls run concurrently, each with a cancellation token and an expectation id. A tool result commits once.
- SQLite has a single writer. Reads use a WAL pool.
- The event bus serializes each frame once and fans it out. A slow subscriber is closed; the producer never blocks.
- The observer is a separate actor per root session. It acts through the same command API as the UI.

## Turn data flow

1. `POST /api/session/:id/prompt` validates, inserts an inbox row, publishes, wakes the actor.
2. The actor promotes the inbox, loads context, assembles the prompt, calls `oc-llm`.
3. Stream events become protocol events, persist as they finish, and publish.
4. Tool calls strip `expectation`, authorize, run, and update the observer registry.
5. The step ends, compaction may run, the execution settles.
6. Durable writes commit before the terminal event publishes.

## Invariants

1. `execution.succeeded|failed|interrupted` publishes only after commit.
2. A tool call is not executed twice for the same id unless the observer retries and records that retry.
3. Every LLM request can be cancelled; cancellation settles assistant and tool rows.
4. No unbounded in-memory collection keyed by session, tool call, or event.
5. `/api/*`, `/auth/*`, and `/openapi.json` never fall through to the SPA.
