//! WAL writer with background flushing and compaction.

use std::{
    collections::HashSet,
    io::Write,
    path::{Path, PathBuf},
    sync::Arc,
};

use alloy_primitives::TxHash;
use parking_lot::Mutex;
use tokio::sync::mpsc;
use tracing::{debug, error, warn};

use super::WalEntry;
use crate::MempoolMetrics;

/// Async WAL writer with background flushing and compaction.
#[derive(Debug)]
pub struct WalWriter {
    tx: mpsc::UnboundedSender<WalCommand>,
    pending_hashes: Arc<Mutex<HashSet<TxHash>>>,
}

enum WalCommand {
    Append(WalEntry),
    Remove(TxHash),
    Flush,
    Shutdown,
}

impl WalWriter {
    /// Creates a new WAL writer and spawns the background task.
    pub fn new(
        wal_path: &Path,
        flush_interval_ms: u64,
        metrics: Arc<MempoolMetrics>,
    ) -> std::io::Result<Self> {
        std::fs::create_dir_all(wal_path)?;

        let wal_file_path = wal_path.join("mempool.wal");
        let pending_hashes = Arc::new(Mutex::new(HashSet::new()));
        let (tx, rx) = mpsc::unbounded_channel();

        let writer_task = WalWriterTask {
            wal_file_path,
            pending_hashes: Arc::clone(&pending_hashes),
            rx,
            flush_interval_ms,
            metrics,
        };

        tokio::spawn(writer_task.run());

        Ok(Self { tx, pending_hashes })
    }

    /// Appends an entry to the WAL.
    pub fn append(&self, entry: WalEntry) {
        self.pending_hashes.lock().insert(entry.tx_hash);
        if self.tx.send(WalCommand::Append(entry)).is_err() {
            warn!("WAL writer task has shut down");
        }
    }

    /// Marks a transaction for removal during compaction.
    pub fn remove(&self, tx_hash: TxHash) {
        self.pending_hashes.lock().remove(&tx_hash);
        let _ = self.tx.send(WalCommand::Remove(tx_hash));
    }

    /// Triggers an immediate flush.
    pub fn flush(&self) {
        let _ = self.tx.send(WalCommand::Flush);
    }

    /// Shuts down the writer task.
    pub fn shutdown(&self) {
        let _ = self.tx.send(WalCommand::Shutdown);
    }

    /// Checks if a transaction hash is pending in the WAL.
    pub fn contains(&self, tx_hash: &TxHash) -> bool {
        self.pending_hashes.lock().contains(tx_hash)
    }
}

struct WalWriterTask {
    wal_file_path: PathBuf,
    pending_hashes: Arc<Mutex<HashSet<TxHash>>>,
    rx: mpsc::UnboundedReceiver<WalCommand>,
    flush_interval_ms: u64,
    metrics: Arc<MempoolMetrics>,
}

impl WalWriterTask {
    async fn run(mut self) {
        let mut file = match std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.wal_file_path)
        {
            Ok(f) => f,
            Err(e) => {
                error!(?e, "Failed to open WAL file");
                return;
            }
        };

        let mut flush_interval =
            tokio::time::interval(std::time::Duration::from_millis(self.flush_interval_ms));
        flush_interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

        let mut removed_hashes: HashSet<TxHash> = HashSet::new();

        loop {
            tokio::select! {
                Some(cmd) = self.rx.recv() => {
                    match cmd {
                        WalCommand::Append(entry) => {
                            let start = std::time::Instant::now();
                            if let Err(e) = Self::write_entry(&mut file, &entry) {
                                error!(?e, tx_hash = %entry.tx_hash, "Failed to write WAL entry");
                                self.pending_hashes.lock().remove(&entry.tx_hash);
                            } else {
                                self.metrics.wal_writes.increment(1);
                                self.metrics.wal_write_duration.record(start.elapsed().as_micros() as f64);
                                debug!(tx_hash = %entry.tx_hash, "WAL entry written");
                            }
                        }
                        WalCommand::Remove(tx_hash) => {
                            removed_hashes.insert(tx_hash);
                        }
                        WalCommand::Flush => {
                            if let Err(e) = file.flush() {
                                error!(?e, "Failed to flush WAL");
                            }
                        }
                        WalCommand::Shutdown => {
                            let _ = file.flush();
                            debug!("WAL writer shutting down");
                            break;
                        }
                    }
                }
                _ = flush_interval.tick() => {
                    if let Err(e) = file.flush() {
                        error!(?e, "Failed to flush WAL on interval");
                    }

                    if !removed_hashes.is_empty() {
                        if let Err(e) = self.compact(&removed_hashes) {
                            error!(?e, "Failed to compact WAL");
                        }
                        removed_hashes.clear();
                    }
                }
            }
        }
    }

    fn write_entry(file: &mut std::fs::File, entry: &WalEntry) -> std::io::Result<()> {
        let encoded = bincode::serialize(entry)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;

        let len = encoded.len() as u32;
        file.write_all(&len.to_le_bytes())?;
        file.write_all(&encoded)?;
        Ok(())
    }

    fn compact(&self, removed: &HashSet<TxHash>) -> std::io::Result<()> {
        use super::WalReader;

        let entries = WalReader::read_all(&self.wal_file_path)?;
        let filtered: Vec<_> = entries.into_iter().filter(|e| !removed.contains(&e.tx_hash)).collect();

        let tmp_path = self.wal_file_path.with_extension("wal.tmp");
        {
            let mut tmp_file = std::fs::File::create(&tmp_path)?;
            for entry in &filtered {
                Self::write_entry(&mut tmp_file, entry)?;
            }
            tmp_file.flush()?;
        }

        std::fs::rename(&tmp_path, &self.wal_file_path)?;

        let mut pending = self.pending_hashes.lock();
        pending.clear();
        pending.extend(filtered.iter().map(|e| e.tx_hash));

        debug!(remaining = filtered.len(), "WAL compacted");
        Ok(())
    }
}
