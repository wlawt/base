#![doc = include_str!("../README.md")]
#![doc(issue_tracker_base_url = "https://github.com/base/base/issues/")]
#![cfg_attr(docsrs, feature(doc_cfg, doc_auto_cfg))]
#![cfg_attr(not(test), warn(unused_crate_dependencies))]

pub mod cli;

use base_mempool::{MempoolConfig, MempoolNodeRunner};
use reth_optimism_cli::{Cli, chainspec::OpChainSpecParser};

type MempoolCli = Cli<OpChainSpecParser, cli::Args>;

#[global_allocator]
static ALLOC: reth_cli_util::allocator::Allocator = reth_cli_util::allocator::new_allocator();

fn main() {
    base_cli_utils::init_common!();
    base_cli_utils::init_reth!();

    let cli = base_cli_utils::parse_cli!(MempoolCli);

    cli.run(|builder, args| async move {
        let mempool_config = MempoolConfig::from(&args.mempool_args);
        let runner = MempoolNodeRunner::new(args.rollup_args, mempool_config);
        runner.run(builder).await
    })
    .unwrap();
}
