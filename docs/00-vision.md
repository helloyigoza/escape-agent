# 00 — Vision and scope

Escape Agent is a local server for coding agents. One Rust binary, `opencode`, speaks the OpenCode v2 HTTP/SSE/WebSocket protocol and hosts the web client on the same origin.

## What ships

- HTTP JSON API, SSE event feed, WebSocket PTY attach
- Static hosting of the web UI, SPA fallback, no TLS
- The agent runtime behind those routes: sessions, agents, providers, tools, permissions, MCP, skills, commands, LSP, plugins, PTY, VCS, worktrees

The TUI is not rewritten. It must keep working against this server.

This project does not keep the Effect runtime, the Bun server, the npm plugin supervisor, or the Drizzle layer.

## Product requirements

1. Permanent memory. The agent can author its own skills.
2. A goal system supervised by an observer LLM. The observer sees terse step summaries and can repair sessions.
3. MCP, plugins, skills, and LSP.
4. Subagents:
   - a spawn may pick a different model; a default subagent model is configurable
   - siblings can talk; non-siblings cannot
   - children may spawn children when enabled, with a depth limit
   - a parent (and authorized ancestors) can write into child sessions
   - only the child's final output reaches the parent; details are pullable through `digest`
5. The observer receives flight strips — tool, rationale, expected seconds, intervene-after seconds — sees grandchildren, and repairs the smallest affected unit.
6. Build/test contention is solved by lanes. A coordinator may order the queue; correctness does not depend on the coordinator.
7. Near-complete native OpenCode feature coverage.
8. Performance and RAM are first-class. Budgets live in [15-performance](15-performance.md).
9. When the observer repairs, every affected session and the UI are notified.

## Design consequences

| Requirement | Consequence |
|---|---|
| Permanent memory | SQLite + FTS5; injected as a cache-stable instruction source |
| Observer supervises | One observer actor per root session, fed by an expectation registry |
| Terse observer input | Every tool call carries `expectation`; raw args and outputs stay out of the observer prompt |
| Sibling-only chat | `SessionPolicy` is the single authorization point |
| Spawn limits | `depth` and `child_count` live on the session row |
| Writable children | `post(session_id)` checks ancestry and role |
| Build contention | Classifier + named lanes + locks |
| RAM | No JS runtime by default, lazy LSP, bounded caches |

## Compatibility

- Target upstream v2. V1-only events are not emitted. V1 config keys are accepted and normalized on load.
- Unimplemented routes answer honest `501` / `503`. No fake success.
- Upstream v2 SQLite import is a flagged first-boot path. V1 migration is out of scope for the first phases.

## Non-goals

- Desktop (Tauri) shell, GUI plugin sandbox, updater
- Workerd / Cloudflare deployment
- Multi-tenant auth. One password, one user, loopback by default
- Reimplementing the TUI renderer

## Definition of shipped

A feature is shipped when all four hold:

1. The route or event is byte-compatible (golden fixture).
2. The behavior survives restart at every durable boundary.
3. Idle RSS and latency are measured against [15-performance](15-performance.md).
4. A scenario test exercises it through HTTP.
