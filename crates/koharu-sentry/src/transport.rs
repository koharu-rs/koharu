//! Not upstream: Sentry's default transport, finishing what this crate
//! captures. An error event gets the window's image, and an interface event
//! gets back the source maps' debug images it was parsed without. An
//! interface envelope that doesn't parse comes here raw, past the client.

use std::{
    sync::{Arc, Mutex, PoisonError, Weak},
    time::Duration,
};

use sentry::{
    Envelope, Level, TransportFactory, TransportOptions, transports::DefaultTransportFactory,
};

use crate::{browser, screenshot};

/// Sentry's default transport, adding the window's image to each error
/// event and restoring interface events' source-map debug images. Set it as
/// the client's transport.
#[derive(Debug, Default)]
pub struct Transport;

impl TransportFactory for Transport {
    fn create_transport_with_options(
        &self,
        options: TransportOptions,
    ) -> Arc<dyn sentry::Transport> {
        let transport: Arc<dyn sentry::Transport> = Arc::new(Finishing(
            DefaultTransportFactory.create_transport_with_options(options),
        ));
        *RAW.lock().unwrap_or_else(PoisonError::into_inner) = Some(Arc::downgrade(&transport));
        transport
    }
}

/// The client's transport, which [`send_raw`] reaches past the client. Weak,
/// so it goes when the client shuts down.
static RAW: Mutex<Option<Weak<dyn sentry::Transport>>> = Mutex::new(None);

/// Sends `bytes` as a raw envelope to the client's transport, past the
/// client, so its pending client report waits for the next envelope: a raw
/// one can't hold it, and sentry-types says so with `eprintln!`, which panics
/// once stderr is a closed pipe.
pub(crate) fn send_raw(bytes: Vec<u8>) {
    let transport = RAW
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .as_ref()
        .and_then(Weak::upgrade);
    if let Some(transport) = transport
        && let Ok(raw) = Envelope::from_bytes_raw(bytes)
    {
        transport.send_envelope(raw);
    }
}

struct Finishing(Arc<dyn sentry::Transport>);

impl sentry::Transport for Finishing {
    fn send_envelope(&self, mut envelope: Envelope) {
        if envelope
            .event()
            .is_some_and(|event| event.level >= Level::Error)
            && let Some(image) = screenshot::taken()
        {
            envelope.add_item(image);
        }
        self.0.send_envelope(browser::restore(envelope));
    }

    fn flush(&self, timeout: Duration) -> bool {
        self.0.flush(timeout)
    }

    fn shutdown(&self, timeout: Duration) -> bool {
        self.0.shutdown(timeout)
    }
}
