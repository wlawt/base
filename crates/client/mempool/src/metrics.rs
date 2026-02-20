use metrics::{Counter, Gauge, Histogram};
use metrics_derive::Metrics;

/// Prometheus metrics for mempool operations.
#[derive(Metrics, Clone)]
#[metrics(scope = "mempool")]
pub struct MempoolMetrics {
    /// Number of transactions written to WAL.
    #[metric(describe = "Number of transactions written to WAL")]
    pub wal_writes: Counter,

    /// WAL write latency in microseconds.
    #[metric(describe = "WAL write latency in microseconds")]
    pub wal_write_duration: Histogram,

    /// WAL size in entries.
    #[metric(describe = "WAL size in entries")]
    pub wal_size: Gauge,

    /// Forward queue depth.
    #[metric(describe = "Forward queue depth")]
    pub forward_queue_depth: Gauge,

    /// Forwarding latency in milliseconds.
    #[metric(describe = "Forwarding latency in milliseconds")]
    pub forward_latency: Histogram,

    /// Transactions forwarded successfully.
    #[metric(describe = "Transactions forwarded successfully")]
    pub forward_success: Counter,

    /// Transactions failed to forward.
    #[metric(describe = "Transactions failed to forward")]
    pub forward_failure: Counter,

    /// Transactions evicted from pool.
    #[metric(describe = "Transactions evicted from pool")]
    pub tx_evicted: Counter,
}
