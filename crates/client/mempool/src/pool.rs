use std::{collections::HashSet, sync::Arc};

use alloy_consensus::Transaction;
use alloy_eips::{
    eip2718::Encodable2718,
    eip4844::{BlobAndProofV1, BlobAndProofV2},
    eip7594::BlobTransactionSidecarVariant,
};
use alloy_primitives::{Address, Bytes, TxHash, B256};
use reth_eth_wire_types::HandleMempoolData;
use reth_primitives_traits::Recovered;
use reth_transaction_pool::{
    AddedTransactionOutcome, AllPoolTransactions, AllTransactionsEvents, BestTransactions,
    BestTransactionsAttributes, BlockInfo, GetPooledTransactionLimit, NewBlobSidecar,
    NewTransactionEvent, PoolResult, PoolSize, PoolTransaction, PropagatedTransactions,
    TransactionEvents, TransactionListenerKind, TransactionOrigin, TransactionPool,
    ValidPoolTransaction, blobstore::BlobStoreError,
};
use tokio::sync::mpsc::Receiver;

use crate::{
    MempoolConfig, MempoolMetrics,
    forwarder::{ForwardRequest, TransactionForwarder},
    lifecycle::LifecycleTracer,
    wal::{TraceId, WalEntry, WalWriter},
};

/// Transaction pool wrapper that persists transactions to WAL before accepting.
pub struct WalPool<P: TransactionPool> {
    inner: P,
    wal: Option<WalWriter>,
    forwarder: Option<TransactionForwarder>,
    lifecycle: Arc<LifecycleTracer>,
    metrics: Arc<MempoolMetrics>,
}

impl<P: TransactionPool> WalPool<P>
where
    P::Transaction: PoolTransaction,
    <P::Transaction as PoolTransaction>::Consensus: Encodable2718,
{
    /// Creates a new WAL-enabled pool wrapping the inner pool.
    pub fn new(
        inner: P,
        config: &MempoolConfig,
        metrics: Arc<MempoolMetrics>,
    ) -> std::io::Result<Self> {
        let node_id = format!("mempool-{}", rand::random::<u32>());
        let lifecycle = Arc::new(LifecycleTracer::new(node_id, config.lifecycle_logs_enabled));

        let wal = if config.wal_enabled {
            Some(WalWriter::new(&config.wal_path, config.wal_flush_interval_ms, Arc::clone(&metrics))?)
        } else {
            None
        };

        let forwarder = if !config.builder_endpoints.is_empty() {
            Some(TransactionForwarder::new(
                config.builder_endpoints.clone(),
                config.max_batch_size,
                config.forward_interval_ms,
                Arc::clone(&metrics),
                Arc::clone(&lifecycle),
            ))
        } else {
            None
        };

        Ok(Self { inner, wal, forwarder, lifecycle, metrics })
    }

    /// Returns a reference to the inner pool.
    pub fn inner(&self) -> &P {
        &self.inner
    }

    fn on_transaction_added(&self, tx: &P::Transaction) {
        let tx_hash = *tx.hash();
        let sender = tx.sender();
        let nonce = tx.nonce();
        let trace_id = TraceId::new();

        // Encode transaction bytes using EIP-2718 encoding via the consensus type
        let consensus_tx = tx.clone_into_consensus();
        let tx_bytes = Bytes::from(consensus_tx.inner().encoded_2718());

        self.lifecycle.emit_node_accepted(trace_id, tx_hash, sender);

        if let Some(ref wal) = self.wal {
            let entry = WalEntry::new(trace_id, tx_hash, sender, tx_bytes.clone(), nonce);
            wal.append(entry);
            self.lifecycle.emit_wal_durable(trace_id, tx_hash, sender);
        }

        if let Some(ref forwarder) = self.forwarder {
            forwarder.queue(ForwardRequest {
                trace_id,
                tx_hash,
                sender,
                tx_bytes,
            });
        }
    }

    fn on_transaction_removed(&self, tx_hash: TxHash) {
        if let Some(ref wal) = self.wal {
            wal.remove(tx_hash);
        }
        self.lifecycle.remove_trace_id(&tx_hash);
    }
}

