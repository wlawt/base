use std::sync::Arc;

use base_client_node::{BaseNodeExtension, BaseNodeRunner, FromExtensionConfig, NodeHooks};
use eyre::Result;
use reth_optimism_node::args::RollupArgs;
use tracing::info;

use crate::{MempoolConfig, MempoolMetrics, WalWriter};

#[derive(Debug)]
pub struct MempoolExtension {
    config: MempoolConfig,
    metrics: Arc<MempoolMetrics>,
}

impl MempoolExtension {
    pub fn new(config: MempoolConfig) -> Self {
        Self { config, metrics: Arc::new(MempoolMetrics::default()) }
    }

    pub fn with_metrics(mut self, metrics: Arc<MempoolMetrics>) -> Self {
        self.metrics = metrics;
        self
    }
}

impl BaseNodeExtension for MempoolExtension {
    fn apply(self: Box<Self>, hooks: NodeHooks) -> NodeHooks {
        let config = self.config;
        let metrics = self.metrics;

        if !config.wal_enabled {
            info!(target: "mempool", "WAL persistence disabled");
            return hooks;
        }

        hooks.add_node_started_hook(move |_ctx| {
            info!(target: "mempool", wal_path = ?config.wal_path, "WAL persistence enabled");

            if let Err(e) =
                WalWriter::new(&config.wal_path, config.wal_flush_interval_ms, Arc::clone(&metrics))
            {
                tracing::error!(target: "mempool", ?e, "Failed to initialize WAL writer");
            }

            Ok(())
        })
    }
}

impl FromExtensionConfig for MempoolExtension {
    type Config = MempoolConfig;

    fn from_config(config: Self::Config) -> Self {
        Self::new(config)
    }
}

pub struct MempoolNodeRunner {
    inner: BaseNodeRunner,
    mempool_config: MempoolConfig,
}

impl MempoolNodeRunner {
    pub fn new(rollup_args: RollupArgs, mempool_config: MempoolConfig) -> Self {
        Self { inner: BaseNodeRunner::new(rollup_args), mempool_config }
    }

    pub fn install_ext<T: FromExtensionConfig + 'static>(&mut self, config: T::Config) {
        self.inner.install_ext::<T>(config);
    }

    pub async fn run(mut self, builder: base_client_node::BaseNodeBuilder) -> Result<()> {
        self.inner.install_ext::<MempoolExtension>(self.mempool_config);
        self.inner.run(builder).await
    }
}

impl std::fmt::Debug for MempoolNodeRunner {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MempoolNodeRunner").finish()
    }
}
