use std::path::PathBuf;

use url::Url;

/// Configuration for the mempool WAL and transaction forwarding.
#[derive(Debug, Clone)]
pub struct MempoolConfig {
    /// Builder RPC endpoints to forward transactions to.
    pub builder_endpoints: Vec<Url>,
    /// Path to the WAL directory.
    pub wal_path: PathBuf,
    /// Maximum transactions per forwarding batch.
    pub max_batch_size: usize,
    /// Interval between WAL flushes in milliseconds.
    pub wal_flush_interval_ms: u64,
    /// Interval between forwarding batches in milliseconds.
    pub forward_interval_ms: u64,
    /// Enable lifecycle event logging.
    pub lifecycle_logs_enabled: bool,
    /// Enable WAL persistence.
    pub wal_enabled: bool,
}

impl Default for MempoolConfig {
    fn default() -> Self {
        Self {
            builder_endpoints: vec![],
            wal_path: PathBuf::from("/var/lib/base/mempool/wal"),
            max_batch_size: 100,
            wal_flush_interval_ms: 100,
            forward_interval_ms: 50,
            lifecycle_logs_enabled: false,
            wal_enabled: false,
        }
    }
}
