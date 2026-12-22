//! Prompt-cache warming (keep-alive requests).
//!
//! Providers such as Google Antigravity keep a prompt cache for only a few
//! minutes. A long tool call or background build leaves the cached prefix cold,
//! so the next step re-sends the whole conversation and pays the full input
//! cost. When `warming` is enabled, the runtime schedules a transient
//! keep-alive request on the same session prefix after each real request. The
//! request appends the configured prompt without writing any message row, so
//! the transcript and cache key are untouched.
//!
//! Configuration (top-level `warming` or a model/provider
//! `settings.cache.warming` override):
//!
//! ```jsonc
//! "warming": true, // defaults: 4 minutes interval, 30 minutes window
//! "warming": {
//!   "prompt": "Reply with OK",
//!   "interval": "180 seconds", // or "auto": 90% of the model cache TTL
//!   "duration": "30 minutes"   // stop warming this long after the last request
//! }
//! ```
//!
//! Semantics follow upstream OpenCode's warming plugin:
//! - A real request cancels the previous loop and restarts the timer from the
//!   moment the request was sent.
//! - The loop waits while a real model request is still in flight. If that
//!   request outlasts the cache TTL, warming stops until the next real request.
//! - A keep-alive that misses the cache (`cache.read < cache.write`) stops the
//!   loop; providers that report no cache usage never count as a miss.
//! - Child sessions are never warmed; deleted or moved sessions stop warming.

use std::collections::HashMap;
use std::sync::{Arc, Weak};
use std::time::Duration;

use futures_util::StreamExt;
use oc_llm::{LlmEvent, LlmMessage, LlmRequest, Usage};
use oc_types::SessionInfo;
use oc_types::payload::SessionUsageUpdated;
use serde_json::{Map, Value};
use tokio::task::JoinHandle;
use tokio::time::Instant;

use crate::runtime::{Inner, Runtime};

use super::types::tokens_from_usage;

/// Upstream's default keep-alive prompt.
pub(crate) const DEFAULT_WARMING_PROMPT: &str =
    "This is a keep-alive request. Do not perform any work or use tools. Reply with exactly: OK";
/// Upstream's fallback interval when the model has no cache TTL (a little under
/// the five minutes most explicit caches last).
pub(crate) const FALLBACK_INTERVAL_MS: u64 = 4 * 60 * 1_000;
/// Upstream's fallback TTL used only for waiting on a long-running request.
pub(crate) const FALLBACK_TTL_MS: u64 = 5 * 60 * 1_000;
/// Default warming window after the last real request.
pub(crate) const DEFAULT_DURATION_MS: u64 = 30 * 60 * 1_000;

/// Resolved warming settings for one session/model.
#[derive(Debug, Clone)]
pub(crate) struct WarmingSettings {
    pub(crate) prompt: String,
    pub(crate) interval: Duration,
    pub(crate) duration: Duration,
    pub(crate) ttl: Duration,
}

/// Per-session warming loops and the real requests currently in flight.
#[derive(Default)]
pub(crate) struct WarmingState {
    loops: HashMap<String, JoinHandle<()>>,
    running: HashMap<String, Arc<tokio::sync::Notify>>,
}

impl Drop for WarmingState {
    fn drop(&mut self) {
        for (_, handle) in self.loops.drain() {
            handle.abort();
        }
    }
}

/// Keeps the warming loop's "request running" marker alive for one real model
/// request. Dropping it wakes a warming loop that was waiting on the request.
pub(crate) struct WarmingGuard {
    runtime: Runtime,
    session: String,
    notify: Arc<tokio::sync::Notify>,
}

impl Drop for WarmingGuard {
    fn drop(&mut self) {
        self.runtime
            .end_warming_request(&self.session, &self.notify);
    }
}

#[derive(Debug, Clone, Default)]
struct WarmingSpec {
    prompt: Option<String>,
    interval: Option<String>,
    duration: Option<String>,
}

