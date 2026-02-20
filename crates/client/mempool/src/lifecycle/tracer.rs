//! Transaction lifecycle event tracer.

use std::sync::Arc;

use alloy_primitives::{Address, TxHash};
use parking_lot::RwLock;
use tracing::info;

use super::TxLifecycleEvent;
use crate::wal::TraceId;

/// Emits transaction lifecycle events and tracks trace IDs.
pub struct LifecycleTracer {
    node_id: String,
    logs_enabled: bool,
    trace_ids: Arc<RwLock<std::collections::HashMap<TxHash, TraceId>>>,
}

impl LifecycleTracer {
    /// Creates a new lifecycle tracer.
    pub fn new(node_id: String, logs_enabled: bool) -> Self {
        Self {
            node_id,
            logs_enabled,
            trace_ids: Arc::new(RwLock::new(std::collections::HashMap::new())),
        }
    }

    /// Registers a trace ID for a transaction hash.
    pub fn register_trace_id(&self, tx_hash: TxHash, trace_id: TraceId) {
        self.trace_ids.write().insert(tx_hash, trace_id);
    }

    /// Gets the trace ID for a transaction hash.
    pub fn get_trace_id(&self, tx_hash: &TxHash) -> Option<TraceId> {
        self.trace_ids.read().get(tx_hash).copied()
    }

    /// Removes and returns the trace ID for a transaction hash.
    pub fn remove_trace_id(&self, tx_hash: &TxHash) -> Option<TraceId> {
        self.trace_ids.write().remove(tx_hash)
    }

    /// Emits a lifecycle event if logging is enabled.
    pub fn emit(&self, event: TxLifecycleEvent) {
        if self.logs_enabled {
            info!(target: "mempool::lifecycle", event = ?event);
        }
    }

    /// Emits a node accepted event.
    pub fn emit_node_accepted(&self, trace_id: TraceId, tx_hash: TxHash, sender: Address) {
        self.register_trace_id(tx_hash, trace_id);
        self.emit(TxLifecycleEvent::node_accepted(trace_id, tx_hash, sender, self.node_id.clone()));
    }

    /// Emits a node rejected event.
    pub fn emit_node_rejected(
        &self,
        trace_id: TraceId,
        tx_hash: TxHash,
        sender: Address,
        reason: String,
    ) {
        self.emit(TxLifecycleEvent::node_rejected(
            trace_id,
            tx_hash,
            sender,
            self.node_id.clone(),
            reason,
        ));
    }

    /// Emits a WAL durable event.
    pub fn emit_wal_durable(&self, trace_id: TraceId, tx_hash: TxHash, sender: Address) {
        self.emit(TxLifecycleEvent::wal_durable(trace_id, tx_hash, sender, self.node_id.clone()));
    }

    /// Emits a forward attempt event.
    pub fn emit_forward_attempt(
        &self,
        trace_id: TraceId,
        tx_hash: TxHash,
        sender: Address,
        builder_url: &str,
    ) {
        self.emit(TxLifecycleEvent::forward_attempt(
            trace_id,
            tx_hash,
            sender,
            self.node_id.clone(),
            builder_url.to_string(),
        ));
    }

    /// Emits a forward acknowledged event.
    pub fn emit_forward_ack(
        &self,
        trace_id: TraceId,
        tx_hash: TxHash,
        sender: Address,
        builder_url: &str,
    ) {
        self.emit(TxLifecycleEvent::forward_ack(
            trace_id,
            tx_hash,
            sender,
            self.node_id.clone(),
            builder_url.to_string(),
        ));
    }

    /// Emits a forward rejected event.
    pub fn emit_forward_nack(
        &self,
        trace_id: TraceId,
        tx_hash: TxHash,
        sender: Address,
        builder_url: &str,
        reason: String,
    ) {
        self.emit(TxLifecycleEvent::forward_nack(
            trace_id,
            tx_hash,
            sender,
            self.node_id.clone(),
            builder_url.to_string(),
            reason,
        ));
    }

    /// Emits a WAL replay event.
    pub fn emit_replay_wal(&self, trace_id: TraceId, tx_hash: TxHash, sender: Address) {
        self.register_trace_id(tx_hash, trace_id);
        self.emit(TxLifecycleEvent::replay_wal(trace_id, tx_hash, sender, self.node_id.clone()));
    }

    /// Returns the node ID.
    pub fn node_id(&self) -> &str {
        &self.node_id
    }
}

impl std::fmt::Debug for LifecycleTracer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LifecycleTracer")
            .field("node_id", &self.node_id)
            .field("logs_enabled", &self.logs_enabled)
            .finish_non_exhaustive()
    }
}
