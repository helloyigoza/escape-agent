//! Prompt-cache warming: keep-alive requests on the cached session prefix.

use std::sync::Arc;
use std::time::Duration;

use serde_json::json;

use crate::support::*;

#[tokio::test]
async fn warming_sends_keepalive_without_writing_messages_and_stops_after_duration() {
    let harness = Harness::new(
        vec![
            text_script("first answer"),
            text_script("OK"),
            text_script("OK"),
            text_script("OK"),
            text_script("OK"),
            text_script("OK"),
        ],
        Arc::new(AllowAll),
        json!({
            "warming": {
                "prompt": "keepalive-probe",
                "interval": "50 ms",
                "duration": "250 ms"
            }
        }),
        None,
    )
    .await;

    harness.prompt("hello").await;
    assert_eq!(harness.model.calls(), 1, "the real turn made one request");

    // Wait past one interval but well inside the duration window.
    tokio::time::sleep(Duration::from_millis(130)).await;
    let requests = harness.model.requests();
    assert!(
        requests.len() >= 2,
        "warming should send a keep-alive request, got {}",
        requests.len()
    );
    assert!(
        request_contains(&requests[1], "keepalive-probe"),
        "keep-alive must append the configured prompt"
    );
    assert_eq!(
        requests[1].messages.len(),
        requests[0].messages.len() + 1,
        "keep-alive clones the request prefix and appends one user message"
    );
    assert_eq!(
        requests[1].system, requests[0].system,
        "keep-alive preserves the cached system prefix"
    );
    assert_eq!(
        requests[1].tools.len(),
        requests[0].tools.len(),
        "keep-alive preserves the tool definitions for the prompt cache key"
    );

    let messages = harness.messages().await;
    assert_eq!(
        messages
            .iter()
            .filter(|message| message["type"].as_str() == Some("user"))
            .count(),
        1,
        "keep-alive requests must not write user message rows: {messages:?}"
    );
    assert!(
        messages
            .iter()
            .all(|message| message["text"].as_str() != Some("keepalive-probe")),
        "the keep-alive prompt must never enter the transcript: {messages:?}"
    );
    let session = harness
        .store
        .get_session(&harness.session)
        .await
        .expect("session")
        .expect("exists");
    assert!(
        session["tokens"]["input"].as_i64().unwrap_or(0) >= 20,
        "keep-alive usage is added to the session totals: {session}"
    );

    // Let the warming window expire, then prove the loop stopped.
    tokio::time::sleep(Duration::from_millis(350)).await;
    let settled = harness.model.calls();
    tokio::time::sleep(Duration::from_millis(120)).await;
    assert_eq!(
        harness.model.calls(),
        settled,
        "warming must stop after its duration"
    );
}

#[tokio::test]
async fn warming_is_off_by_default() {
    let harness = Harness::new(
        vec![text_script("done"), text_script("unexpected")],
        Arc::new(AllowAll),
        json!({}),
        None,
    )
    .await;
    harness.prompt("hello").await;
    tokio::time::sleep(Duration::from_millis(150)).await;
    assert_eq!(
        harness.model.calls(),
        1,
        "without warming config no keep-alive is sent"
    );
}
