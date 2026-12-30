//! Slows down whoever tries passwords or codes.

use std::{
    net::{IpAddr, Ipv4Addr, SocketAddr},
    num::NonZeroU32,
    sync::Arc,
    time::Duration,
};

use axum::{
    extract::{ConnectInfo, Request, State},
    middleware::Next,
    response::Response,
};
use backend_domain::error::AppError;
use governor::{DefaultKeyedRateLimiter, Quota};

use crate::{container::Container, problem::Problem};

const BURST: u32 = 10;
/// Five requests every two minutes.
const REFILL_ONE: Duration = Duration::from_secs(24);
/// Above this many addresses, those that could start afresh are forgotten.
const MANY_ADDRESSES: usize = 10_000;

/// Counts requests per address, in the memory of this server.
#[derive(Debug)]
pub struct RateLimiter {
    addresses: DefaultKeyedRateLimiter<IpAddr>,
}

impl RateLimiter {
    /// Starts with no address known.
    #[must_use]
    pub fn new() -> Option<Self> {
        let quota = Quota::with_period(REFILL_ONE)?.allow_burst(NonZeroU32::new(BURST)?);
        Some(Self {
            addresses: DefaultKeyedRateLimiter::keyed(quota),
        })
    }

    fn allows(&self, address: IpAddr) -> bool {
        if self.addresses.len() > MANY_ADDRESSES {
            self.addresses.retain_recent();
        }
        self.addresses.check_key(&address).is_ok()
    }
}

/// Lets a request through while its address has some left.
///
/// # Errors
///
/// `TOO_MANY_REQUESTS` with status 429.
pub async fn limit_requests(
    State(app): State<Arc<Container>>,
    request: Request,
    next: Next,
) -> Result<Response, Problem> {
    let peer = request
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map_or(IpAddr::V4(Ipv4Addr::UNSPECIFIED), |ConnectInfo(peer)| {
            peer.ip()
        });
    let address = app
        .addresses
        .resolve(request.headers(), peer, app.clock.now());
    if app
        .limiter
        .as_ref()
        .is_some_and(|limiter| !limiter.allows(address))
    {
        let detail = "Too many tries. Wait a moment";
        return Err(AppError::rate_limited("TOO_MANY_REQUESTS", detail).into());
    }
    Ok(next.run(request).await)
}
