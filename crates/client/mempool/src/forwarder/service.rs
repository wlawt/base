use std::sync::Arc;

use alloy_primitives::{Address, Bytes, TxHash};
use parking_lot::Mutex;
use url::Url;
use tokio::sync::mpsc;
use tracing::{debug, error, warn};

use crate::{
    lifecycle::LifecycleTracer,
    metrics::MempoolMetrics,
    wal::TraceId,
};

#[derive(Debug, Clone)]
pub struct ForwardRequest {
    pub trace_id: TraceId,
    pub tx_hash: TxHash,
    pub sender: Address,
    pub tx_bytes: Bytes,
}

pub struct TransactionForwarder {
    tx: mpsc::UnboundedSender<ForwardRequest>,
    queue_depth: Arc<Mutex<usize>>,
}

impl TransactionForwarder {
    pub fn new(
        builder_endpoints: Vec<Url>,
        max_batch_size: usize,
        forward_interval_ms: u64,
        metrics: Arc<MempoolMetrics>,
        lifecycle: Arc<LifecycleTracer>,
    ) -> Self {
        let (tx, rx) = mpsc::unbounded_channel();
        let queue_depth = Arc::new(Mutex::new(0usize));

        let task = ForwarderTask {
            builder_endpoints,
            max_batch_size,
            forward_interval_ms,
            rx,
            queue_depth: Arc::clone(&queue_depth),
            metrics,
            lifecycle,
        };

        tokio::spawn(task.run());

        Self { tx, queue_depth }
    }

    pub fn queue(&self, request: ForwardRequest) {
        *self.queue_depth.lock() += 1;
        if self.tx.send(request).is_err() {
            warn!("Forwarder task has shut down");
        }
    }

    pub fn queue_depth(&self) -> usize {
        *self.queue_depth.lock()
    }
}

impl std::fmt::Debug for TransactionForwarder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TransactionForwarder")
            .field("queue_depth", &self.queue_depth())
            .finish_non_exhaustive()
    }
}

struct ForwarderTask {
    builder_endpoints: Vec<Url>,
    max_batch_size: usize,
    forward_interval_ms: u64,
    rx: mpsc::UnboundedReceiver<ForwardRequest>,
    queue_depth: Arc<Mutex<usize>>,
    metrics: Arc<MempoolMetrics>,
    lifecycle: Arc<LifecycleTracer>,
}

impl ForwarderTask {
    async fn run(mut self) {
        let mut batch: Vec<ForwardRequest> = Vec::with_capacity(self.max_batch_size);
        let mut interval =
            tokio::time::interval(std::time::Duration::from_millis(self.forward_interval_ms));
        interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

        loop {
            tokio::select! {
                Some(req) = self.rx.recv() => {
                    batch.push(req);
                    if batch.len() >= self.max_batch_size {
                        self.forward_batch(&mut batch).await;
                    }
                }
                _ = interval.tick() => {
                    if !batch.is_empty() {
                        self.forward_batch(&mut batch).await;
                    }
                }
            }
        }
    }

    async fn forward_batch(&self, batch: &mut Vec<ForwardRequest>) {
        if self.builder_endpoints.is_empty() {
            batch.clear();
            return;
        }

        let requests = std::mem::take(batch);
        *self.queue_depth.lock() -= requests.len();
        self.metrics.forward_queue_depth.set(self.queue_depth.lock().clone() as f64);

        for endpoint in &self.builder_endpoints {
            let start = std::time::Instant::now();

            for req in &requests {
                self.lifecycle.emit_forward_attempt(
                    req.trace_id,
                    req.tx_hash,
                    req.sender,
                    endpoint.as_str(),
                );
            }

            match self.send_to_builder(endpoint, &requests).await {
                Ok(()) => {
                    let latency_ms = start.elapsed().as_millis() as f64;
                    self.metrics.forward_latency.record(latency_ms);
                    self.metrics.forward_success.increment(requests.len() as u64);

                    for req in &requests {
                        self.lifecycle.emit_forward_ack(
                            req.trace_id,
                            req.tx_hash,
                            req.sender,
                            endpoint.as_str(),
                        );
                    }

                    debug!(
                        count = requests.len(),
                        endpoint = %endpoint,
                        latency_ms,
                        "Forwarded transactions to builder"
                    );
                }
                Err(e) => {
                    self.metrics.forward_failure.increment(requests.len() as u64);

                    for req in &requests {
                        self.lifecycle.emit_forward_nack(
                            req.trace_id,
                            req.tx_hash,
                            req.sender,
                            endpoint.as_str(),
                            e.to_string(),
                        );
                    }

                    error!(?e, endpoint = %endpoint, "Failed to forward transactions");
                }
            }
        }
    }

    async fn send_to_builder(
        &self,
        _endpoint: &Url,
        _requests: &[ForwardRequest],
    ) -> Result<(), ForwardError> {
        // TODO: Implement actual RPC call to base_insertValidatedTransactions
        // For now, this is a stub that always succeeds
        Ok(())
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ForwardError {
    #[error("RPC error: {0}")]
    Rpc(String),

    #[error("Connection error: {0}")]
    Connection(String),
}
