#![doc = include_str!("../README.md")]
#![doc(issue_tracker_base_url = "https://github.com/base/base/issues/")]
#![cfg_attr(docsrs, feature(doc_cfg, doc_auto_cfg))]
#![cfg_attr(not(test), warn(unused_crate_dependencies))]

mod config;
pub use config::MempoolConfig;

mod cli;
pub use cli::MempoolArgs;

mod runner;
pub use runner::{MempoolExtension, MempoolNodeRunner};

mod pool;
pub use pool::WalPool;

mod pool_builder;
pub use pool_builder::MempoolPoolBuilder;

mod wal;
pub use wal::{TraceId, WalEntry, WalReader, WalWriter};

mod forwarder;
pub use forwarder::TransactionForwarder;

mod lifecycle;
pub use lifecycle::{LifecycleTracer, TxLifecycleEvent};

mod metrics;
pub use metrics::MempoolMetrics;
