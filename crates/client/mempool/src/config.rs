use std::path::PathBuf;

use url::Url;

#[derive(Debug, Clone)]
pub struct MempoolConfig {
    pub builder_endpoints: Vec<Url>,
    pub wal_path: PathBuf,
    pub max_batch_size: usize,
    pub wal_flush_interval_ms: u64,
    pub forward_interval_ms: u64,
    pub lifecycle_logs_enabled: bool,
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
