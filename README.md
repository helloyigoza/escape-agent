<p align="center">
  <img src="assets/logo.png" alt="Escape Agent" width="128" />
</p>

<h1 align="center">Escape Agent</h1>

<p align="center">
  A local Rust server and glass-themed web client for autonomous coding agents.<br />
  Sessions, tools, subagents, memory, and an observer loop — in one binary.
</p>

<p align="center">
  <a href="#english">English</a> · <a href="#türkçe">Türkçe</a>
</p>

<p align="center">
  <img src="docs/demo/01-home-and-composer.png" alt="Escape Agent home and composer" width="920" />
</p>

---

<a name="english"></a>
## English

**Escape Agent** (`opencode-rust`) is a wire-compatible Rust reimplementation of the OpenCode server. It serves the branded SolidJS client, talks to model providers over streaming APIs, and runs the agent loop locally: tools, permissions, subagents, memory, goals, and crash-safe SQLite state.

The default bind is `127.0.0.1:4096`. One process owns the HTTP API, the SSE event feed, the web UI, and the session runtime.

> **Status:** developer preview, version `0.3.24`. Session lifecycle, tools, memory, observer, subagents, MCP, and LSP are implemented. Unfinished surfaces (Code Mode, V1 import, JS sidecar execution) answer with honest `501` / `503` responses.

### See it live

These clips were recorded with Playwright against a real server. The model is Fireworks **DeepSeek Flash Latest**. No API key is stored in this repository.

**Home, composer, and model picker**

<video src="docs/demo/01-home-and-composer.mp4" controls muted playsinline poster="docs/demo/01-home-and-composer.png" width="920"></video>

[Download clip](docs/demo/01-home-and-composer.mp4)

**A live model turn**

<video src="docs/demo/02-live-llm-turn.mp4" controls muted playsinline poster="docs/demo/02-live-llm-turn.png" width="920"></video>

[Download clip](docs/demo/02-live-llm-turn.mp4)

**Subagent mode: `explore` lists the workspace crates**

<video src="docs/demo/03-subagent-explore.mp4" controls muted playsinline poster="docs/demo/03-subagent-explore.png" width="920"></video>

[Download clip](docs/demo/03-subagent-explore.mp4)

**Coordinator mode: the `steward` lane organizer**

<video src="docs/demo/04-coordinator-steward.mp4" controls muted playsinline poster="docs/demo/04-coordinator-steward.png" width="920"></video>

[Download clip](docs/demo/04-coordinator-steward.mp4)

**Observer, subagents, models, and memory in Settings**

<video src="docs/demo/05-observer-and-settings.mp4" controls muted playsinline poster="docs/demo/05-observer-and-settings.png" width="920"></video>

[Download clip](docs/demo/05-observer-and-settings.mp4)

How the clips were made: [docs/demos.md](docs/demos.md).

### What you get

- **One binary, one origin.** `opencode serve` hosts the JSON API, SSE, WebSocket PTY, and the web app together.
- **A real agent loop.** Prompts land in a durable inbox, the session actor streams the model, tools run under permissions, and terminal events publish only after commit.
- **Subagents with a tree.** The primary agent can spawn `general`, `explore`, `ui`, or `docs`. Children can nest up to the configured depth. Siblings can message each other. The session header shows the live tree.
- **A coordinator template.** `steward` is a project agent that owns the cargo lane: it serializes build and test work and does not edit files.
- **An observer.** A separate model watches terse flight strips, tracks goals, and can repair a stuck session. Settings → Observer is the control plane.
- **Memory that stays local.** SQLite + FTS5, optional auto-scribe, secret rejection, project scope.
- **Providers without putting keys in config.** Connect a catalog provider with an environment variable or a stored credential. Several keys per provider rotate on the same model.
- **Crash-safe storage.** State lives in `~/.local/share/escape-agent/escape.db`, separate from upstream OpenCode.

### Quick start

You need Rust 1.90+ and Bun.

```sh
# 1. Build the web client into web/dist
bash ui/build.sh

# 2. Build and start the server
cargo build -p oc-cli --bin opencode
./target/debug/opencode serve --port 4096
```

