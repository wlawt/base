//! Transaction lifecycle event types.

use alloy_primitives::{Address, TxHash};
use serde::Serialize;

use crate::wal::TraceId;

/// Transaction lifecycle events emitted during processing.
///
/// Events are tagged with the transaction's trace ID for end-to-end tracking.
/// All variants share common fields: `trace_id`, `tx_hash`, `sender`, `node_id`, `timestamp`.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "event", rename_all = "SCREAMING_SNAKE_CASE")]
#[allow(missing_docs)] // Enum variant fields are self-explanatory
pub enum TxLifecycleEvent {
    /// Transaction accepted into the mempool.
    NodeAccepted {
        trace_id: TraceId,
        tx_hash: TxHash,
        sender: Address,
        node_id: String,
        timestamp: u64,
    },

    /// Transaction rejected by validation.
    NodeRejected {
        trace_id: TraceId,
        tx_hash: TxHash,
        sender: Address,
        node_id: String,
        timestamp: u64,
        reason: String,
    },

    /// Transaction persisted to WAL.
    WalDurable {
        trace_id: TraceId,
        tx_hash: TxHash,
        sender: Address,
        node_id: String,
        timestamp: u64,
    },

    /// Forward to builder attempted.
    ForwardAttempt {
        trace_id: TraceId,
        tx_hash: TxHash,
        sender: Address,
        node_id: String,
        timestamp: u64,
        builder_url: String,
    },

    /// Forward acknowledged by builder.
    ForwardAck {
        trace_id: TraceId,
        tx_hash: TxHash,
        sender: Address,
        node_id: String,
        timestamp: u64,
        builder_url: String,
    },

    /// Forward rejected by builder.
    ForwardNack {
        trace_id: TraceId,
        tx_hash: TxHash,
        sender: Address,
        node_id: String,
        timestamp: u64,
        builder_url: String,
        reason: String,
    },

    /// Transaction replayed from WAL on startup.
    ReplayWal {
        trace_id: TraceId,
        tx_hash: TxHash,
        sender: Address,
        node_id: String,
        timestamp: u64,
    },

    /// Transaction expired or evicted from pool.
    ExpiredOrEvicted {
        trace_id: TraceId,
        tx_hash: TxHash,
        sender: Address,
        node_id: String,
        timestamp: u64,
    },

    /// Transaction replaced by higher-fee transaction.
    Replaced {
        trace_id: TraceId,
        tx_hash: TxHash,
        sender: Address,
        node_id: String,
        timestamp: u64,
        replaced_by: TxHash,
    },

    /// Transaction included in a block.
    Included {
        trace_id: TraceId,
        tx_hash: TxHash,
        sender: Address,
        node_id: String,
        timestamp: u64,
        block_number: u64,
    },
}

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

impl TxLifecycleEvent {
    /// Creates a node accepted event with the current timestamp.
    pub fn node_accepted(
        trace_id: TraceId,
        tx_hash: TxHash,
        sender: Address,
        node_id: String,
    ) -> Self {
        Self::NodeAccepted { trace_id, tx_hash, sender, node_id, timestamp: now_secs() }
    }

    /// Creates a node rejected event with the current timestamp.
    pub fn node_rejected(
        trace_id: TraceId,
        tx_hash: TxHash,
        sender: Address,
        node_id: String,
        reason: String,
    ) -> Self {
        Self::NodeRejected { trace_id, tx_hash, sender, node_id, timestamp: now_secs(), reason }
    }

    /// Creates a WAL durable event with the current timestamp.
    pub fn wal_durable(
        trace_id: TraceId,
        tx_hash: TxHash,
        sender: Address,
        node_id: String,
    ) -> Self {
        Self::WalDurable { trace_id, tx_hash, sender, node_id, timestamp: now_secs() }
    }

    /// Creates a forward attempt event with the current timestamp.
    pub fn forward_attempt(
        trace_id: TraceId,
        tx_hash: TxHash,
        sender: Address,
        node_id: String,
        builder_url: String,
    ) -> Self {
        Self::ForwardAttempt {
            trace_id,
            tx_hash,
            sender,
            node_id,
            timestamp: now_secs(),
            builder_url,
        }
    }

    /// Creates a forward acknowledged event with the current timestamp.
    pub fn forward_ack(
        trace_id: TraceId,
        tx_hash: TxHash,
        sender: Address,
        node_id: String,
        builder_url: String,
    ) -> Self {
        Self::ForwardAck { trace_id, tx_hash, sender, node_id, timestamp: now_secs(), builder_url }
    }

    /// Creates a forward rejected event with the current timestamp.
    pub fn forward_nack(
        trace_id: TraceId,
        tx_hash: TxHash,
        sender: Address,
        node_id: String,
        builder_url: String,
        reason: String,
    ) -> Self {
        Self::ForwardNack {
            trace_id,
            tx_hash,
            sender,
            node_id,
            timestamp: now_secs(),
            builder_url,
            reason,
        }
    }

    /// Creates a WAL replay event with the current timestamp.
    pub fn replay_wal(
        trace_id: TraceId,
        tx_hash: TxHash,
        sender: Address,
        node_id: String,
    ) -> Self {
        Self::ReplayWal { trace_id, tx_hash, sender, node_id, timestamp: now_secs() }
    }
}
