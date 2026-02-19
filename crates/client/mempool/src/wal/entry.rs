use alloy_primitives::{Address, Bytes, TxHash};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TraceId(pub u128);

impl TraceId {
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WalEntry {
    pub trace_id: TraceId,
    pub tx_hash: TxHash,
    pub sender: Address,
    pub tx_bytes: Bytes,
    pub received_at: u64,
    pub nonce: u64,
}

impl WalEntry {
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