Open [http://127.0.0.1:4096](http://127.0.0.1:4096).

Connect a provider before the first prompt. Fireworks example:

```sh
export FIREWORKS_API_KEY=...   # never commit this
./target/debug/opencode serve --port 4096
```

Then pick **DeepSeek Flash Latest** in the composer, or set:

```json
{
  "model": "fireworks-ai/accounts/fireworks/routers/deepseek-flash-latest"
}
```

Full walkthrough: [docs/getting-started.md](docs/getting-started.md) · providers: [docs/providers.md](docs/providers.md).

Password-protected serve:

```sh
./target/debug/opencode serve --password secret
curl -s -u opencode:secret http://127.0.0.1:4096/api/info
```

### Everyday use

| You want to… | Where |
|---|---|
| Start a chat | Home → **+** / New session |
| Switch model | Composer chip, or Settings → Models |
| Spawn a helper | Ask the primary agent to call `subagent` |
| Watch children | Session header → Subagents tree |
| Tune the observer | Settings → Observer |
| Inspect memory | Settings → Memory |
| See build queues | Settings → Lanes |

Agent roles:

| Agent | Mode | Job |
|---|---|---|
| `engineer` | primary, default | Implements changes |
| `architect` | primary | Design notes, no code edits |
| `review` | primary | Read-only review and build gates |
| `general` | subagent, default child | Full tools |
| `explore` | subagent | Read-only search and navigation |
| `ui` | subagent | `ui/**` and `web/**` |
| `docs` | subagent | `docs/**`, `README.md`, `AGENTS.md` |
| `steward` | project template | Cargo-lane coordinator |

Details: [docs/user-guide.md](docs/user-guide.md).

### Architecture

One process. Optional sidecars only for MCP, LSP, and JS plugins.

| Crate | Role |
|---|---|
| [`oc-server`](crates/oc-server) | Axum HTTP, SSE, auth, static UI |
| [`oc-runtime`](crates/oc-runtime) | Session actors, turn loop, prompt assembly |
| [`oc-llm`](crates/oc-llm) | Catalog and streaming providers |
| [`oc-tools`](crates/oc-tools) | Read, write, edit, patch, search, shell, `code_map` |
| [`oc-store`](crates/oc-store) | SQLite WAL, event log, crash recovery |
| [`oc-subagents`](crates/oc-subagents) | Tree policy, spawn limits, sibling messages |
| [`oc-observer`](crates/oc-observer) | Flight strips, goals, repairs |
| [`oc-memory`](crates/oc-memory) | FTS memory and scribe |
| [`oc-lanes`](crates/oc-lanes) | Build/test queues |
| [`oc-cli`](crates/oc-cli) | `opencode serve`, `run`, `auth` |

The numbered design docs live in [`docs/`](docs/README.md). Start with [getting started](docs/getting-started.md), then [architecture](docs/01-architecture.md).

### Verify

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Tests are offline: temp directories, temp SQLite, fake providers. No API keys.

### Release

A `vX.Y.Z` tag publishes GitHub Release archives. The tag must match `[workspace.package] version`. See [docs/23-release.md](docs/23-release.md).

Prebuilt archives, when published, are named `opencode-<version>-<os>-<arch>.tar.gz` with a `.sha256` sidecar.

### License

MIT. See [LICENSE](LICENSE). The web client and wire contracts include MIT-licensed work adapted from [OpenCode](https://github.com/opencode-ai/opencode).

---

<a name="türkçe"></a>
## Türkçe

**Escape Agent** (`opencode-rust`), OpenCode sunucusunun wire-uyumlu Rust uygulamasıdır. Cam temalı SolidJS istemcisini sunar, model sağlayıcılarına akar ve ajan döngüsünü yerelde çalıştırır: araçlar, izinler, alt ajanlar, bellek, hedefler ve çökmelere dayanıklı SQLite durumu.

Varsayılan adres `127.0.0.1:4096`. Tek süreç HTTP API’yi, SSE olay akışını, web arayüzünü ve oturum runtime’ını birlikte tutar.

> **Durum:** geliştirici önizlemesi, sürüm `0.3.24`. Oturum yaşam döngüsü, araçlar, bellek, gözlemci, alt ajanlar, MCP ve LSP uygulanmıştır. Bitmeyen yüzeyler (Code Mode, V1 içe aktarma, JS sidecar çalıştırma) dürüst `501` / `503` döner.

### Canlı görünüm

Bu klipler Playwright ile gerçek bir sunucuya karşı kaydedildi. Model: Fireworks **DeepSeek Flash Latest**. Bu depoda API anahtarı yoktur.

**Ana sayfa, composer ve model seçici**

<video src="docs/demo/01-home-and-composer.mp4" controls muted playsinline poster="docs/demo/01-home-and-composer.png" width="920"></video>

[Klibi indir](docs/demo/01-home-and-composer.mp4)

**Canlı model turu**

<video src="docs/demo/02-live-llm-turn.mp4" controls muted playsinline poster="docs/demo/02-live-llm-turn.png" width="920"></video>

[Klibi indir](docs/demo/02-live-llm-turn.mp4)

**Alt ajan modu: `explore` crate listesini çıkarır**

<video src="docs/demo/03-subagent-explore.mp4" controls muted playsinline poster="docs/demo/03-subagent-explore.png" width="920"></video>

[Klibi indir](docs/demo/03-subagent-explore.mp4)

**Koordinatör modu: `steward` kulvar düzenleyicisi**

<video src="docs/demo/04-coordinator-steward.mp4" controls muted playsinline poster="docs/demo/04-coordinator-steward.png" width="920"></video>

[Klibi indir](docs/demo/04-coordinator-steward.mp4)

**Ayarlar’da gözlemci, alt ajanlar, modeller ve bellek**

<video src="docs/demo/05-observer-and-settings.mp4" controls muted playsinline poster="docs/demo/05-observer-and-settings.png" width="920"></video>

[Klibi indir](docs/demo/05-observer-and-settings.mp4)

Kayıt yöntemi: [docs/demos.md](docs/demos.md).

### Ne sunar

- **Tek ikili, tek origin.** `opencode serve` JSON API, SSE, WebSocket PTY ve web uygulamasını birlikte barındırır.
- **Gerçek ajan döngüsü.** Prompt kalıcı inbox’a yazılır, oturum aktörü modeli akar, araçlar izinle çalışır, terminal olayları yalnızca commit’ten sonra yayınlanır.
- **Ağaçlı alt ajanlar.** Birincil ajan `general`, `explore`, `ui` veya `docs` başlatabilir. Çocuklar yapılandırılan derinliğe kadar iç içe geçebilir. Kardeşler birbirine mesaj atabilir. Oturum başlığı canlı ağacı gösterir.
- **Koordinatör şablonu.** `steward`, cargo kulvarının sahibidir: derleme ve testi sıraya alır, dosya düzenlemez.
- **Gözlemci.** Ayrı bir model kısa uçuş şeritlerini izler, hedefleri takip eder, takılan oturumu onarabilir. Kontrol düzlemi Ayarlar → Observer’dır.
- **Yerelde kalan bellek.** SQLite + FTS5, isteğe bağlı auto-scribe, sır reddi, proje kapsamı.
- **Anahtarı config’e yazmadan sağlayıcı.** Katalog sağlayıcısını ortam değişkeni veya saklanan kimlik bilgisiyle bağlayın. Sağlayıcı başına birden fazla anahtar aynı modelde döner.
- **Çökmelere dayanıklı depolama.** Durum `~/.local/share/escape-agent/escape.db` içindedir; upstream OpenCode ile çakışmaz.

### Hızlı başlangıç

Rust 1.90+ ve Bun gerekir.

```sh
# 1. Web istemcisini web/dist içine derleyin
bash ui/build.sh

# 2. Sunucuyu derleyip başlatın
cargo build -p oc-cli --bin opencode
./target/debug/opencode serve --port 4096
```

[http://127.0.0.1:4096](http://127.0.0.1:4096) adresini açın.

İlk prompt’tan önce bir sağlayıcı bağlayın. Fireworks örneği:

```sh
export FIREWORKS_API_KEY=...   # bunu asla commit etmeyin
./target/debug/opencode serve --port 4096
```

Composer’dan **DeepSeek Flash Latest** seçin veya şunu yazın:

```json
{
  "model": "fireworks-ai/accounts/fireworks/routers/deepseek-flash-latest"
}
```

Tam anlatım: [docs/getting-started.md](docs/getting-started.md) · sağlayıcılar: [docs/providers.md](docs/providers.md).

Parola korumalı çalıştırma:

```sh
./target/debug/opencode serve --password secret
curl -s -u opencode:secret http://127.0.0.1:4096/api/info
```

### Günlük kullanım

| Ne yapmak istiyorsunuz | Nereye |
|---|---|
| Sohbet başlatmak | Ana sayfa → **+** / New session |
| Model değiştirmek | Composer çipi veya Ayarlar → Models |
| Yardımcı başlatmak | Birincil ajandan `subagent` çağırmasını isteyin |
| Çocukları izlemek | Oturum başlığı → Subagents ağacı |
| Gözlemciyi ayarlamak | Ayarlar → Observer |
| Belleği görmek | Ayarlar → Memory |
| Derleme kuyruğunu görmek | Ayarlar → Lanes |

Ajan rolleri:

| Ajan | Kip | İş |
|---|---|---|
| `engineer` | birincil, varsayılan | Değişiklikleri uygular |
| `architect` | birincil | Tasarım notu yazar, kod düzenlemez |
| `review` | birincil | Salt okunur inceleme ve derleme kapıları |
| `general` | alt ajan, varsayılan çocuk | Tam araç seti |
| `explore` | alt ajan | Salt okunur arama ve gezinme |
| `ui` | alt ajan | `ui/**` ve `web/**` |
| `docs` | alt ajan | `docs/**`, `README.md`, `AGENTS.md` |
| `steward` | proje şablonu | Cargo kulvarı koordinatörü |

Ayrıntı: [docs/user-guide.md](docs/user-guide.md).

### Mimari

Tek süreç. MCP, LSP ve JS eklentileri için isteğe bağlı yan süreçler.

| Crate | Görev |
|---|---|
| [`oc-server`](crates/oc-server) | Axum HTTP, SSE, kimlik doğrulama, statik UI |
| [`oc-runtime`](crates/oc-runtime) | Oturum aktörleri, tur döngüsü, prompt montajı |
| [`oc-llm`](crates/oc-llm) | Katalog ve akan sağlayıcılar |
| [`oc-tools`](crates/oc-tools) | Okuma, yazma, düzenleme, arama, kabuk, `code_map` |
| [`oc-store`](crates/oc-store) | SQLite WAL, olay günlüğü, çökme kurtarma |
| [`oc-subagents`](crates/oc-subagents) | Ağaç politikası, spawn limitleri, kardeş mesajları |
| [`oc-observer`](crates/oc-observer) | Uçuş şeritleri, hedefler, onarımlar |
| [`oc-memory`](crates/oc-memory) | FTS bellek ve scribe |
| [`oc-lanes`](crates/oc-lanes) | Derleme/test kuyrukları |
| [`oc-cli`](crates/oc-cli) | `opencode serve`, `run`, `auth` |

Numaralı tasarım belgeleri [`docs/`](docs/README.md) altındadır. [Başlarken](docs/getting-started.md) ile başlayın, ardından [mimari](docs/01-architecture.md).

### Doğrulama

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Testler çevrimdışıdır: geçici dizin, geçici SQLite, sahte sağlayıcı. API anahtarı yoktur.

### Sürüm

`vX.Y.Z` etiketi GitHub Release arşivlerini yayınlar. Etiket `[workspace.package] version` ile eşleşmelidir. Bkz. [docs/23-release.md](docs/23-release.md).

Yayınlanan hazır arşivler `opencode-<sürüm>-<işletim sistemi>-<mimari>.tar.gz` ve `.sha256` yan dosyasıdır.

### Lisans

MIT. Bkz. [LICENSE](LICENSE). Web istemcisi ve wire sözleşmeleri, [OpenCode](https://github.com/opencode-ai/opencode) kaynaklı MIT lisanslı uyarlamalar içerir.
