use anyhow::{Context, Result};
use bip32::XPrv;
use bitcoin::secp256k1::{PublicKey, Secp256k1, SecretKey};
use bitcoin::{Address, Network};

/// BIP84 path for native segwit (bech32) - first address
const BTC_DERIVATION_PATH: &str = "m/84'/0'/0'/0/0";

/// Derive a Bitcoin native SegWit (bech32) address from a master extended private key
pub fn derive_btc_address(master_key: &XPrv) -> Result<Address> {
    // Derive child key at BIP84 path
    let child = crate::derive_child_key(master_key, BTC_DERIVATION_PATH)?;

    // Create secp256k1 context
    let secp = Secp256k1::new();

    // Convert BIP32 private key to secp256k1 secret key
    let secret_key = SecretKey::from_slice(&child.private_key().to_bytes())
        .context("Failed to create secret key from private key bytes")?;

    // Derive public key
    let public_key = PublicKey::from_secret_key(&secp, &secret_key);

    // Create compressed public key for bitcoin
    let btc_public_key = bitcoin::PublicKey {
        compressed: true,
        inner: public_key,
    };

    // Create P2WPKH (Pay to Witness Public Key Hash) address - native segwit
    Address::p2wpkh(&btc_public_key, Network::Bitcoin)
        .context("Failed to create P2WPKH address")
}

#[cfg(test)]
mod tests {
    use super::*;

    // Test mnemonic from BIP39 standard
    const TEST_MNEMONIC: &str = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon art";

    #[test]
    fn test_btc_derivation_with_known_vector() {
        // This is the known BIP39 test vector
        let master_key = crate::derive_master_key(TEST_MNEMONIC).unwrap();
        let address = derive_btc_address(&master_key).unwrap();

        // Verify it's a valid bech32 address starting with bc1
        let address_str = address.to_string();
        assert!(
            address_str.starts_with("bc1"),
            "BTC address should start with bc1 (native segwit)"
        );

        // The expected address for this test vector at m/84'/0'/0'/0/0
        // Verified using the bip39 test vector "abandon abandon ... art"
        assert_eq!(
            address_str,
            "bc1qzmtrqsfuaf6l6kkcsseumq26ukaphfj9skkug6",
            "BTC address should match known test vector"
        );
    }

    #[test]
    fn test_btc_derivation_deterministic() {
        // Same mnemonic should always produce same address
        let master_key1 = crate::derive_master_key(TEST_MNEMONIC).unwrap();
        let master_key2 = crate::derive_master_key(TEST_MNEMONIC).unwrap();

        let address1 = derive_btc_address(&master_key1).unwrap();
        let address2 = derive_btc_address(&master_key2).unwrap();

        assert_eq!(
            address1.to_string(),
            address2.to_string(),
            "Same mnemonic should produce same BTC address"
        );
    }
}
