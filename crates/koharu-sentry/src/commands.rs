//! Upstream: src/commands.rs. Divergences:
//! - `envelope` is async, so it runs off the main thread, which draws the
//!   window, and an error can wait for the window's image.
//! - Both commands work on the main hub, where the interface's breadcrumbs
//!   and scope go: an async command runs on a worker thread, whose hub copied
//!   the main scope once, before any of them.
//! - An event the typed parser refuses, for its source maps' debug images or
//!   tags that aren't strings, is adapted and still goes through the scope
//!   (`browser`).
//! - An event that still doesn't parse goes raw to the transport, not
//!   through the client, which can't add its client report to it.

use sentry::{Breadcrumb, Client, Envelope, Hub, protocol::EnvelopeItem};
use serde::Deserialize;
use tauri::{Runtime, State, Webview};

use crate::{process::WebviewTags, transport};

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
#[allow(missing_docs)]
pub enum Buffer {
    Text(String),
    Raw(Vec<u8>),
}

#[tauri::command]
pub async fn envelope<R: Runtime>(
    webview: Webview<R>,
    sentry_client: State<'_, Client>,
    envelope: Buffer,
) -> Result<(), ()> {
    let buffer = match envelope {
        Buffer::Text(str) => str.into_bytes(),
        Buffer::Raw(vec) => vec,
    };
    forward(&sentry_client, WebviewTags::new(&webview), buffer);
    Ok(())
}

/// Sends on the interface's envelope: an event through the main hub's scope,
/// anything else through the client, and one that doesn't parse raw to the
/// transport.
fn forward(sentry_client: &Client, tags: WebviewTags, buffer: Vec<u8>) {
    let parsed = Envelope::from_slice(&buffer).or_else(|error| {
        crate::browser::adapt(&buffer)
            .ok_or(error)
            .and_then(|stripped| Envelope::from_slice(&stripped))
    });

    // sentry-rust's typed envelope parser can't yet deserialize the `debug_meta`
    // source-map images that @sentry/vite-plugin's debug-ID injection adds to
    // every event (sentry's `DebugImage` enum has no `sourcemap` variant and no
    // catch-all), so `from_slice` fails and the event would be silently dropped.
    // Forward the raw envelope bytes instead — they reach Sentry with
    // `debug_meta` intact, so server-side source-map symbolication still works.
    //
    // https://github.com/getsentry/sentry-rust/issues/1267
    if parsed.is_err() {
        transport::send_raw(buffer);
        return;
    }

    if let Ok(envelope) = parsed {
        if let Some(mut event) = envelope.event().cloned() {
            event.platform = "javascript".into();

            // These come from the Rust config, so remove what came from the
            // browser SDK
            event.release = None;
            event.environment = None;
            event.dist = None;

            // We delete the user agent header so Sentry doesn't display weird browsers
            if let Some(ref mut req) = event.request {
                req.headers.remove("User-Agent");
            }

            // We need to pull any attachments out of the envelope and add them
            // to the scope when we capture the event.
            let attachments = envelope
                .items()
                .filter_map(|item| match item {
                    EnvelopeItem::Attachment(attachment) => Some(attachment.clone()),
                    _ => None,
                })
                .collect::<Vec<_>>();

            let hub = Hub::main();
            hub.with_scope(
                |scope| {
                    tags.apply_to_scope(scope);
                    for attachment in attachments {
                        scope.add_attachment(attachment);
                    }
                },
                || {
                    hub.capture_event(event);
                },
            )
        } else {
            sentry_client.send_envelope(add_sdk_package(envelope, &tags));
        }
    }
}

fn add_sdk_package(envelope: Envelope, tags: &WebviewTags) -> Envelope {
    let mut out = Envelope::new().with_headers(envelope.headers().clone());
    for mut item in envelope.into_items() {
        if let EnvelopeItem::Transaction(ref mut transaction) = item {
            if let Some(sdk) = transaction.sdk.as_mut() {
                crate::add_sdk_package(sdk);
            }
            tags.apply(&mut transaction.tags);
        }
        out.add_item(item);
    }
    out
}

