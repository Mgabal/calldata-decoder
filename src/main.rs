use clap::Parser;
use hex;
use reqwest::blocking::Client;
use serde::Deserialize;
use serde_json::json;

/// Fetch and decode Ethereum calldata from a Nethermind node via JSON-RPC
#[derive(Parser, Debug)]
#[command(name = "calldata-decoder")]
#[command(about = "Fetches a transaction from a Nethermind/Ethereum node and decodes its calldata")]
struct Args {
    /// Transaction hash to fetch
    #[arg(short, long)]
    tx: String,

    /// Function signature e.g. "transfer(address,uint256)"
    #[arg(short, long)]
    sig: String,

    /// JSON-RPC endpoint
    #[arg(short, long, default_value = "https://eth-sepolia.g.alchemy.com/v2/p0DvSDu13Di0qEJJu6LNj")]
    rpc: String,
}

#[derive(Deserialize, Debug)]
struct RpcResponse {
    result: Option<Transaction>,
}

#[derive(Deserialize, Debug)]
struct Transaction {
    input: String,
    from: String,
    to: Option<String>,
    value: String,
}

fn decode_calldata(calldata: &str, sig: &str) {
    let clean = calldata.trim_start_matches("0x");

    if clean.len() < 8 {
        println!("  Calldata too short to contain a selector");
        return;
    }

    let selector = &clean[..8];
    let data = &clean[8..];

    println!("\n┌─ Calldata Decoder ─────────────────────────────────────");
    println!("│ Function : {}", sig);
    println!("│ Selector : 0x{}", selector);
    println!("│ Raw data : 0x{}", &data[..data.len().min(64)]);
    println!("├─────────────────────────────────────────────────────────");

    // Parse parameter types from signature
    let params_start = sig.find('(').unwrap_or(sig.len());
    let params_end = sig.rfind(')').unwrap_or(sig.len());
    let params_str = &sig[params_start + 1..params_end];
    let param_types: Vec<&str> = if params_str.is_empty() {
        vec![]
    } else {
        params_str.split(',').collect()
    };

    println!("│ Parameters ({}):", param_types.len());

    // Decode each 32-byte slot
    let chunks: Vec<&str> = data
        .as_bytes()
        .chunks(64)
        .map(|c| std::str::from_utf8(c).unwrap_or(""))
        .collect();

    for (i, (ptype, chunk)) in param_types.iter().zip(chunks.iter()).enumerate() {
        let ptype = ptype.trim();
        let decoded = decode_param(ptype, chunk);
        println!("│   [{}] {} = {}", i, ptype, decoded);
    }

    println!("└─────────────────────────────────────────────────────────");
}

fn decode_param(ptype: &str, hex_chunk: &str) -> String {
    let bytes = hex::decode(hex_chunk.trim()).unwrap_or_default();
    match ptype {
        "address" => {
            // Last 20 bytes
            if bytes.len() >= 20 {
                format!("0x{}", hex::encode(&bytes[bytes.len() - 20..]))
            } else {
                format!("0x{}", hex_chunk)
            }
        }
        "uint256" | "uint" => {
            // Parse as big integer
            let mut value: u128 = 0;
            for b in bytes.iter().rev().take(16).rev() {
                value = value.wrapping_shl(8) | (*b as u128);
            }
            format!("{} (0x{})", value, hex_chunk.trim_start_matches('0'))
        }
        "bool" => {
            let last = bytes.last().copied().unwrap_or(0);
            format!("{}", last != 0)
        }
        "bytes32" => format!("0x{}", hex_chunk),
        _ => format!("0x{}", hex_chunk),
    }
}

fn main() {
    let args = Args::parse();

    println!("\n🔍 Fetching transaction: {}", args.tx);
    println!("📡 RPC: {}", args.rpc);

    let client = Client::new();

    let body = json!({
        "jsonrpc": "2.0",
        "method": "eth_getTransactionByHash",
        "params": [args.tx],
        "id": 1
    });

    match client.post(&args.rpc)
        .json(&body)
        .send()
    {
        Ok(resp) => {
            match resp.json::<RpcResponse>() {
                Ok(rpc_resp) => {
                    match rpc_resp.result {
                        Some(tx) => {
                            println!("✅ Transaction found");
                            println!("   From  : {}", tx.from);
                            println!("   To    : {}", tx.to.unwrap_or("contract creation".to_string()));
                            println!("   Value : {} wei", u128::from_str_radix(
                                tx.value.trim_start_matches("0x"), 16
                            ).unwrap_or(0));

                            decode_calldata(&tx.input, &args.sig);
                        }
                        None => println!("❌ Transaction not found"),
                    }
                }
                Err(e) => println!("❌ Failed to parse response: {}", e),
            }
        }
        Err(e) => println!("❌ RPC request failed: {}", e),
    }
}