impl<P: TransactionPool> std::fmt::Debug for WalPool<P> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WalPool")
            .field("wal_enabled", &self.wal.is_some())
            .field("forwarder_enabled", &self.forwarder.is_some())
            .finish_non_exhaustive()
    }
}

impl<P: TransactionPool> Clone for WalPool<P> {
    fn clone(&self) -> Self {
        Self {
            inner: self.inner.clone(),
            wal: None,
            forwarder: None,
            lifecycle: Arc::clone(&self.lifecycle),
            metrics: Arc::clone(&self.metrics),
        }
    }
}

impl<P: TransactionPool + 'static> TransactionPool for WalPool<P>
where
    P::Transaction: PoolTransaction,
    <P::Transaction as PoolTransaction>::Consensus: Encodable2718,
{
    type Transaction = P::Transaction;

    fn pool_size(&self) -> PoolSize {
        self.inner.pool_size()
    }

    fn block_info(&self) -> BlockInfo {
        self.inner.block_info()
    }

    async fn add_transaction_and_subscribe(
        &self,
        origin: TransactionOrigin,
        transaction: Self::Transaction,
    ) -> PoolResult<TransactionEvents> {
        let result = self.inner.add_transaction_and_subscribe(origin, transaction.clone()).await;
        if result.is_ok() {
            self.on_transaction_added(&transaction);
        }
        result
    }

    async fn add_transaction(
        &self,
        origin: TransactionOrigin,
        transaction: Self::Transaction,
    ) -> PoolResult<AddedTransactionOutcome> {
        let result = self.inner.add_transaction(origin, transaction.clone()).await;
        if result.is_ok() {
            self.on_transaction_added(&transaction);
        }
        result
    }

    async fn add_transactions(
        &self,
        origin: TransactionOrigin,
        transactions: Vec<Self::Transaction>,
    ) -> Vec<PoolResult<AddedTransactionOutcome>> {
        let txs_clone = transactions.clone();
        let results = self.inner.add_transactions(origin, transactions).await;
        for (tx, result) in txs_clone.iter().zip(results.iter()) {
            if result.is_ok() {
                self.on_transaction_added(tx);
            }
        }
        results
    }

    fn transaction_event_listener(&self, tx_hash: TxHash) -> Option<TransactionEvents> {
        self.inner.transaction_event_listener(tx_hash)
    }

    fn all_transactions_event_listener(&self) -> AllTransactionsEvents<Self::Transaction> {
        self.inner.all_transactions_event_listener()
    }

    fn pending_transactions_listener_for(&self, kind: TransactionListenerKind) -> Receiver<TxHash> {
        self.inner.pending_transactions_listener_for(kind)
    }

    fn new_transactions_listener(&self) -> Receiver<NewTransactionEvent<Self::Transaction>> {
        self.inner.new_transactions_listener()
    }

    fn blob_transaction_sidecars_listener(&self) -> Receiver<NewBlobSidecar> {
        self.inner.blob_transaction_sidecars_listener()
    }

    fn new_transactions_listener_for(
        &self,
        kind: TransactionListenerKind,
    ) -> Receiver<NewTransactionEvent<Self::Transaction>> {
        self.inner.new_transactions_listener_for(kind)
    }

    fn pooled_transaction_hashes(&self) -> Vec<TxHash> {
        self.inner.pooled_transaction_hashes()
    }

    fn pooled_transaction_hashes_max(&self, max: usize) -> Vec<TxHash> {
        self.inner.pooled_transaction_hashes_max(max)
    }

    fn pooled_transactions(&self) -> Vec<Arc<ValidPoolTransaction<Self::Transaction>>> {
        self.inner.pooled_transactions()
    }

    fn pooled_transactions_max(
        &self,
        max: usize,
    ) -> Vec<Arc<ValidPoolTransaction<Self::Transaction>>> {
        self.inner.pooled_transactions_max(max)
    }

    fn get_pooled_transaction_elements(
        &self,
        tx_hashes: Vec<TxHash>,
        limit: GetPooledTransactionLimit,
    ) -> Vec<<Self::Transaction as PoolTransaction>::Pooled> {
        self.inner.get_pooled_transaction_elements(tx_hashes, limit)
    }

    fn append_pooled_transaction_elements(
        &self,
        tx_hashes: &[TxHash],
        limit: GetPooledTransactionLimit,
        out: &mut Vec<<Self::Transaction as PoolTransaction>::Pooled>,
    ) {
        self.inner.append_pooled_transaction_elements(tx_hashes, limit, out)
    }

    fn get_pooled_transaction_element(
        &self,
        tx_hash: TxHash,
    ) -> Option<Recovered<<Self::Transaction as PoolTransaction>::Pooled>> {
        self.inner.get_pooled_transaction_element(tx_hash)
    }

    fn best_transactions(
        &self,
    ) -> Box<dyn BestTransactions<Item = Arc<ValidPoolTransaction<Self::Transaction>>>> {
        self.inner.best_transactions()
    }

    fn best_transactions_with_attributes(
        &self,
        attr: BestTransactionsAttributes,
    ) -> Box<dyn BestTransactions<Item = Arc<ValidPoolTransaction<Self::Transaction>>>> {
        self.inner.best_transactions_with_attributes(attr)
    }

    fn pending_transactions(&self) -> Vec<Arc<ValidPoolTransaction<Self::Transaction>>> {
        self.inner.pending_transactions()
    }

    fn pending_transactions_max(
        &self,
        max: usize,
    ) -> Vec<Arc<ValidPoolTransaction<Self::Transaction>>> {
        self.inner.pending_transactions_max(max)
    }

    fn queued_transactions(&self) -> Vec<Arc<ValidPoolTransaction<Self::Transaction>>> {
        self.inner.queued_transactions()
    }

    fn pending_and_queued_txn_count(&self) -> (usize, usize) {
        self.inner.pending_and_queued_txn_count()
    }

    fn all_transactions(&self) -> AllPoolTransactions<Self::Transaction> {
        self.inner.all_transactions()
    }

    fn all_transaction_hashes(&self) -> Vec<TxHash> {
        self.inner.all_transaction_hashes()
    }

    fn remove_transactions(
        &self,
        hashes: Vec<TxHash>,
    ) -> Vec<Arc<ValidPoolTransaction<Self::Transaction>>> {
        for hash in &hashes {
            self.on_transaction_removed(*hash);
        }
        self.inner.remove_transactions(hashes)
    }

    fn remove_transactions_and_descendants(
        &self,
        hashes: Vec<TxHash>,
    ) -> Vec<Arc<ValidPoolTransaction<Self::Transaction>>> {
        for hash in &hashes {
            self.on_transaction_removed(*hash);
        }
        self.inner.remove_transactions_and_descendants(hashes)
    }

    fn remove_transactions_by_sender(
        &self,
        sender: Address,
    ) -> Vec<Arc<ValidPoolTransaction<Self::Transaction>>> {
        let removed = self.inner.remove_transactions_by_sender(sender);
        for tx in &removed {
            self.on_transaction_removed(*tx.hash());
        }
        removed
    }

    fn retain_unknown<A>(&self, announcement: &mut A)
    where
        A: HandleMempoolData,
    {
        self.inner.retain_unknown(announcement)
    }

    fn get(&self, tx_hash: &TxHash) -> Option<Arc<ValidPoolTransaction<Self::Transaction>>> {
        self.inner.get(tx_hash)
    }

    fn get_all(&self, txs: Vec<TxHash>) -> Vec<Arc<ValidPoolTransaction<Self::Transaction>>> {
        self.inner.get_all(txs)
    }

    fn on_propagated(&self, txs: PropagatedTransactions) {
        self.inner.on_propagated(txs)
    }

    fn get_transactions_by_sender(
        &self,
        sender: Address,
    ) -> Vec<Arc<ValidPoolTransaction<Self::Transaction>>> {
        self.inner.get_transactions_by_sender(sender)
    }

    fn get_pending_transactions_with_predicate(
        &self,
        predicate: impl FnMut(&ValidPoolTransaction<Self::Transaction>) -> bool,
    ) -> Vec<Arc<ValidPoolTransaction<Self::Transaction>>> {
        self.inner.get_pending_transactions_with_predicate(predicate)
    }

    fn get_pending_transactions_by_sender(
        &self,
        sender: Address,
    ) -> Vec<Arc<ValidPoolTransaction<Self::Transaction>>> {
        self.inner.get_pending_transactions_by_sender(sender)
    }

    fn get_queued_transactions_by_sender(
        &self,
        sender: Address,
    ) -> Vec<Arc<ValidPoolTransaction<Self::Transaction>>> {
        self.inner.get_queued_transactions_by_sender(sender)
    }

    fn get_highest_transaction_by_sender(
        &self,
        sender: Address,
    ) -> Option<Arc<ValidPoolTransaction<Self::Transaction>>> {
        self.inner.get_highest_transaction_by_sender(sender)
    }

    fn get_highest_consecutive_transaction_by_sender(
        &self,
        sender: Address,
        on_chain_nonce: u64,
    ) -> Option<Arc<ValidPoolTransaction<Self::Transaction>>> {
        self.inner.get_highest_consecutive_transaction_by_sender(sender, on_chain_nonce)
    }

    fn get_transaction_by_sender_and_nonce(
        &self,
        sender: Address,
        nonce: u64,
    ) -> Option<Arc<ValidPoolTransaction<Self::Transaction>>> {
        self.inner.get_transaction_by_sender_and_nonce(sender, nonce)
    }

    fn get_transactions_by_origin(
        &self,
        origin: TransactionOrigin,
    ) -> Vec<Arc<ValidPoolTransaction<Self::Transaction>>> {
        self.inner.get_transactions_by_origin(origin)
    }

    fn get_pending_transactions_by_origin(
        &self,
        origin: TransactionOrigin,
    ) -> Vec<Arc<ValidPoolTransaction<Self::Transaction>>> {
        self.inner.get_pending_transactions_by_origin(origin)
    }

    fn unique_senders(&self) -> HashSet<Address> {
        self.inner.unique_senders()
    }

    fn get_blob(&self, tx_hash: TxHash) -> Result<Option<Arc<BlobTransactionSidecarVariant>>, BlobStoreError> {
        self.inner.get_blob(tx_hash)
    }

    fn get_all_blobs(
        &self,
        tx_hashes: Vec<TxHash>,
    ) -> Result<Vec<(TxHash, Arc<BlobTransactionSidecarVariant>)>, BlobStoreError> {
        self.inner.get_all_blobs(tx_hashes)
    }

    fn get_all_blobs_exact(
        &self,
        tx_hashes: Vec<TxHash>,
    ) -> Result<Vec<Arc<BlobTransactionSidecarVariant>>, BlobStoreError> {
        self.inner.get_all_blobs_exact(tx_hashes)
    }

    fn get_blobs_for_versioned_hashes_v1(
        &self,
        versioned_hashes: &[B256],
    ) -> Result<Vec<Option<BlobAndProofV1>>, BlobStoreError> {
        self.inner.get_blobs_for_versioned_hashes_v1(versioned_hashes)
    }

    fn get_blobs_for_versioned_hashes_v2(
        &self,
        versioned_hashes: &[B256],
    ) -> Result<Option<Vec<BlobAndProofV2>>, BlobStoreError> {
        self.inner.get_blobs_for_versioned_hashes_v2(versioned_hashes)
    }

    fn get_blobs_for_versioned_hashes_v3(
        &self,
        versioned_hashes: &[B256],
    ) -> Result<Vec<Option<BlobAndProofV2>>, BlobStoreError> {
        self.inner.get_blobs_for_versioned_hashes_v3(versioned_hashes)
    }
}
