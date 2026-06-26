use std::{
    collections::HashMap,
    net::IpAddr,
    sync::Mutex,
    time::{Duration, Instant},
};

use axum::{
    body::Body,
    extract::State,
    http::Request,
    middleware::Next,
    response::Response,
};

use crate::{errors::SparkError, server::app_state::AppState};

#[derive(Debug)]
pub struct RateLimiter {
    limit: u32,
    window: Duration,
    buckets: Mutex<HashMap<IpAddr, Bucket>>,
}

#[derive(Debug, Clone)]
struct Bucket {
    count: u32,
    started: Instant,
}

impl RateLimiter {
    pub fn new(limit: u32) -> Self {
        Self {
            limit,
            window: Duration::from_secs(60),
            buckets: Mutex::new(HashMap::new()),
        }
    }

    pub fn check(&self, ip: IpAddr) -> bool {
        let mut buckets = self.buckets.lock().expect("rate limiter lock poisoned");
        let bucket = buckets.entry(ip).or_insert(Bucket {
            count: 0,
            started: Instant::now(),
        });
        if bucket.started.elapsed() > self.window {
            bucket.count = 0;
            bucket.started = Instant::now();
        }
        bucket.count += 1;
        bucket.count <= self.limit
    }
}

pub async fn enforce(
    State(state): State<AppState>,
    request: Request<Body>,
    next: Next,
) -> Result<Response, SparkError> {
    if let Some(limiter) = &state.rate_limiter {
        let ip = IpAddr::from([127, 0, 0, 1]);
        if !limiter.check(ip) {
            return Err(SparkError::RateLimited);
        }
    }
    Ok(next.run(request).await)
}
