use anyhow::{Context, Result};
use bip32::XPrv;
use k256::elliptic_curve::sec1::ToEncodedPoint;
use k256::SecretKey as K256SecretKey;
use tiny_keccak::{Hasher, Keccak};

/// EthAddress represents a 20-byte Ethereum address
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EthAddress([u8; 20]);

impl EthAddress {
    /// Create an EthAddress from a 20-byte slice
    pub fn from_slice(bytes: &[u8]) -> Self {
        let mut addr = [0u8; 20];
        addr.copy_from_slice(bytes);
        EthAddress(addr)
    }
}

impl std::fmt::LowerHex for EthAddress {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for byte in &self.0 {
            write!(f, "{:02x}", byte)?;
        }
        Ok(())
    }
}

/// BIP44 path for Ethereum - first address
const ETH_DERIVATION_PATH: &str = "m/44'/60'/0'/0/0";

/// Compute Keccak-256 hash
fn keccak256(data: &[u8]) -> [u8; 32] {
    let mut hasher = Keccak::v256();
    let mut output = [0u8; 32];
    hasher.update(data);
    hasher.finalize(&mut output);
    output
}

/// Derive an Ethereum address from a master extended private key
pub fn derive_eth_address(master_key: &XPrv) -> Result<EthAddress> {
    // Derive child key at BIP44 path for Ethereum
    let child = crate::derive_child_key(master_key, ETH_DERIVATION_PATH)?;

    // Get the private key bytes
    let private_key_bytes = child.private_key().to_bytes();

    // Create k256 secret key from private key bytes
    let secret_key = K256SecretKey::from_slice(&private_key_bytes)
        .context("Failed to create secret key from private key bytes")?;

    // Get the public key
    let public_key = secret_key.public_key();

    // Get uncompressed public key point (65 bytes: 0x04 + x + y)
    let uncompressed_point = public_key.to_encoded_point(false);

    // Get the raw bytes without the 0x04 prefix (64 bytes: x + y coordinates)
    let pubkey_bytes = &uncompressed_point.as_bytes()[1..];

    // Keccak-256 hash of the public key
    let hash = keccak256(pubkey_bytes);

    // Ethereum address is the last 20 bytes of the hash
    Ok(EthAddress::from_slice(&hash[12..]))
}

#[cfg(test)]
mod tests {
    use super::*;

    // Test mnemonic from BIP39 standard
    const TEST_MNEMONIC: &str = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon art";

    #[test]
    fn test_eth_derivation_with_known_vector() {
        // This is the known BIP39 test vector
        let master_key = crate::derive_master_key(TEST_MNEMONIC).unwrap();
        let address = derive_eth_address(&master_key).unwrap();

        // The expected address for this test vector at m/44'/60'/0'/0/0
        // Verified using the bip39 test vector "abandon abandon ... art"
        let expected = "f278cf59f82edcf871d630f28ecc8056f25c1cdb";
        let actual = format!("{:x}", address);

        assert_eq!(
            actual, expected,
            "ETH address should match known test vector"
        );
    }

    #[test]
    fn test_eth_derivation_deterministic() {
        // Same mnemonic should always produce same address
        let master_key1 = crate::derive_master_key(TEST_MNEMONIC).unwrap();
        let master_key2 = crate::derive_master_key(TEST_MNEMONIC).unwrap();

        let address1 = derive_eth_address(&master_key1).unwrap();
        let address2 = derive_eth_address(&master_key2).unwrap();

        assert_eq!(
            address1, address2,
            "Same mnemonic should produce same ETH address"
        );
    }

    #[test]
    fn test_eth_address_formatting() {
        let master_key = crate::derive_master_key(TEST_MNEMONIC).unwrap();
        let address = derive_eth_address(&master_key).unwrap();

        let formatted = format!("{:x}", address);

        // Should be 40 hex characters (20 bytes)
        assert_eq!(
            formatted.len(),
            40,
            "ETH address should be 40 hex characters"
        );

        // Should only contain valid hex characters
        assert!(
            formatted.chars().all(|c| c.is_ascii_hexdigit()),
            "ETH address should only contain hex digits"
        );
    }

    #[test]
    fn test_keccak256() {
        // Test with empty input
        let result = keccak256(b"");
        assert_eq!(result.len(), 32, "Keccak-256 should produce 32 bytes");

        // Test with known vector: keccak256("") = c5d2460186f7233c927e7db2dcc703c0e500b653ca82273b7bfad8045d85a470
        let expected_hex = "c5d2460186f7233c927e7db2dcc703c0e500b653ca82273b7bfad8045d85a470";
        let actual_hex = hex::encode(result);
        assert_eq!(actual_hex, expected_hex, "Keccak-256 hash should match");
    }
}
