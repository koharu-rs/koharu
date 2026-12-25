use std::{
    sync::{
        Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};

use anyhow::Result;

use super::{State, TRANSFERS, Transfer};
use crate::{Awake, keep_awake};

const PROGRESS_INTERVAL: Duration = Duration::from_millis(50);

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

/// A transfer in progress, and the last progress it reported.
pub(crate) struct Activity {
    id: u64,
    name: String,
    completed: AtomicU64,
    total: AtomicU64,
    reported: Mutex<Instant>,
    /// Whether it reported how it ended.
    ended: AtomicBool,
    _awake: Awake,
}

impl Activity {
    /// Starts reporting a transfer of the file `name`.
    pub(crate) fn start(name: impl Into<String>) -> Self {
        let activity = Self {
            id: NEXT_ID.fetch_add(1, Ordering::Relaxed),
            name: name.into(),
            completed: AtomicU64::new(0),
            total: AtomicU64::new(0),
            reported: Mutex::new(Instant::now()),
            ended: AtomicBool::new(false),
            _awake: keep_awake(),
        };
        activity.send(State::Running);
        activity
    }

    /// Records progress.
    pub(crate) fn progress(&self, completed: u64, total: u64) {
        self.completed.store(completed, Ordering::Relaxed);
        self.total.store(total, Ordering::Relaxed);
        self.report();
    }

    /// Records `bytes` more of a transfer in parts.
    pub(super) fn arrived(&self, bytes: u64) {
        self.completed.fetch_add(bytes, Ordering::Relaxed);
        self.report();
    }

    /// Takes back the `bytes` of a part that starts over.
    pub(super) fn lost(&self, bytes: u64) {
        self.completed.fetch_sub(bytes, Ordering::Relaxed);
    }

    /// Reports the progress so far, at most once per `PROGRESS_INTERVAL`.
    fn report(&self) {
        let mut reported = self
            .reported
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        if reported.elapsed() >= PROGRESS_INTERVAL {
            *reported = Instant::now();
            drop(reported);
            self.send(State::Running);
        }
    }

    /// Reports how the transfer ended, and passes `result` on.
    pub(crate) fn finish<T>(&self, result: Result<T>) -> Result<T> {
        match &result {
            Ok(_) => self.send(State::Finished),
            Err(error) => self.send(State::Failed(format!("{error:#}"))),
        }
        self.ended.store(true, Ordering::Relaxed);
        result
    }

    fn send(&self, state: State) {
        let _ = TRANSFERS.send(Transfer {
            id: self.id,
            name: self.name.clone(),
            completed: self.completed.load(Ordering::Relaxed),
            total: self.total.load(Ordering::Relaxed),
            state,
        });
    }
}

impl Drop for Activity {
    /// A transfer the user cancelled is dropped under way, and is over.
    fn drop(&mut self) {
        if !*self.ended.get_mut() {
            self.send(State::Finished);
        }
    }
}

#[cfg(test)]
mod tests {
    use futures::StreamExt as _;

    use super::*;
    use crate::transfers;

    #[tokio::test]
    async fn a_cancelled_transfer_is_over() {
        let states =
            transfers().filter(|transfer| futures::future::ready(transfer.name == "cancelled"));
        drop(Activity::start("cancelled"));
        let states: Vec<_> = states
            .map(|transfer| transfer.state)
            .take(2)
            .collect()
            .await;
        assert_eq!(states, [State::Running, State::Finished]);
    }
}
