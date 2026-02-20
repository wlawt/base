//! Mempool node runner that launches a Base node with WAL-enabled transaction pool.

use std::sync::Arc;

use base_client_node::{BaseAddOns, BaseNode, BaseNodeBuilder};
use eyre::Result;
use reth_node_builder::{NodeTypesWithDBAdapter, rpc::BasicEngineValidatorBuilder};
use reth_optimism_node::{OpEngineApiBuilder, OpEngineValidatorBuilder, args::RollupArgs, node::OpPoolBuilder};
use reth_optimism_rpc::eth::OpEthApiBuilder;
use reth_optimism_txpool::OpPooledTransaction;
use reth_provider::providers::BlockchainProvider;
use tracing::info;

use crate::{MempoolConfig, MempoolMetrics, MempoolPoolBuilder};

type MempoolProvider = BlockchainProvider<NodeTypesWithDBAdapter<BaseNode, Arc<reth_db::DatabaseEnv>>>;

type MempoolAddOns<N> = BaseAddOns<
    N,
    OpEthApiBuilder,
    OpEngineValidatorBuilder,
    OpEngineApiBuilder<OpEngineValidatorBuilder>,
    BasicEngineValidatorBuilder<OpEngineValidatorBuilder>,
>;

/// Runner for mempool nodes with WAL-enabled transaction pool.
pub struct MempoolNodeRunner {
    rollup_args: RollupArgs,
    mempool_config: MempoolConfig,
    metrics: Arc<MempoolMetrics>,
}

impl MempoolNodeRunner {
    /// Creates a new mempool node runner with the given configuration.
    pub fn new(rollup_args: RollupArgs, mempool_config: MempoolConfig) -> Self {
        Self { rollup_args, mempool_config, metrics: Arc::new(MempoolMetrics::default()) }
    }

    /// Sets custom metrics for the mempool.
    pub fn with_metrics(mut self, metrics: Arc<MempoolMetrics>) -> Self {
        self.metrics = metrics;
        self
    }

    /// Launches the mempool node and waits for shutdown.
    pub async fn run(self, builder: BaseNodeBuilder) -> Result<()> {
        let Self { rollup_args, mempool_config, metrics } = self;

        info!(
            target: "mempool",
            wal_enabled = mempool_config.wal_enabled,
            wal_path = ?mempool_config.wal_path,
            builder_endpoints = mempool_config.builder_endpoints.len(),
            "Starting mempool node"
        );

        let base_node = BaseNode::new(rollup_args);

        let op_pool_builder: OpPoolBuilder<OpPooledTransaction> =
            OpPoolBuilder::default().with_supervisor(
                base_node.args.supervisor_http.clone(),
                base_node.args.supervisor_safety_level,
            );
        let pool_builder = MempoolPoolBuilder::new(op_pool_builder, mempool_config).with_metrics(metrics);

        let components = base_node.with_pool(pool_builder);

        let handle = builder
            .with_types_and_provider::<BaseNode, MempoolProvider>()
            .with_components(components)
            .with_add_ons::<MempoolAddOns<_>>(base_node.add_ons_builder().build())
            .on_component_initialized(|_ctx| Ok(()))
            .on_node_started(|_full_node| {
                base_cli_utils::register_version_metrics!();
                Ok(())
            })
            .launch()
            .await?;

        handle.node_exit_future.await?;
        Ok(())
    }
}

impl std::fmt::Debug for MempoolNodeRunner {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MempoolNodeRunner")
            .field("wal_enabled", &self.mempool_config.wal_enabled)
            .field("wal_path", &self.mempool_config.wal_path)
            .finish()
    }
}
