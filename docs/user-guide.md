# User guide

Escape Agent is a local coding-agent server. You talk to it in the browser. The primary agent reads the workspace, calls tools, and can spawn child sessions.

## Home and sessions

Home lists projects and recent sessions. **New session** opens the composer. Each session has its own timeline, model, agent, and optional children.

The title bar shows the Escape Agent wordmark. Session tabs sit on the glass title bar. Stop interrupts the current turn.

Steer vs queue: a follow-up sent while a turn is running can steer at the next step boundary, or wait in the inbox until the turn settles. Preferences control the default.

## Agents

Builtin primary agents:

| Id | Purpose |
|---|---|
| `engineer` | Default. Implements changes. |
| `architect` | Writes design notes. Does not edit code. |
| `review` | Read-only review and build gates. |

Builtin subagents:

| Id | Purpose |
|---|---|
| `general` | Default child. Full tools. May spawn further children when allowed. |
| `explore` | Read-only search, `code_map`, glob, grep, read. |
| `ui` | Owns `ui/**` and `web/**`. |
| `docs` | Owns `docs/**`, `README.md`, `AGENTS.md`. |

Hidden system agents (`compaction`, `title`, `summary`) are not spawn targets.

Legacy aliases still resolve: `build` → `engineer`, `plan` → `architect`, `reviewer` → `review`.

`steward` is a **project template**, not a builtin. This repository ships it in `opencode.json` and `.opencode/agent/steward.md`. It coordinates the cargo lane and is denied `edit`.

## Subagent modes

Ask the primary agent to call the `subagent` tool. Typical modes:

| Mode | How | What you see |
|---|---|---|
| Foreground child | `background: false` | Parent waits; child result returns as the tool output |
| Background child | `background: true` | Parent continues; the child result arrives later as one synthetic message |
| Nested spawn | child with `allow_spawn` | Depth increases, up to `subagents.max_depth` |
| Coordinator | `agent: "steward"` | Lane organizer; serializes cargo work |

The session header **Subagents** bar lists the tree: agent, model, state, elapsed time. Open a child row to enter that session. Siblings can message each other when `subagents.siblings.enabled` is true.

Only the child's final answer returns to the parent. Use `digest` when you need a summary of the child's work.

Spawn limits live in Settings → Subagents: default agent, default model, max depth, max children, sibling messaging.

## Observer and goals

The observer is a separate model. It does not read full transcripts by default. Each tool call carries an `expectation` (`why`, `expect_seconds`, `intervene_after_seconds`). The observer sees those flight strips, watches goals, and can repair a stuck session.

Settings → Observer controls enablement, model, digest model, tick interval, and budgets. Settings → Goals shows the active goal and history.

When the observer repairs a session, the affected session and the UI are notified. A repair is recorded only after the runtime confirms it applied.

## Memory

Settings → Memory lists durable facts. Auto-scribe can propose memories after a root turn. Secrets are rejected. Retrieval is SQLite FTS5, not a vector database, unless you configure an embedding model.

Memory is local to this server's database.

## Models

Chat-picker visibility is `!models.hidden[ref] && providerConnected`. The chain and favorites only reorder rows. `models.notes[ref]` is the editable note.

Automatic model fallback is disabled. A turn runs the resolved model. If that provider has several keys, the runtime rotates keys on the **same** model.

`PUT /api/config/models` applies to the next spawn or turn without a restart. An external edit of the config file still needs a restart.

## Permissions

Tools ask, allow, or deny. **Always** persists a saved rule. **Reject** drains pending asks for that session. Saved rules survive restart.

## Settings map

| Tab | Contents |
|---|---|
| Providers | Connect catalog providers |
| Models | Visibility, chain, notes, health |
| Memory | Search, add, forget, auto-scribe |
| Goals | Active goal and history |
| Observer | Supervisor model and budgets |
| Subagents | Depth, defaults, siblings |
| Lanes | Build/test queues |
| Quotas & Usage | Provider spend snapshots |

## CLI besides serve

```sh
opencode run "summarize crates/"     # one-shot terminal turn
opencode chat                        # interactive terminal chat
opencode auth login                  # Antigravity / provider auth helpers
```

`opencode serve` is the path the web UI uses.