enum ParsedWarming {
    Off,
    On(WarmingSpec),
    Invalid(&'static str),
}

fn parse_warming_value(value: &Value, allow_prompt: bool) -> ParsedWarming {
    match value {
        Value::Bool(false) => ParsedWarming::Off,
        Value::Bool(true) => ParsedWarming::On(WarmingSpec::default()),
        Value::Object(object) => {
            let mut spec = WarmingSpec::default();
            if let Some(prompt) = object.get("prompt").filter(|value| !value.is_null()) {
                if !allow_prompt {
                    return ParsedWarming::Invalid(
                        "warming.prompt is only allowed at the top level",
                    );
                }
                let Some(prompt) = prompt.as_str() else {
                    return ParsedWarming::Invalid("warming.prompt must be a string");
                };
                spec.prompt = Some(prompt.to_owned());
            }
            if let Some(interval) = object.get("interval").filter(|value| !value.is_null()) {
                let Some(interval) = interval.as_str() else {
                    return ParsedWarming::Invalid("warming.interval must be a string");
                };
                spec.interval = Some(interval.to_owned());
            }
            if let Some(duration) = object.get("duration").filter(|value| !value.is_null()) {
                let Some(duration) = duration.as_str() else {
                    return ParsedWarming::Invalid("warming.duration must be a string");
                };
                spec.duration = Some(duration.to_owned());
            }
            ParsedWarming::On(spec)
        }
        _ => ParsedWarming::Invalid("warming must be a boolean or an object"),
    }
}

/// Resolve warming settings from the top-level `warming` config and the
/// resolved model's `settings.cache` (`ttl` and `warming`). Invalid values fail
/// closed (no warming) with a warning instead of failing the request.
#[allow(clippy::too_many_lines)]
pub(crate) fn resolve_warming(
    global: Option<&Value>,
    model_settings: &Map<String, Value>,
) -> Option<WarmingSettings> {
    let cache = model_settings.get("cache").and_then(Value::as_object);
    let local_value = cache.and_then(|cache| cache.get("warming"));
    let ttl_ms = cache
        .and_then(|cache| cache.get("ttl"))
        .and_then(Value::as_str)
        .and_then(parse_duration_ms);

    let global_spec = match global {
        None => None,
        Some(value) => match parse_warming_value(value, true) {
            ParsedWarming::Off => None,
            ParsedWarming::On(spec) => Some(spec),
            ParsedWarming::Invalid(reason) => {
                tracing::warn!(reason, "invalid warming setting; warming disabled");
                return None;
            }
        },
    };

    let local_spec = match local_value {
        None => None,
        Some(value) => match parse_warming_value(value, false) {
            ParsedWarming::Off => return None,
            ParsedWarming::On(spec) => Some(spec),
            ParsedWarming::Invalid(reason) => {
                tracing::warn!(
                    reason,
                    "invalid cache.warming setting; using the top-level warming setting"
                );
                global_spec.clone()
            }
        },
    };

    if global_spec.is_none() && local_spec.is_none() {
        return None;
    }

    let prompt = global_spec
        .as_ref()
        .and_then(|spec| spec.prompt.clone())
        .filter(|prompt| !prompt.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_WARMING_PROMPT.to_owned());
    let interval_raw = local_spec
        .as_ref()
        .and_then(|spec| spec.interval.clone())
        .or_else(|| global_spec.as_ref().and_then(|spec| spec.interval.clone()));
    let duration_raw = local_spec
        .as_ref()
        .and_then(|spec| spec.duration.clone())
        .or_else(|| global_spec.as_ref().and_then(|spec| spec.duration.clone()));

    let duration_ms = match duration_raw.as_deref() {
        None => DEFAULT_DURATION_MS,
        Some(raw) => match parse_duration_ms(raw) {
            Some(ms) if ms > 0 => ms,
            _ => {
                tracing::warn!(duration = raw, "invalid warming.duration; warming disabled");
                return None;
            }
        },
    };

    let auto = interval_raw
        .as_deref()
        .is_none_or(|raw| raw.eq_ignore_ascii_case("auto"));
    let (interval_ms, ttl_ms) = if auto {
        let ttl = ttl_ms.unwrap_or(FALLBACK_TTL_MS);
        let interval = ttl_ms.map_or(FALLBACK_INTERVAL_MS, |ttl| ttl.saturating_mul(9) / 10);
        if ttl >= duration_ms {
            tracing::info!(
                ttl_ms = ttl,
                duration_ms,
                "not warming: the prompt cache outlives the warming window"
            );
            return None;
        }
        (interval, ttl)
    } else {
        let raw = interval_raw.as_deref().unwrap_or("auto");
        let interval = match parse_duration_ms(raw) {
            Some(ms) if ms > 0 => ms,
            _ => {
                tracing::warn!(interval = raw, "invalid warming.interval; warming disabled");
                return None;
            }
        };
        (interval, ttl_ms.unwrap_or(FALLBACK_TTL_MS.max(interval)))
    };

    if interval_ms == 0 || interval_ms >= duration_ms {
        tracing::warn!(
            interval_ms,
            duration_ms,
            "warming interval must be positive and shorter than the warming duration"
        );
        return None;
    }

    Some(WarmingSettings {
        prompt,
        interval: Duration::from_millis(interval_ms),
        duration: Duration::from_millis(duration_ms),
        ttl: Duration::from_millis(ttl_ms),
    })
}

/// Parse durations such as `"4 minutes"`, `"30 minutes"`, `"5m"`, `"1h30m"`,
/// `"500ms"` or a bare number of seconds.
#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
fn parse_duration_ms(input: &str) -> Option<u64> {
    let input = input.trim();
    if input.is_empty() {
        return None;
    }
    let bytes = input.as_bytes();
    let mut index = 0_usize;
    let mut total = 0.0_f64;
    let mut parsed_any = false;
    while index < bytes.len() {
        while index < bytes.len() && bytes[index].is_ascii_whitespace() {
            index += 1;
        }
        if index >= bytes.len() {
            break;
        }
        let number_start = index;
        while index < bytes.len() && (bytes[index].is_ascii_digit() || bytes[index] == b'.') {
            index += 1;
        }
        if index == number_start {
            return None;
        }
        let number = input[number_start..index].parse::<f64>().ok()?;
        if !number.is_finite() || number < 0.0 {
            return None;
        }
        while index < bytes.len() && bytes[index].is_ascii_whitespace() {
            index += 1;
        }
        let unit_start = index;
        while index < bytes.len() && bytes[index].is_ascii_alphabetic() {
            index += 1;
        }
        let unit = input[unit_start..index].to_ascii_lowercase();
        let multiplier = match unit.as_str() {
            "ms" | "millis" | "millisecond" | "milliseconds" => 1.0,
            "" | "s" | "sec" | "secs" | "second" | "seconds" => 1_000.0,
            "m" | "min" | "mins" | "minute" | "minutes" => 60_000.0,
            "h" | "hr" | "hrs" | "hour" | "hours" => 3_600_000.0,
            "d" | "day" | "days" => 86_400_000.0,
            "w" | "week" | "weeks" => 604_800_000.0,
            _ => return None,
        };
        total += number * multiplier;
        parsed_any = true;
        if index < bytes.len()
            && !bytes[index].is_ascii_whitespace()
            && !bytes[index].is_ascii_digit()
        {
            return None;
        }
    }
    if !parsed_any || !total.is_finite() || total < 0.0 {
        return None;
    }
    let millis = total.round();
    if millis > u64::MAX as f64 {
        return None;
    }
    Some(millis as u64)
}

impl Runtime {
    /// Start (or restart) warming for one real model request.
    ///
    /// Returns a guard that marks the request as running until the stream
    /// attempt returns. Warming is skipped for child sessions and when the
    /// configuration disables it.
    pub(crate) fn begin_warming(
        &self,
        session: &str,
        info: &SessionInfo,
        directory: &str,
        request: &LlmRequest,
    ) -> Option<WarmingGuard> {
        self.stop_warming(session);
        if info.parent_id.is_some() {
            return None;
        }
        let settings = resolve_warming(
            self.inner.config.config.merged().get("warming"),
            &request.model.settings(),
        )?;
        let notify = Arc::new(tokio::sync::Notify::new());
        {
            let mut state = self.inner.warming.lock().expect("warming state");
            state
                .running
                .insert(session.to_owned(), Arc::clone(&notify));
        }
        let weak: Weak<Inner> = Arc::downgrade(&self.inner);
        let session_owned = session.to_owned();
        let directory_owned = directory.to_owned();
        let request_owned = request.clone();
        let sent = Instant::now();
        let handle = tokio::spawn(async move {
            warming_loop(
                weak,
                session_owned,
                directory_owned,
                request_owned,
                settings,
                sent,
            )
            .await;
        });
        let mut state = self.inner.warming.lock().expect("warming state");
        if let Some(previous) = state.loops.insert(session.to_owned(), handle) {
            previous.abort();
        }
        Some(WarmingGuard {
            runtime: self.clone(),
            session: session.to_owned(),
            notify,
        })
    }

