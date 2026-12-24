# Escape Agent documentation

This directory is the source of truth for the Rust server. Design is written first; code follows.

Two readers share these files:

1. **Users and operators** — install, connect a model, run a session.
2. **Engineers** — wire contracts, storage, runtime, and crate ownership.

Wire compatibility is defined by the generated client types and `openapi.json`. When prose disagrees with those sources, the generated types win and the prose is fixed.

## Start here

| Doc | Why |
|---|---|
| [Getting started](getting-started.md) | Build, serve, connect a provider, send the first prompt |
| [User guide](user-guide.md) | Sessions, agents, subagents, observer, settings |
| [Providers](providers.md) | Keys, Fireworks, DeepSeek Flash Latest, model refs |
| [Demos](demos.md) | Playwright clips embedded in the README |
| [UI build](../ui/README.md) | Vendored SolidJS client |

## Design set

Read in this order when you change the server.

| # | Doc | What it locks down |
|---|---|---|
| 00 | [Vision](00-vision.md) | Scope, non-goals, product requirements |
| 01 | [Architecture](01-architecture.md) | Crate graph, processes, concurrency, data flow |
| 02 | [Protocol](02-protocol.md) | HTTP routes, envelopes, SSE, events, errors |
| 03 | [Storage](03-storage.md) | SQLite schema, replay, crash recovery |
| 04 | [Agent runtime](04-agent-runtime.md) | Turn loop, prompt assembly, compaction |
| 05 | [Subagents](05-subagents.md) | Tree, siblings, spawn policy, coordinator |
| 06 | [Memory](06-memory.md) | Permanent memory, retrieval, auto-scribe |
| 07 | [Skills](07-skills.md) | On-disk format, discovery, self-authored skills |
| 08 | [Goals and observer](08-goals-observer.md) | Expectation contract, observer loop, repair |
| 09 | [MCP](09-mcp.md) | Transports, OAuth, tool mapping |
| 10 | [Plugins](10-plugins.md) | Native host and JS sidecar |
| 11 | [LSP](11-lsp.md) | Lazy servers, diagnostics, tools |
| 12 | [Tools](12-tools.md) | Tool contracts, truncation, lanes |
| 13 | [UI](13-ui.md) | Static hosting, settings, session panels |
| 14 | [Config and permissions](14-config-permissions.md) | Keys, precedence, permission flow |
| 15 | [Performance](15-performance.md) | Budgets and hot paths |
| 16 | [Roadmap](16-roadmap.md) | Phases and acceptance |
| 17 | [Interfaces](17-interfaces.md) | Landed public APIs and ownership |
| 18 | [Status](18-status.md) | Implementation snapshot |
| 19 | [Agentic integration](19-agentic-integration.md) | Memory, observer, subagents, lanes |
| 20 | [Engineering guide](20-handoff.md) | Workflows and pitfalls |
| 21 | [Grouping](21-grouping.md) | `metadata.group` labels |
| 22 | [Audit report](22-audit-report.md) | Defects and regression tests |
| 23 | [Release](23-release.md) | Tags, archives, version match |
| 24 | [UI performance](24-ui-performance.md) | Client budgets |
| 25 | [Context boxes](25-context-boxes.md) | Root-shared durable context |
| 26 | [Antigravity auth](26-antigravity-auth.md) | Google OAuth and account pool |
| 27 | [Key pool](27-key-pool.md) | Backup keys and rotation |
| 28 | [DSH alignment](28-dsh-alignment.md) | What was adopted from DeepSeek Harness |
| 29 | [Step budget](29-step-budget.md) | Step grants and observability |

## Rules that apply to every design doc

- Optional JSON fields are omitted, never `null`.
- Timestamps are epoch milliseconds.
- IDs are prefixed opaque strings (`ses_`, `msg_`, `evt_`).
- A feature is not done until it survives `kill -9` at every durable boundary.
- Terminal events publish only after commit.
- Provider key material never enters the config document or a log line.
