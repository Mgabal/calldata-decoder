# calldata-decoder

A Rust CLI tool that fetches Ethereum transactions from a Nethermind node via 
JSON-RPC and decodes their ABI-encoded calldata into human-readable arguments.

## What This Is

When a user calls a smart contract function, the EVM receives raw hex calldata:
0xa9059cbb

0000000000000000000000001234567890abcdef1234567890abcdef12345678

0000000000000000000000000000000000000000000000001bc16d674ec80000

This tool decodes that into:
Function : transfer(address,uint256)

Selector : 0xa9059cbb

[0] address = 0x1234567890abcdef1234567890abcdef12345678

[1] uint256 = 2000000000000000000 (2 ETH)

## How ABI Encoding Works

Ethereum's ABI encoding pads every parameter to 32 bytes:
- `address` — 20 bytes right-aligned in a 32-byte slot
- `uint256` — big-endian 32-byte integer
- `bool` — 0 or 1 in the last byte of a 32-byte slot

The first 4 bytes of calldata are the function selector — the first 4 bytes 
of keccak256(function_signature). The EVM uses this to route the call to the 
correct function.

## Architecture
CLI Args (clap)

↓

JSON-RPC Request → Nethermind/Ethereum Node

↓

eth_getTransactionByHash response

↓

ABI Decoder

├── Extract 4-byte selector

├── Split remaining data into 32-byte chunks

└── Decode each chunk by parameter type

↓

Human-readable output

## Usage

```bash
cargo run -- \
  --tx 0xYOUR_TX_HASH \
  --sig "transfer(address,uint256)" \
  --rpc https://your-rpc-endpoint
```

## Example Output
🔍 Fetching transaction: 0x349f479c...

📡 RPC: https://eth-sepolia.g.alchemy.com/v2/...

✅ Transaction found

From  : 0x52062f89c73077e18ea0122e56363b5dfaa57238

To    : 0x88fe18c721c9380f80592cb1496c50c7ea97abeb

Value : 0 wei
┌─ Calldata Decoder ─────────────────────────────────────

│ Function : transfer(address,uint256)

│ Selector : 0xa9059cbb

│ Raw data : 0x000000000000000000000000...

├─────────────────────────────────────────────────────────

│ Parameters (2):

│   [0] address = 0x1234...5678

│   [1] uint256 = 2000000000000000000000

└─────────────────────────────────────────────────────────

## Supported Parameter Types

| Type | Decoding |
|------|----------|
| address | Last 20 bytes of 32-byte slot |
| uint256 | Big-endian 32-byte integer |
| bool | Last byte, 0=false, nonzero=true |
| bytes32 | Raw 32-byte hex |

## Why I Built This

Understanding ABI encoding at the byte level is essential for smart contract 
security research. Vulnerabilities like calldata manipulation, selector 
clashing, and improper input validation all operate at this layer. Building 
this tool forced a deep understanding of how the EVM parses function calls 
before executing a single opcode.

## Running

```bash
cargo build
cargo run -- --tx 0xYOUR_TX --sig "functionName(type1,type2)"
```

## Next Steps

- [ ] Real keccak256 selector verification
- [ ] Support dynamic types (string, bytes, arrays)
- [ ] Support tuple parameters
- [ ] Batch decode multiple transactions
