//! In-memory adapters. They follow the contracts of the ports, not a script.

pub(crate) mod accounts;
pub(crate) mod courses;
pub(crate) mod payments;
pub(crate) mod profiles;

use std::sync::{
    Mutex,
    atomic::{AtomicU32, Ordering},
};

use backend_domain::ports::{Clock, IdGenerator};
use time::{Duration, OffsetDateTime};

/// A clock that moves only when a test says so.
pub(crate) struct FakeClock(Mutex<OffsetDateTime>);

impl FakeClock {
    pub(crate) fn new() -> Self {
        Self(Mutex::new(OffsetDateTime::UNIX_EPOCH))
    }

    pub(crate) fn advance(&self, by: Duration) {
        *self.0.lock().unwrap() += by;
    }
}

impl Clock for FakeClock {
    fn now(&self) -> OffsetDateTime {
        *self.0.lock().unwrap()
    }
}

/// `id-1`, `id-2` and so on.
#[derive(Default)]
pub(crate) struct FakeIds(AtomicU32);

impl IdGenerator for FakeIds {
    fn new_id(&self) -> String {
        format!("id-{}", self.0.fetch_add(1, Ordering::Relaxed) + 1)
    }
}