    /// Stop the warming loop for `session`, if any.
    pub(crate) fn stop_warming(&self, session: &str) {
        let mut state = self.inner.warming.lock().expect("warming state");
        if let Some(handle) = state.loops.remove(session) {
            handle.abort();
        }
        if let Some(notify) = state.running.remove(session) {
            notify.notify_waiters();
        }
    }

    /// Stop every warming loop (runtime shutdown).
    pub(crate) fn stop_all_warming(&self) {
        let mut state = self.inner.warming.lock().expect("warming state");
        for (_, handle) in state.loops.drain() {
            handle.abort();
        }
        for (_, notify) in state.running.drain() {
            notify.notify_waiters();
        }
    }

    fn end_warming_request(&self, session: &str, notify: &Arc<tokio::sync::Notify>) {
        let mut state = self.inner.warming.lock().expect("warming state");
        if state
            .running
            .get(session)
            .is_some_and(|current| Arc::ptr_eq(current, notify))
        {
            state.running.remove(session);
        }
        notify.notify_waiters();
    }

    fn running_request_notify(&self, session: &str) -> Option<Arc<tokio::sync::Notify>> {
        self.inner
            .warming
            .lock()
            .expect("warming state")
            .running
            .get(session)
            .cloned()
    }

    fn has_running_request(&self, session: &str, notify: &Arc<tokio::sync::Notify>) -> bool {
        self.inner
            .warming
            .lock()
            .expect("warming state")
            .running
            .get(session)
            .is_some_and(|current| Arc::ptr_eq(current, notify))
    }
}

async fn warming_loop(
    weak: Weak<Inner>,
    session: String,
    directory: String,
    request: LlmRequest,
    settings: WarmingSettings,
    mut sent: Instant,
) {
    let expires = sent + settings.duration;
    loop {
        let due = std::cmp::min(sent + settings.interval, expires);
        tokio::time::sleep_until(due).await;
        let Some(inner) = weak.upgrade() else {
            return;
        };
        let runtime = Runtime { inner };
        if runtime.inner.shutdown.is_cancelled() {
            return;
        }
        if Instant::now() >= expires {
            return;
        }
        if let Some(notify) = runtime.running_request_notify(&session) {
            let deadline = sent + settings.ttl;
            let ended = wait_for_request_end(&runtime, &session, &notify, deadline).await;
            if !ended {
                return;
            }
        }
        let Some(inner) = weak.upgrade() else {
            return;
        };
        let runtime = Runtime { inner };
        if runtime.inner.shutdown.is_cancelled() {
            return;
        }
        if !session_still_warmable(&runtime, &session, &directory).await {
            return;
        }
        sent = Instant::now();
        tracing::info!(session = %session, "warming session");
        let usage = send_warming_request(&runtime, &session, &directory, &request, &settings).await;
        if let Some(usage) = usage {
            let read = usage.cache_read_input_tokens.unwrap_or(0);
            let write = usage.cache_write_input_tokens.unwrap_or(0);
            if read < write {
                tracing::info!(
                    session = %session,
                    read,
                    write,
                    "stopped warming session after a cache miss"
                );
                return;
            }
        }
    }
}

async fn wait_for_request_end(
    runtime: &Runtime,
    session: &str,
    notify: &Arc<tokio::sync::Notify>,
    deadline: Instant,
) -> bool {
    loop {
        if !runtime.has_running_request(session, notify) {
            return true;
        }
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return false;
        }
        let notified = notify.notified();
        tokio::pin!(notified);
        notified.as_mut().enable();
        if !runtime.has_running_request(session, notify) {
            return true;
        }
        if tokio::time::timeout(remaining, notified).await.is_err() {
            return false;
        }
    }
}

