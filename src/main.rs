use alloy::eips::{BlockId, BlockNumberOrTag};
use alloy::primitives::address;
use alloy::providers::{Provider, ProviderBuilder, WsConnect};
use alloy::sol;
use clap::Parser;

use std::num::NonZeroU64;

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
pub struct Cli {
    #[arg(
        long,
        value_name = "eth-url",
        long_help = "Ethereum URL",
        default_value = "wss://ethereum-rpc.publicnode.com"
    )]
    eth_url: String,
    #[arg(
        long,
        value_name = "n",
        long_help = "Ethereum block (default is last finalized)",
        default_value = None,
    )]
    eth_block: Option<NonZeroU64>,
}

sol!(
    #[allow(missing_docs)]
    #[sol(rpc)]
    StarknetCoreContract,
    "abi/starknet_core_contract.json"
);

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let core_address = address!("0xc662c410C0ECf747543f5bA90660f6ABeBD9C8c4");

    // the connection isn't very long-lived here, but we want to check
    // the same URL pathfinder uses
    let ws = WsConnect::new(cli.eth_url);
    let provider = ProviderBuilder::new().connect_ws(ws).await?;
    let contract = StarknetCoreContract::new(core_address, provider.clone());

    let ethereum_block_number = if let Some(n) = cli.eth_block {
        n.get()
    } else {
        let finalized_block_number = provider
            .get_block_by_number(BlockNumberOrTag::Finalized)
            .await?
            .map(|block| block.header.number);
        println!("finalized block = {:?}", finalized_block_number);
        finalized_block_number.expect("Ethereum block to have number")
    };
    
    let block_id = BlockId::Number(BlockNumberOrTag::Number(ethereum_block_number));
    // Call the contract methods
    let state_root = contract.stateRoot().block(block_id).call().await?;
    println!("state root = {:?}", state_root);
    let block_hash = contract.stateBlockHash().block(block_id).call().await?;
    println!("block hash = {:?}", block_hash);
    let block_number = contract.stateBlockNumber().block(block_id).call().await?;
    println!("block number = {:?}", block_number);

    Ok(())
}
