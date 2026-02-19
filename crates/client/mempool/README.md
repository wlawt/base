# `base-mempool`

Transaction pool wrapper with WAL persistence and builder forwarding for Base mempool nodes.

Implements the V1 mempool changes from the High(er) Throughput Mempool TDD:
- WAL persistence for transaction durability
- Transaction forwarding to builders via RPC
- Transaction lifecycle event tracing

## Usage

```rust,ignore
use base_mempool::{MempoolConfig, MempoolPoolBuilder};
use reth_optimism_node::node::OpPoolBuilder;

let config = MempoolConfig {
    wal_enabled: true,
    wal_path: "/var/lib/base/mempool/wal".into(),
    builder_endpoints: vec!["http://builder1:8545".parse().unwrap()],
    ..Default::default()
};

let pool_builder = MempoolPoolBuilder::new(OpPoolBuilder::default(), config);
```
