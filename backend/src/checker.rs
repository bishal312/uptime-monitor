use std::time::{Duration, Instant};
use axum::http::request;
use tokio::{task::JoinSet, time::MissedTickBehavior};
use crate::state::AppState;

const CHECK_EVERY: Duration = Duration::from_secs(10);
const TIMEOUT: Duration = Duration::from_secs(5);

pub fn http_client() -> reqwest::Client {
    reqwest::Client::builder()
        .timeout(TIMEOUT)
        .user_agent("Pulse uptime monitor")
        .build()
        .expect("Failed to crate HTTP client")
}

