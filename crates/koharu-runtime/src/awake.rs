//! Keeps the computer from sleeping while long work goes on, as HandBrake
//! does while it encodes; the screen can still turn off.

use std::sync::Once;

use parking_lot::{Condvar, Mutex};

/// How many `Awake`s live.
static COUNT: Mutex<usize> = Mutex::new(0);
static CHANGED: Condvar = Condvar::new();

pub struct Awake(());

/// Keeps the computer awake until the `Awake` it gives back drops.
pub fn keep_awake() -> Awake {
    static HOLDER: Once = Once::new();
    // Windows keeps the request with the thread that made it, so one thread
    // makes and ends every request.
    HOLDER.call_once(|| drop(std::thread::spawn(hold)));
    *COUNT.lock() += 1;
    CHANGED.notify_one();
    Awake(())
}

impl Drop for Awake {
    fn drop(&mut self) {
        *COUNT.lock() -= 1;
        CHANGED.notify_one();
    }
}

fn hold() {
    let mut count = COUNT.lock();
    loop {
        CHANGED.wait_while(&mut count, |count| *count == 0);
        let _request = keepawake::Builder::default()
            .idle(true)
            .reason("Koharu is running models or downloading them")
            .app_name("Koharu")
            .create()
            .inspect_err(|error| tracing::warn!("couldn't keep the computer awake: {error}"));
        CHANGED.wait_while(&mut count, |count| *count > 0);
    }
}
