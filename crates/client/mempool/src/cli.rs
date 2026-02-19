use std::path::PathBuf;

use url::Url;

use crate::MempoolConfig;

#[derive(Debug, Clone, clap::Args)]
#[command(next_help_heading = "Mempool")]
pub struct MempoolArgs {
    #[arg(long = "mempool.wal-enabled", env = "MEMPOOL_WAL_ENABLED", default_value = "false")]
    pub wal_enabled: bool,

    #[arg(
        long = "mempool.wal-path",
        env = "MEMPOOL_WAL_PATH",
        default_value = "/var/lib/base/mempool/wal"
    )]
    pub wal_path: PathBuf,

    #[arg(
        long = "mempool.wal-flush-interval-ms",
        env = "MEMPOOL_WAL_FLUSH_INTERVAL_MS",
        default_value = "100"
    )]
    pub wal_flush_interval_ms: u64,

    #[arg(long = "mempool.builder-endpoint", env = "MEMPOOL_BUILDER_ENDPOINTS")]
    pub builder_endpoints: Vec<Url>,

    #[arg(long = "mempool.max-batch-size", env = "MEMPOOL_MAX_BATCH_SIZE", default_value = "100")]
    pub max_batch_size: usize,

    #[arg(
        long = "mempool.forward-interval-ms",
        env = "MEMPOOL_FORWARD_INTERVAL_MS",
        default_value = "50"
    )]
    pub forward_interval_ms: u64,

    #[arg(
        long = "mempool.lifecycle-logs",
        env = "MEMPOOL_LIFECYCLE_LOGS",
        default_value = "false"
    )]
    pub lifecycle_logs_enabled: bool,
}

impl From<MempoolArgs> for MempoolConfig {
    fn from(args: MempoolArgs) -> Self {
        Self {
            wal_enabled: args.wal_enabled,
            wal_path: args.wal_path,
            wal_flush_interval_ms: args.wal_flush_interval_ms,
            builder_endpoints: args.builder_endpoints,
            max_batch_size: args.max_batch_size,
            forward_interval_ms: args.forward_interval_ms,
            lifecycle_logs_enabled: args.lifecycle_logs_enabled,
        }
    }
}
