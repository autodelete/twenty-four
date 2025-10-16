# twenty-four

A secure command-line tool for deriving Bitcoin and Ethereum addresses from a 24-word BIP39 mnemonic phrase.

## Security Warning

**CRITICAL**: This tool handles cryptocurrency wallet recovery phrases. Please observe these security precautions:

- Never share your seed phrase with anyone
- Only use this tool on trusted air-gapped (offline) systems
- Anyone with your seed phrase has full access to your funds
- This tool is for legitimate wallet recovery and verification purposes only

## Features

- Derives Bitcoin native SegWit (bech32) addresses using BIP84 path `m/84'/0'/0'/0/0`
- Derives Ethereum addresses using BIP44 path `m/44'/60'/0'/0/0`
- Clean, DRY implementation with shared seed derivation
- Comprehensive test coverage with known test vectors
- Cross-compilation support for Raspberry Pi Zero 2W

## Building

### For Current Platform

```bash
make build
```

For optimized release build:

```bash
make build-release
```

### For Raspberry Pi Zero 2W (64-bit ARM)

```bash
make build-pi
```

This will cross-compile for `aarch64-unknown-linux-gnu` target. Transfer the binary to your Pi:

```bash
scp target/aarch64-unknown-linux-gnu/release/twenty-four pi@<pi-ip>:~/
```

## Usage

Pass your 24-word mnemonic phrase as command-line arguments:

```bash
./target/debug/twenty-four word1 word2 word3 ... word24
```

Example with test mnemonic:

```bash
./target/debug/twenty-four abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon art
```

Output:

```
BTC Address (Native SegWit): bc1qzmtrqsfuaf6l6kkcsseumq26ukaphfj9skkug6
ETH Address: 0xf278cf59f82edcf871d630f28ecc8056f25c1cdb
```

## Testing

Run the test suite:

```bash
make test
```

The tests include:
- Master key derivation validation
- Child key derivation with various paths
- BTC address generation with known test vectors
- ETH address generation with known test vectors
- Deterministic address generation verification
- Keccak-256 hash function validation

## Technical Details

### Bitcoin Address Derivation

- Standard: BIP84 (Native SegWit)
- Path: `m/84'/0'/0'/0/0`
- Address format: P2WPKH (bech32, starts with `bc1`)
- Network: Bitcoin Mainnet

### Ethereum Address Derivation

- Standard: BIP44
- Path: `m/44'/60'/0'/0/0`
- Address generation: Last 20 bytes of Keccak-256 hash of uncompressed public key
- Format: 40 hexadecimal characters (with `0x` prefix)

### Dependencies

- `bip39` - BIP39 mnemonic phrase handling
- `bip32` - BIP32 hierarchical deterministic key derivation
- `bitcoin` - Bitcoin address generation
- `k256` - Secp256k1 elliptic curve operations for Ethereum
- `tiny-keccak` - Keccak-256 hash function
- `clap` - Command-line argument parsing
- `anyhow` - Error handling

## Project Structure

```
twenty-four/
├── src/
│   ├── main.rs    # CLI entry point and shared derivation logic
│   ├── btc.rs     # Bitcoin address derivation
│   └── eth.rs     # Ethereum address derivation
├── Cargo.toml     # Rust dependencies
├── Makefile       # Build automation
└── README.md      # This file
```

## License

This tool is provided as-is for legitimate cryptocurrency wallet recovery and verification purposes only.

## Development

### Adding New Cryptocurrencies

To add support for additional cryptocurrencies:

1. Create a new module (e.g., `src/ltc.rs` for Litecoin)
2. Implement the derivation function using the appropriate BIP path
3. Add tests with known test vectors
4. Update `main.rs` to call the new derivation function

### Code Quality

The codebase follows these principles:

- DRY (Don't Repeat Yourself) - Shared seed derivation logic
- Comprehensive error handling with context
- Extensive test coverage
- Clear documentation and comments
- Type safety with Rust's strong type system