async fn session_still_warmable(runtime: &Runtime, session: &str, directory: &str) -> bool {
    match runtime.inner.config.store.get_session(session).await {
        Ok(Some(value)) => {
            let parent = value.pointer("/parentID").and_then(Value::as_str).is_some();
            let current = value.pointer("/location/directory").and_then(Value::as_str);
            !parent && current == Some(directory)
        }
        Ok(None) => false,
        Err(error) => {
            tracing::warn!(%error, session, "warming could not read the session");
            false
        }
    }
}

async fn send_warming_request(
    runtime: &Runtime,
    session: &str,
    directory: &str,
    request: &LlmRequest,
    settings: &WarmingSettings,
) -> Option<Usage> {
    let mut ping = request.clone();
    ping.messages
        .push(LlmMessage::user(settings.prompt.clone()));
    let hook_owns_pool = runtime
        .inner
        .config
        .client
        .hook()
        .is_some_and(|hook| hook.handles(&ping));
    if !hook_owns_pool {
        let pool = runtime
            .credential_pool(&ping.model.provider.id, oc_types::now_millis())
            .await;
        ping.options.api_key = pool.into_iter().next().map(|entry| entry.key);
    }
    let model = ping.model.clone();
    let mut stream = match runtime.inner.model.stream(ping).await {
        Ok(stream) => stream,
        Err(error) => {
            tracing::warn!(%error, session, "failed to warm session");
            return None;
        }
    };
    let mut usage = None;
    while let Some(event) = stream.next().await {
        match event {
            LlmEvent::Finish { usage: finish, .. } => {
                usage = Some(finish);
            }
            LlmEvent::ProviderError { message } => {
                tracing::warn!(%message, session, "failed to warm session");
                return None;
            }
            _ => {}
        }
    }
    let usage = usage?;
    let tokens = tokens_from_usage(&usage);
    let cost = oc_llm::model_cost(&model.model, &usage);
    if let Err(error) = runtime
        .inner
        .config
        .store
        .add_session_usage(
            session,
            cost,
            tokens.input,
            tokens.output,
            tokens.reasoning,
            tokens.cache.read,
            tokens.cache.write,
        )
        .await
    {
        tracing::warn!(%error, session, "warming could not record usage");
    }
    let _ = runtime
        .emit(
            session,
            directory,
            SessionUsageUpdated {
                session_id: Runtime::session_id(session),
                cost,
                tokens: tokens.clone(),
            },
        )
        .await;
    Some(usage)
}

