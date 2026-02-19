use metrics::{Counter, Gauge, Histogram};
use metrics_derive::Metrics;

#[derive(Metrics, Clone)]
#[metrics(scope = "mempool")]
pub struct MempoolMetrics {
    #[metric(describe = "Number of transactions written to WAL")]
    pub wal_writes: Counter,

    #[metric(describe = "WAL write latency in microseconds")]
    pub wal_write_duration: Histogram,

    #[metric(describe = "WAL size in entries")]
    pub wal_size: Gauge,

    #[metric(describe = "Forward queue depth")]
    pub forward_queue_depth: Gauge,

    #[metric(describe = "Forwarding latency in milliseconds")]
    pub forward_latency: Histogram,

    #[metric(describe = "Transactions forwarded successfully")]
    pub forward_success: Counter,

    #[metric(describe = "Transactions failed to forward")]
    pub forward_failure: Counter,

    #[metric(describe = "Transactions evicted from pool")]
    pub tx_evicted: Counter,
}
