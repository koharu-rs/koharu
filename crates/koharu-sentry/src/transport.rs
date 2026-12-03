//! Not upstream: Sentry's default transport, finishing what this crate
//! captures. An error event gets the window's image, and an interface event
//! gets back the source maps' debug images it was parsed without.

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

/// The client's transport, for [`send_raw`].
static RAW: Mutex<Option<Weak<dyn sentry::Transport>>> = Mutex::new(None);

/// Sends `bytes` as a raw envelope to the client's transport, past the
/// client: the client adds its pending client report to each envelope it
/// sends, which a raw one can't hold, and sentry-types says so with
/// `eprintln!`, a panic once stderr is a closed pipe. The report waits for
/// the next envelope.
pub(crate) fn send_raw(bytes: Vec<u8>) {
    let transport = (RAW.lock().unwrap_or_else(PoisonError::into_inner))
        .as_ref()
        .and_then(Weak::upgrade);
    if let (Ok(raw), Some(transport)) = (Envelope::from_bytes_raw(bytes), transport) {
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
