use std::time::{Duration, Instant};

use metrics_exporter_prometheus::{Matcher, PrometheusBuilder, PrometheusHandle};
use metrics_util::MetricKindMask;

pub fn install_recorder() -> PrometheusHandle {
    const LATENCY_BUCKETS: &[f64] = &[
        0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1.0
    ];

    let handle = PrometheusBuilder::new()
        .set_buckets_for_metric(
            Matcher::Full("http_request_duration_seconds".to_string()),
            LATENCY_BUCKETS            
        )
        .expect("the buckets are valid")
        .idle_timeout(MetricKindMask::GAUGE, Some(Duration::from_secs(30)))
        .install_recorder()
        .expect("the recorder is only installed once");

    let upkeep = handle.clone();
    tokio::spawn(async move {
        loop{
            tokio::time::sleep(Duration::from_secs(5)).await;
            upkeep.run_upkeep();
        }
    });
    handle
}