#[cfg(test)]
mod tests {
    use super::{DEFAULT_DURATION_MS, DEFAULT_WARMING_PROMPT, parse_duration_ms, resolve_warming};
    use serde_json::{Map, Value, json};

    #[test]
    fn duration_parser_accepts_human_and_compact_units() {
        assert_eq!(parse_duration_ms("4 minutes"), Some(240_000));
        assert_eq!(parse_duration_ms("30 minutes"), Some(1_800_000));
        assert_eq!(parse_duration_ms("180 seconds"), Some(180_000));
        assert_eq!(parse_duration_ms("5m"), Some(300_000));
        assert_eq!(parse_duration_ms("1h30m"), Some(5_400_000));
        assert_eq!(parse_duration_ms("500 ms"), Some(500));
        assert_eq!(parse_duration_ms("30"), Some(30_000));
        assert_eq!(parse_duration_ms("soon"), None);
        assert_eq!(parse_duration_ms(""), None);
    }

    #[test]
    fn disabled_by_default_and_enabled_by_true() {
        let settings = Map::new();
        assert!(resolve_warming(None, &settings).is_none());
        assert!(resolve_warming(Some(&json!(false)), &settings).is_none());
        let resolved = resolve_warming(Some(&json!(true)), &settings).expect("enabled");
        assert_eq!(resolved.prompt, DEFAULT_WARMING_PROMPT);
        assert_eq!(resolved.interval.as_millis(), 240_000);
        assert_eq!(
            resolved.duration.as_millis(),
            u128::from(DEFAULT_DURATION_MS)
        );
    }

