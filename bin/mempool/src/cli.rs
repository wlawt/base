//! CLI argument parsing.

use base_mempool::MempoolArgs;
use reth_optimism_node::args::RollupArgs;

/// Combined CLI arguments for the mempool node.
#[derive(Debug, Clone, PartialEq, Eq, clap::Args)]
#[command(next_help_heading = "Mempool")]
pub struct Args {
    /// Rollup configuration arguments.
    #[command(flatten)]
    pub rollup_args: RollupArgs,

    /// Mempool-specific arguments.
    #[command(flatten)]
    pub mempool_args: MempoolArgs,
}
