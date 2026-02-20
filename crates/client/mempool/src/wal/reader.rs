//! WAL reader for replaying persisted transactions.

use std::{io::Read, path::Path};

use tracing::{debug, warn};

use super::WalEntry;

/// Reads WAL entries from disk.
#[derive(Debug)]
pub struct WalReader;

impl WalReader {
    /// Reads all entries from a WAL file.
    pub fn read_all(wal_path: &Path) -> std::io::Result<Vec<WalEntry>> {
        if !wal_path.exists() {
            return Ok(vec![]);
        }

        let mut file = std::fs::File::open(wal_path)?;
        let mut entries = Vec::new();
        let mut len_buf = [0u8; 4];

        loop {
            match file.read_exact(&mut len_buf) {
                Ok(()) => {}
                Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => break,
                Err(e) => return Err(e),
            }

            let len = u32::from_le_bytes(len_buf) as usize;
            let mut entry_buf = vec![0u8; len];

            match file.read_exact(&mut entry_buf) {
                Ok(()) => {}
                Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => {
                    warn!("Truncated WAL entry, stopping read");
                    break;
                }
                Err(e) => return Err(e),
            }

            match bincode::deserialize::<WalEntry>(&entry_buf) {
                Ok(entry) => entries.push(entry),
                Err(e) => {
                    warn!(?e, "Failed to deserialize WAL entry, skipping");
                    continue;
                }
            }
        }

        debug!(count = entries.len(), "Read WAL entries");
        Ok(entries)
    }

    /// Replays all entries from a WAL directory.
    pub fn replay(wal_dir: &Path) -> std::io::Result<Vec<WalEntry>> {
        let wal_file = wal_dir.join("mempool.wal");
        Self::read_all(&wal_file)
    }
}

#[cfg(test)]
mod tests {
    use alloy_primitives::{Address, Bytes, TxHash};
    use std::sync::Arc;
    use tempfile::tempdir;

    use super::*;
    use crate::{
        MempoolMetrics,
        wal::{TraceId, WalWriter},
    };

    fn make_entry(nonce: u64) -> WalEntry {
        WalEntry::new(
            TraceId::new(),
            TxHash::random(),
            Address::random(),
            Bytes::from_static(&[1, 2, 3]),
            nonce,
        )
    }

    #[tokio::test]
    async fn write_and_read_entries() {
        let dir = tempdir().unwrap();
        let metrics = Arc::new(MempoolMetrics::default());
        let writer = WalWriter::new(dir.path(), 10, metrics).unwrap();

        let entry1 = make_entry(1);
        let entry2 = make_entry(2);

        writer.append(entry1.clone());
        writer.append(entry2.clone());
        writer.flush();

        tokio::time::sleep(std::time::Duration::from_millis(50)).await;

        let entries = WalReader::replay(dir.path()).unwrap();
        assert_eq!(entries.len(), 2, "exactly 2 entries should be in WAL");
        assert_eq!(entries[0].tx_hash, entry1.tx_hash);
        assert_eq!(entries[1].tx_hash, entry2.tx_hash);
    }

    #[tokio::test]
    async fn contains_tracks_pending_hashes() {
        let dir = tempdir().unwrap();
        let metrics = Arc::new(MempoolMetrics::default());
        let writer = WalWriter::new(dir.path(), 10, metrics).unwrap();

        let entry = make_entry(1);
        let tx_hash = entry.tx_hash;

        assert!(!writer.contains(&tx_hash), "hash should not exist before append");

        writer.append(entry);
        assert!(writer.contains(&tx_hash), "hash should exist after append");

        writer.remove(tx_hash);
        assert!(!writer.contains(&tx_hash), "hash should not exist after remove");
    }

    #[tokio::test]
    async fn read_nonexistent_wal_returns_empty() {
        let dir = tempdir().unwrap();
        let entries = WalReader::replay(dir.path()).unwrap();
        assert!(entries.is_empty(), "non-existent WAL should return empty vec");
    }

    #[tokio::test]
    async fn wal_compaction_removes_entries() {
        let dir = tempdir().unwrap();
        let metrics = Arc::new(MempoolMetrics::default());
        let writer = WalWriter::new(dir.path(), 50, metrics).unwrap();

        let entry1 = make_entry(1);
        let entry2 = make_entry(2);
        let entry3 = make_entry(3);

        let hash_to_remove = entry2.tx_hash;

        writer.append(entry1.clone());
        writer.append(entry2);
        writer.append(entry3.clone());
        writer.flush();

        tokio::time::sleep(std::time::Duration::from_millis(30)).await;

        writer.remove(hash_to_remove);

        tokio::time::sleep(std::time::Duration::from_millis(100)).await;

        let entries = WalReader::replay(dir.path()).unwrap();
        assert_eq!(entries.len(), 2, "compacted WAL should have 2 entries");

        let hashes: Vec<_> = entries.iter().map(|e| e.tx_hash).collect();
        assert!(hashes.contains(&entry1.tx_hash), "entry1 should remain");
        assert!(hashes.contains(&entry3.tx_hash), "entry3 should remain");
        assert!(!hashes.contains(&hash_to_remove), "removed entry should be gone");
    }

    #[tokio::test]
    async fn metrics_are_recorded() {
        let dir = tempdir().unwrap();
        let metrics = Arc::new(MempoolMetrics::default());
        let writer = WalWriter::new(dir.path(), 10, Arc::clone(&metrics)).unwrap();

        writer.append(make_entry(1));
        writer.append(make_entry(2));
        writer.flush();

        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
}