    #[test]
    fn explicit_interval_and_duration_override_defaults() {
        let settings = Map::new();
        let resolved = resolve_warming(
            Some(&json!({"interval": "180 seconds", "duration": "10 minutes"})),
            &settings,
        )
        .expect("enabled");
        assert_eq!(resolved.interval.as_millis(), 180_000);
        assert_eq!(resolved.duration.as_millis(), 600_000);
    }

    #[test]
    fn auto_interval_uses_ninety_percent_of_cache_ttl() {
        let mut settings = Map::new();
        settings.insert("cache".to_owned(), json!({"ttl": "5m"}));
        let resolved = resolve_warming(Some(&json!(true)), &settings).expect("enabled");
        assert_eq!(resolved.interval.as_millis(), 270_000);
        assert_eq!(resolved.ttl.as_millis(), 300_000);
    }

    #[test]
    fn cache_outliving_window_skips_auto_warming() {
        let mut settings = Map::new();
        settings.insert("cache".to_owned(), json!({"ttl": "1h"}));
        assert!(resolve_warming(Some(&json!(true)), &settings).is_none());
        let explicit = resolve_warming(Some(&json!({"interval": "2 minutes"})), &settings)
            .expect("explicit interval still warms");
        assert_eq!(explicit.interval.as_millis(), 120_000);
    }

    #[test]
    fn model_warming_override_can_disable_or_enable() {
        let mut settings = Map::new();
        settings.insert("cache".to_owned(), json!({"warming": false}));
        assert!(resolve_warming(Some(&json!(true)), &settings).is_none());
        let mut settings = Map::new();
        settings.insert(
            "cache".to_owned(),
            json!({"warming": {"interval": "1 minute"}}),
        );
        let resolved = resolve_warming(None, &settings).expect("local override enables");
        assert_eq!(resolved.interval.as_millis(), 60_000);
    }

    #[test]
    fn invalid_settings_fail_closed() {
        let settings = Map::new();
        assert!(resolve_warming(Some(&json!("yes")), &settings).is_none());
        assert!(resolve_warming(Some(&json!({"duration": "soon"})), &settings).is_none());
        assert!(
            resolve_warming(
                Some(&json!({"interval": "5 minutes", "duration": "1 minute"})),
                &settings
            )
            .is_none()
        );
        assert!(resolve_warming(Some(&Value::Object(Map::new())), &settings).is_some());
    }
}
