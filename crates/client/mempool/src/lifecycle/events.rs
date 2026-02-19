use alloy_primitives::{Address, TxHash};
use serde::Serialize;

use crate::wal::TraceId;

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "event", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TxLifecycleEvent {
    NodeAccepted {
        trace_id: TraceId,
        tx_hash: TxHash,
        sender: Address,
        node_id: String,
        timestamp: u64,
    },

    NodeRejected {
        trace_id: TraceId,
        tx_hash: TxHash,
        sender: Address,
        node_id: String,
        timestamp: u64,
        reason: String,
    },

    WalDurable {
        trace_id: TraceId,
        tx_hash: TxHash,
        sender: Address,
        node_id: String,
        timestamp: u64,
    },

    ForwardAttempt {
        trace_id: TraceId,
        tx_hash: TxHash,
        sender: Address,
        node_id: String,
        timestamp: u64,
        builder_url: String,
    },

    ForwardAck {
        trace_id: TraceId,
        tx_hash: TxHash,
        sender: Address,
        node_id: String,
        timestamp: u64,
        builder_url: String,
    },

    ForwardNack {
        trace_id: TraceId,
        tx_hash: TxHash,
        sender: Address,
        node_id: String,
        timestamp: u64,
        builder_url: String,
        reason: String,
    },

    ReplayWal {
        trace_id: TraceId,
        tx_hash: TxHash,
        sender: Address,
        node_id: String,
        timestamp: u64,
    },

    ExpiredOrEvicted {
        trace_id: TraceId,
        tx_hash: TxHash,
        sender: Address,
        node_id: String,
        timestamp: u64,
    },

    Replaced {
        trace_id: TraceId,
        tx_hash: TxHash,
        sender: Address,
        node_id: String,
        timestamp: u64,
        replaced_by: TxHash,
    },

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
    pub fn node_accepted(
        trace_id: TraceId,
        tx_hash: TxHash,
        sender: Address,
        node_id: String,
    ) -> Self {
        Self::NodeAccepted { trace_id, tx_hash, sender, node_id, timestamp: now_secs() }
    }

    pub fn node_rejected(
        trace_id: TraceId,
        tx_hash: TxHash,
        sender: Address,
        node_id: String,
        reason: String,
    ) -> Self {
        Self::NodeRejected { trace_id, tx_hash, sender, node_id, timestamp: now_secs(), reason }
    }

    pub fn wal_durable(
        trace_id: TraceId,
        tx_hash: TxHash,
        sender: Address,
        node_id: String,
    ) -> Self {
        Self::WalDurable { trace_id, tx_hash, sender, node_id, timestamp: now_secs() }
    }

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

    pub fn forward_ack(
        trace_id: TraceId,
        tx_hash: TxHash,
        sender: Address,
        node_id: String,
        builder_url: String,
    ) -> Self {
        Self::ForwardAck { trace_id, tx_hash, sender, node_id, timestamp: now_secs(), builder_url }
    }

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

    pub fn replay_wal(
        trace_id: TraceId,
        tx_hash: TxHash,
        sender: Address,
        node_id: String,
    ) -> Self {
        Self::ReplayWal { trace_id, tx_hash, sender, node_id, timestamp: now_secs() }
    }
}
