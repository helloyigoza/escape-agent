# UI build

The web app is the vendored SolidJS client in [`vendor/opencode/packages/app`](vendor/opencode/packages/app). Edit it here. The build script installs, builds, copies the result to `../web/dist`, and verifies it.

Escape Agent serves that directory from the same origin as the API.

## Requirements

- Bun. Node alone is not enough.
- No sibling OpenCode checkout. `ui/vendor/opencode` is already patched at the version in [`UPSTREAM`](UPSTREAM).

`OC_UPSTREAM` can point at a different tree. That tree must already include the patches.

## Build

```sh
./build.sh          # macOS / Linux / Git Bash
./build.ps1         # Windows PowerShell
```

Output: `../web/dist` (gitignored). `oc-server` serves it from disk. Replacing the directory takes effect without a restart.

The script:

1. `bun install --frozen-lockfile`
2. builds `@opencode/app`
3. copies the dist to `web/dist`
4. runs `verify-dist.mjs` (no placeholders, assets present, no source maps)
5. checks bundle budgets

## What this client adds

The vendored app keeps upstream session UI and adds the Escape Agent brand layer: dark glass panels, the ESCAPE AGENT wordmark, and agent surfaces.

Settings tabs backed by this server:

| Tab | Route |
|---|---|
| Memory | `/api/experimental/memory` |
| Goals | `/api/experimental/goal` |
| Observer | `/api/experimental/observer` |
| Subagents | `/api/experimental/subagent/tree` |
| Lanes | `/api/experimental/lane` |
| Quotas | `/api/quotas` |

Session header panels: subagent tree, peer drawer, observer repairs, goal chip, lane pill.

When a route answers `503`, the panel shows an unavailable state. It does not invent data.

## Patches

`patches/` holds numbered patches against the vendored tree. They are provenance for re-vendoring. The build script does not apply them; the vendored source already contains them.

See [docs/13-ui.md](../docs/13-ui.md) for the serving contract and panel wiring.

## Live demos

README clips are recorded against a built `web/dist` and a running server. See [docs/demos.md](../docs/demos.md).
