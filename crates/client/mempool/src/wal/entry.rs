//! WAL entry types for transaction persistence.

use alloy_primitives::{Address, Bytes, TxHash};
use serde::{Deserialize, Serialize};

/// Unique identifier for tracing a transaction through its lifecycle.
///
/// Generated when a transaction is first received and persists through
/// WAL storage, forwarding, and inclusion events.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TraceId(pub u128);

impl TraceId {
    /// Creates a new random trace ID.
    pub fn new() -> Self {
        Self(rand::random())
    }
}

impl Default for TraceId {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for TraceId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:032x}", self.0)
    }
}

/// A Write-Ahead Log entry representing a persisted transaction.
///
/// Contains all data needed to reconstruct the transaction after a restart
/// and track it through its lifecycle.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WalEntry {
    /// Unique trace identifier for lifecycle tracking.
    pub trace_id: TraceId,
    /// Transaction hash.
    pub tx_hash: TxHash,
    /// Transaction sender address.
    pub sender: Address,
    /// RLP-encoded transaction bytes.
    pub tx_bytes: Bytes,
    /// Unix timestamp when the transaction was received.
    pub received_at: u64,
    /// Transaction nonce.
    pub nonce: u64,
}

impl WalEntry {
    /// Creates a new WAL entry with the current timestamp.
    pub fn new(
        trace_id: TraceId,
        tx_hash: TxHash,
        sender: Address,
        tx_bytes: Bytes,
        nonce: u64,
    ) -> Self {
        let received_at = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);

        Self { trace_id, tx_hash, sender, tx_bytes, received_at, nonce }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trace_id_display() {
        let id = TraceId(0x1234567890abcdef1234567890abcdef);
        assert_eq!(format!("{id}"), "1234567890abcdef1234567890abcdef");
    }

    #[test]
    fn wal_entry_serialization_roundtrip() {
        let entry = WalEntry {
            trace_id: TraceId::new(),
            tx_hash: TxHash::ZERO,
            sender: Address::ZERO,
            tx_bytes: Bytes::from_static(&[1, 2, 3]),
            received_at: 12345,
            nonce: 42,
        };

        let encoded = bincode::serialize(&entry).expect("serialize");
        let decoded: WalEntry = bincode::deserialize(&encoded).expect("deserialize");

        assert_eq!(entry.trace_id, decoded.trace_id);
        assert_eq!(entry.tx_hash, decoded.tx_hash);
        assert_eq!(entry.sender, decoded.sender);
        assert_eq!(entry.tx_bytes, decoded.tx_bytes);
        assert_eq!(entry.received_at, decoded.received_at);
        assert_eq!(entry.nonce, decoded.nonce);
    }
}
