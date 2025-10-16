use anyhow::{Context, Result};
use bip32::{DerivationPath, XPrv};
use bip39::{Language, Mnemonic};
use clap::Parser;

mod btc;
mod eth;

use btc::derive_btc_address;
use eth::derive_eth_address;

#[derive(Parser)]
#[command(
    name = "twenty-four",
    about = "Derive BTC and ETH addresses from a 24-word BIP39 mnemonic phrase",
    version
)]
struct Args {
    /// 24-word BIP39 mnemonic phrase (space-separated)
    #[arg(required = true, num_args = 24)]
    words: Vec<String>,
}

/// Shared function to derive the extended private key from mnemonic
fn derive_master_key(mnemonic_phrase: &str) -> Result<XPrv> {
    let mnemonic = Mnemonic::parse_in_normalized(Language::English, mnemonic_phrase)
        .context("Invalid mnemonic phrase. Please check the words and try again.")?;

    let seed = mnemonic.to_seed("");

    XPrv::new(seed).context("Failed to create master extended private key")
}

/// Derive child key from master key using a derivation path
fn derive_child_key(master_key: &XPrv, path: &str) -> Result<XPrv> {
    let derivation_path: DerivationPath = path
        .parse()
        .context(format!("Invalid derivation path: {}", path))?;

    let mut current_key = master_key.clone();
    for child_number in derivation_path.into_iter() {
        current_key = current_key
            .derive_child(child_number)
            .context("Failed to derive child key")?;
    }

    Ok(current_key)
}

fn main() -> Result<()> {
    let args = Args::parse();

    // Join the words into a single phrase
    let mnemonic_phrase = args.words.join(" ");

    // Derive master key once (shared between BTC and ETH)
    let master_key = derive_master_key(&mnemonic_phrase)?;

    // Derive BTC address (native segwit - bech32)
    let btc_address = derive_btc_address(&master_key)
        .context("Failed to derive BTC address")?;

    // Derive ETH address
    let eth_address = derive_eth_address(&master_key)
        .context("Failed to derive ETH address")?;

    // Output results
    println!("BTC Address (Native SegWit): {}", btc_address);
    println!("ETH Address: 0x{:x}", eth_address);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    // Test vector from BIP39 standard
    const TEST_MNEMONIC: &str = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon art";

    #[test]
    fn test_derive_master_key() {
        let result = derive_master_key(TEST_MNEMONIC);
        assert!(result.is_ok(), "Should derive master key from valid mnemonic");
    }

    #[test]
    fn test_derive_master_key_invalid() {
        let result = derive_master_key("invalid invalid invalid");
        assert!(result.is_err(), "Should fail with invalid mnemonic");
    }

    #[test]
    fn test_derive_child_key() {
        let master_key = derive_master_key(TEST_MNEMONIC).unwrap();
        let result = derive_child_key(&master_key, "m/44'/60'/0'/0/0");
        assert!(result.is_ok(), "Should derive child key from valid path");
    }

    #[test]
    fn test_btc_and_eth_derivation() {
        let master_key = derive_master_key(TEST_MNEMONIC).unwrap();

        let btc_result = derive_btc_address(&master_key);
        assert!(btc_result.is_ok(), "Should derive BTC address");

        let eth_result = derive_eth_address(&master_key);
        assert!(eth_result.is_ok(), "Should derive ETH address");
    }
}
