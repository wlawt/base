use std::sync::Arc;

use alloy_eips::eip2718::Encodable2718;
use reth_node_builder::{BuilderContext, components::PoolBuilder, node::FullNodeTypes};
use reth_transaction_pool::{PoolTransaction, TransactionPool};

use crate::{MempoolConfig, MempoolMetrics, WalPool};

/// Pool builder that wraps another pool builder with WAL persistence.
pub struct MempoolPoolBuilder<PB> {
    inner: PB,
    config: MempoolConfig,
    metrics: Arc<MempoolMetrics>,
}

impl<PB> MempoolPoolBuilder<PB> {
    /// Creates a new mempool pool builder wrapping the inner builder.
    pub fn new(inner: PB, config: MempoolConfig) -> Self {
        Self { inner, config, metrics: Arc::new(MempoolMetrics::default()) }
    }

    /// Sets custom metrics for the pool.
    pub fn with_metrics(mut self, metrics: Arc<MempoolMetrics>) -> Self {
        self.metrics = metrics;
        self
    }
}

impl<PB> std::fmt::Debug for MempoolPoolBuilder<PB>
where
    PB: std::fmt::Debug,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MempoolPoolBuilder")
            .field("inner", &self.inner)
            .field("config", &self.config)
            .finish()
    }
}

impl<Node, PB> PoolBuilder<Node> for MempoolPoolBuilder<PB>
where
    Node: FullNodeTypes,
    PB: PoolBuilder<Node> + Send,
    PB::Pool: TransactionPool + 'static,
    <PB::Pool as TransactionPool>::Transaction: PoolTransaction,
    <<PB::Pool as TransactionPool>::Transaction as PoolTransaction>::Consensus: Encodable2718,
{
    type Pool = WalPool<PB::Pool>;

    async fn build_pool(self, ctx: &BuilderContext<Node>) -> eyre::Result<Self::Pool> {
        let inner_pool = self.inner.build_pool(ctx).await?;
        let wal_pool = WalPool::new(inner_pool, &self.config, self.metrics)?;
        Ok(wal_pool)
    }
}