#[tauri::command]
pub fn breadcrumb(breadcrumb: Breadcrumb) {
    Hub::main().add_breadcrumb(breadcrumb);
}

#[cfg(test)]
mod tests {
    use std::{
        borrow::Cow,
        io::{BufRead, BufReader, Read, Write},
        net::TcpListener,
        sync::{Arc, mpsc},
        thread,
        time::Duration,
    };

    use sentry::{
        ClientOptions,
        protocol::{Attachment, ClientSdkInfo, Event, Transaction},
    };

    use super::*;
    use crate::Transport;

    #[test]
    fn adds_sdk_package_to_transactions() {
        let mut envelope = Envelope::new();
        envelope.add_item(Transaction {
            sdk: Some(Cow::Owned(ClientSdkInfo {
                name: "sentry.javascript.browser".into(),
                version: "10.0.0".into(),
                integrations: vec![],
                packages: vec![],
            })),
            ..Default::default()
        });
        envelope.add_item(Attachment {
            buffer: b"data".to_vec(),
            filename: "file.txt".into(),
            ..Default::default()
        });

        let tags = WebviewTags::from_labels("main-view", "main");
        let envelope = add_sdk_package(envelope, &tags);
        let items = envelope.items().collect::<Vec<_>>();
        assert_eq!(items.len(), 2);

        let EnvelopeItem::Transaction(transaction) = items[0] else {
            panic!("expected transaction");
        };
        let sdk = transaction.sdk.as_ref().expect("present");
        assert_eq!(sdk.name, "sentry.javascript.browser");
        assert!(sdk.packages.iter().any(|p| p.name == "cargo:koharu-sentry"));
        assert_eq!(transaction.tags["event.process"], "webview");
        assert_eq!(transaction.tags["tauri.webview"], "main-view");
        assert_eq!(transaction.tags["tauri.window"], "main");
    }

    /// A Sentry server on localhost, which takes each envelope and hands on
    /// its body.
    fn server() -> (String, mpsc::Receiver<Vec<u8>>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let dsn = format!("http://public@{}/1", listener.local_addr().unwrap());
        let (bodies, received) = mpsc::channel();
        thread::spawn(move || {
            for stream in listener.incoming() {
                let mut request = BufReader::new(stream.unwrap());
                let mut length = 0;
                loop {
                    let mut line = String::new();
                    request.read_line(&mut line).unwrap();
                    if line == "\r\n" {
                        break;
                    }
                    if let Some(value) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                        length = value.trim().parse().unwrap();
                    }
                }
                let mut body = vec![0; length];
                request.read_exact(&mut body).unwrap();
                request
                    .get_mut()
                    .write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 0\r\nconnection: close\r\n\r\n")
                    .unwrap();
                let _ = bodies.send(body);
            }
        });
        (dsn, received)
    }

    #[test]
    fn an_envelope_that_doesnt_parse_goes_raw_and_leaves_the_client_report_pending() {
        let (dsn, received) = server();
        let mut options = ClientOptions::new();
        options.dsn = Some(dsn.parse().unwrap());
        options.transport = Some(Arc::new(Transport));
        // An event dropped here leaves the client a report to send.
        options.before_send = Some(Arc::new(|_| None));
        let client = Client::from_config(options);
        client.capture_event(Event::default(), None);

        // An event ID that isn't one, which neither the typed parser nor
        // `browser::adapt` takes.
        let bytes = b"{}\n{\"type\":\"event\"}\n{\"event_id\":\"none\"}\n".to_vec();
        forward(
            &client,
            WebviewTags::from_labels("main", "main"),
            bytes.clone(),
        );
        let wait = Duration::from_secs(10);
        assert_eq!(received.recv_timeout(wait).unwrap(), bytes);

        client.send_envelope(Envelope::new());
        let next = received.recv_timeout(wait).unwrap();
        assert!(String::from_utf8_lossy(&next).contains("\"client_report\""));
    }
}
